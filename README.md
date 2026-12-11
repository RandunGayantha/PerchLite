<div align="center">

<img src="package/content/Assets/logo.png" width="88" alt="Logo">

# PerchLite

**A light Dynamic Island for Windows 11. One small file, written in Rust.**

[![Latest release](https://img.shields.io/github/v/release/RandunGayantha/PerchLite)](https://github.com/RandunGayantha/PerchLite/releases/latest)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue)](LICENSE)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)

### [⬇ Download PerchLite-Setup.exe](https://github.com/RandunGayantha/PerchLite/releases/latest/download/PerchLite-Setup.exe)

</div>

> **PerchLite is a modified version of [PixelPerch](https://github.com/Rover1218/PixelPerch)
> by [Rover1218](https://github.com/Rover1218)**, based on PixelPerch 1.2.6 and
> used under its [MIT licence](LICENSE). It is an independent project: it is
> not made, checked or supported by the PixelPerch author. Please report
> PerchLite problems [here](https://github.com/RandunGayantha/PerchLite/issues),
> not to PixelPerch.

PerchLite sits at the top of your screen as a small pill with the time. Point
at it and it opens: music, search, network speed, clipboard history, notes,
reminders, quick settings and more.

- **Light.** About 4 MB on disk, usually 15 to 40 MB of memory and next to no
  processor time. Tabs do nothing while they are closed.
- **Private.** No account and no tracking. What it keeps stays in one folder on
  your PC.
- **Out of the way.** It hides for games and fullscreen videos, and shrinks to
  a thin line over maximised windows.

## What is different from PixelPerch

| Change | Why |
|---|---|
| **New Network tab** in place of the AI tab: download and upload speed with a one-minute graph, the adapter in use and its link speed, data used this session and since Windows started, and a link to Windows' usage by app | Network speed and usage at a glance. It reads one Windows counter once a second, only while the tab is open |
| **No AI tab** | Replaced by the Network tab |
| **No dock / taskbar replacement** | Windows' own taskbar always stays. The Taskbar page is gone from Settings |
| **Hides for fullscreen video in browsers** | Edge and Chrome stay "maximised" in fullscreen, so PixelPerch showed a thin coloured line over YouTube instead of hiding. PerchLite hides |
| **Its own name, updates and install folder** | Updates come only from this repository, signed with PerchLite's own key. It installs to its own folder and can run beside PixelPerch |

## Install

You need Windows 11.

1. Download
   [PerchLite-Setup.exe](https://github.com/RandunGayantha/PerchLite/releases/latest/download/PerchLite-Setup.exe)
   and open it.
2. Windows may say "Windows protected your PC", because the file isn't signed
   with a paid certificate. Click **More info**, then **Run anyway**.
3. Choose a folder if you want another one, and click **Install**.
4. Windows asks for permission once. Say **Yes** if you want notifications in
   the island. With **No**, everything else still works.

PerchLite starts right away, and again each time you sign in. You can switch
that off in Settings. On PCs with **Smart App Control** on, Windows may block
the setup, as it does with most small unsigned apps.

**Coming from PixelPerch?** Uninstall PixelPerch first (Windows Settings, Apps),
then install PerchLite. Both use the same small notifications package, so only
one of them can show notifications.

## The island

Point at the pill to open it. Right-click PerchLite's icon near the clock for
Settings. Every tab can be switched on or off there.

**Tabs:** Music, Search (Alt+Space), **Network**, Calendar with reminders,
Notes, File shelf, Widgets, Wallpapers, Tools (screenshots, file conversion),
Task Manager, Screen time, Clipboard, Notifications and Quick Controls.

**Popups:** volume, brightness, microphone, Caps Lock, Bluetooth devices,
reminders and new notifications show in the island for a moment.

| Key | What it does |
|---|---|
| Alt+Space | Search. Enter opens, Ctrl+Enter shows the file's folder, Esc closes |
| Ctrl+Print Screen | Screenshot: drag over an area or click a window; Enter takes the whole screen |
| Space on a file in Explorer | Preview |

**Reminders:** type what and when into the Calendar tab ("call mum 6pm",
"dentist tomorrow 9:30", "tea in 5 min") and press Enter.

## Updates

PerchLite looks for a new version in
[this repository's releases](https://github.com/RandunGayantha/PerchLite/releases)
every ten minutes. When there is one, an **Update** button shows in the island.
Nothing is installed without that click, and only updates signed with
PerchLite's own key are accepted. To switch it off: **Settings, General**.

## Uninstall

**Windows Settings, Apps, Installed apps, PerchLite, Uninstall.** You can keep
your settings and history, or delete them too.

## What goes online

Only this. There is no account and no tracking.

| Service | When | What it gets |
|---|---|---|
| GitHub (this repository) | every ten minutes, with "Look for updates" on | a request for the newest version |
| Open-Meteo | in the Widgets tab, once you typed a place | that place |
| Wallhaven, Picsum, Bing | in the Wallpapers tab, and once a day with "Daily" on | the section you look at |
| LRCLIB | while music plays, with "Synced lyrics" on (off at first) | the song's title and artist |
| Your calendar's service | every half hour, once you pasted its link in Settings, Calendar | a request for that calendar |
| Google | only when you pick "Search the web for …" | the words you typed |

The Network tab sends nothing: it only reads Windows' own counters. As with any
website, these services see your internet address. See also the
[privacy page](PRIVACY.md).

## Your data

Everything is in the `data` folder next to `pixelperch.exe` (the program file
keeps its original name, which Windows' notifications package expects). Unless
you chose another folder, that is `%LOCALAPPDATA%\Programs\PerchLite\data`:
settings (`config.toml`), clipboard history, screenshots, wallpapers, notes,
reminders, calendar links (encrypted), the shelf and screen time.

## Build it yourself

You need [Rust](https://rustup.rs) with the Visual Studio C++ build tools.

```powershell
git clone https://github.com/RandunGayantha/PerchLite
cd PerchLite
cargo test
cargo build --release
```

`target\release\pixelperch.exe` is the app. Renamed to `PerchLite-Setup.exe` it
is the setup. Without a PC set up for Rust, the GitHub Actions workflow in
`.github/workflows/build.yml` builds `PerchLite-Setup.exe` on every push. How
the code is put together is in [CLAUDE.md](CLAUDE.md).

## Licence and credit

[MIT](LICENSE). PerchLite is built on [PixelPerch](https://github.com/Rover1218/PixelPerch),
Copyright (c) 2026 Rover1218, whose copyright and licence notice are kept in
[LICENSE](LICENSE). The logo and most of the code are PixelPerch's. The logos in
`res/brands` belong to their owners; see [res/brands/LICENSE.txt](res/brands/LICENSE.txt).
PerchLite has nothing to do with Microsoft, Apple or any of the services it
links to.
