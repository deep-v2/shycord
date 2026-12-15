# Shycord

A client mod for Discord Phoenix on Windows, built on Sunbird.

## Build
Push this folder to a new GitHub repository. Under **Actions > Build Shycord**,
open the finished run and download **Shycord-windows**.

## Install
1. In Discord, switch to Phoenix, then close Discord.
2. Unzip the download and run `shycord.exe` (keep `phoenix.dll` beside it).
3. Open Settings and find the **Shycord** category.

If it can't find Discord: `shycord.exe --discord "C:\path\to\the\Phoenix\folder"`.

## Remove
Settings > Shycord > Remove Shycord, or `%LOCALAPPDATA%\Shycord\shycord.exe --uninstall`
with Discord closed.

## Things to know
- Client mods break Discord's Terms of Service.
- The plugin catalog lists Sunbird's plugins (downloaded from Sunbird's servers) and yours from
  github.com/deep-v2/shycord-plugins (its `main` branch). Same-named plugins from your repo win.
- A Discord update can break hooks until you bring in Sunbird's fixes and rebuild.
