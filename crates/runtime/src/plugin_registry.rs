//! Releases from the official plugins repository. The site archive
//! remains the fallback for older loaders and offline registries.

use std::collections::{
   BTreeMap,
   BTreeSet,
};

use semver::Version;
use serde::Deserialize;

use crate::{
   repos::Download,
   update::{
      Format,
      Listed,
      VERSION,
   },
};

/// Sunbird's official plugins. The first one that answers is used.
const ORIGINS: [&str; 2] = [
   "https://plugins.sunbird.tools",
   "https://sunbird-tools.github.io/plugins",
];

/// Shycord's own plugin repository (github.com/deep-v2/shycord-plugins). Its
/// plugins are listed next to Sunbird's, and one with the same name replaces
/// Sunbird's. The first origin that answers is used.
const SHYCORD_ORIGINS: [&str; 2] = [
   "https://raw.githubusercontent.com/deep-v2/shycord-plugins/main",
   "https://deep-v2.github.io/shycord-plugins",
];

#[derive(Deserialize)]
struct Index {
   schema:  u32,
   #[serde(rename = "min-sunbird")]
   minimum: String,
   plugins: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
   #[serde(flatten)]
   item:    Listed,
   version: Version,
   sha256:  String,
   crc32:   u32,
   #[serde(rename = "min-sunbird")]
   minimum: Option<String>,
}

pub struct Release {
   pub item:    Listed,
   pub version: Version,
   pub crc:     u32,
}

#[derive(Default)]
pub struct Releases {
   pub available: BTreeMap<String, Release>,
   // Old site archives can also list registry plugins. An incompatible
   // release must not make the installer fall back to that older copy.
   pub names:     BTreeSet<String>,
}

fn parse(bytes: &[u8], origin: &str, loader: &str) -> Option<Releases> {
   if bytes.len() > 1 << 20 {
      return None;
   }
   let index: Index = serde_json::from_slice(bytes).ok()?;
   if index.schema != 1 || index.minimum.is_empty() {
      return None;
   }
   let mut releases = Releases::default();
   for Entry {
      mut item,
      version,
      sha256,
      crc32,
      minimum,
   } in index.plugins
   {
      let name = item.name.clone();
      if !crate::repos::plugin_name(&name)
         || item.format != Format::Wasm
         || !version.cmp_precedence(&Version::new(0, 0, 0)).is_gt()
         || sha256.len() != 64
         || !sha256.bytes().all(|b| b.is_ascii_hexdigit())
      {
         return None;
      }
      releases.names.insert(name.clone());
      if !item.platform.supported()
         || loader < index.minimum.as_str()
         || minimum.as_deref().is_some_and(|min| loader < min)
         || releases
            .available
            .get(&name)
            .is_some_and(|old| !version.cmp_precedence(&old.version).is_gt())
      {
         continue;
      }
      item.download = Some(Download {
         url:    format!("{origin}/{name}/{version}/plugin.wasm"),
         sha256: Some(sha256),
      });
      releases.available.insert(name, Release {
         item,
         version,
         crc: crc32,
      });
   }
   Some(releases)
}

/// The first of `origins` that serves a valid index.
fn first(origins: &[&str]) -> Option<Releases> {
   origins.iter().find_map(|origin| {
      let bytes = crate::fetch::get(&format!("{origin}/index.json")).ok()?;
      parse(&bytes, origin, VERSION)
   })
}

pub fn fetch() -> Releases {
   let mut releases = first(&ORIGINS).unwrap_or_else(|| {
      log::info!("official plugin registry unavailable, using site catalog");
      Releases::default()
   });
   // Shycord's repository adds to Sunbird's list, and being down never
   // takes the official plugins away.
   match first(&SHYCORD_ORIGINS) {
      Some(own) => {
         releases.names.extend(own.names);
         releases.available.extend(own.available);
      },
      None => log::info!("Shycord plugin repository unavailable"),
   }
   releases
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn selects_compatible_releases_from_plain_json() {
      let data = |version: &str| {
         format!(
            r#"{{"name":"test","description":"test","format":"wasm","version":"{version}","sha256":"{}","crc32":12}}"#,
            "a".repeat(64)
         )
      };
      let valid = format!(
         r#"{{"schema":1,"min-sunbird":"2026.12.06.2239","plugins":[{},{}]}}"#,
         data("1.10.0"),
         data("1.9.0")
      );
      let loader = "2026.12.06.2239-ad03d8db";
      let releases = parse(valid.as_bytes(), ORIGINS[0], loader).expect("valid index");
      assert_eq!(releases.available["test"].version, Version::new(1, 10, 0));
      let prerelease = valid.replace("1.9.0", "1.10.0-rc.1");
      let selected = parse(prerelease.as_bytes(), ORIGINS[0], loader).expect("prerelease");
      assert_eq!(selected.available["test"].version, Version::new(1, 10, 0));
      let rebuild = valid.replace("1.9.0", "1.10.0+build.2");
      let selected = parse(rebuild.as_bytes(), ORIGINS[0], loader).expect("build metadata");
      assert_eq!(selected.available["test"].version, Version::new(1, 10, 0));
      for old in ["0", "2026.12.06.2238-before"] {
         let blocked = parse(valid.as_bytes(), ORIGINS[0], old).expect("older loader");
         assert!(blocked.available.is_empty());
         assert!(blocked.names.contains("test"));
      }
      let stricter = valid.replacen(
         r#""version":"1.10.0""#,
         r#""version":"1.10.0","min-sunbird":"2026.12.07.0000""#,
         1,
      );
      let compatible = parse(stricter.as_bytes(), ORIGINS[0], loader).expect("release history");
      assert_eq!(compatible.available["test"].version, Version::new(1, 9, 0));
      assert!(
         parse(
            valid.replace("1.10.0", "../bad").as_bytes(),
            ORIGINS[0],
            loader
         )
         .is_none()
      );
      assert!(
         parse(
            valid.replace(&"a".repeat(64), "invalid").as_bytes(),
            ORIGINS[0],
            loader
         )
         .is_none()
      );
      assert!(parse(br#"{"schema":1,"plugins":[]}"#, ORIGINS[0], loader).is_none());
   }
}
