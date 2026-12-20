<div align="center">

<img src="packaging/logo/png/appicon-256.png" alt="Picasa Rebirth logo" width="128" height="128">

# Picasa Rebirth

**A fast, friendly photo viewer and editor, in the spirit of Google's Picasa, with a lot more under the hood.**

[![Latest release](https://img.shields.io/github/v/release/sourav12368/picasa-rebirth?label=release&color=4285F4)](https://github.com/sourav12368/picasa-rebirth/releases/latest)
[![Build](https://github.com/sourav12368/picasa-rebirth/actions/workflows/build-all.yml/badge.svg)](https://github.com/sourav12368/picasa-rebirth/actions/workflows/build-all.yml)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-555555)
![License: MIT](https://img.shields.io/badge/license-MIT-green)
![Built with Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-dea584)

[Download](#download) · [Install](#install) · [Features](#features) · [User guide](docs/USER_GUIDE.md) · [Build from source](#build-from-source)

<img src="docs/images/viewer-filmstrip.png" alt="Picasa Rebirth viewer with filmstrip" width="820">

</div>

---

## Download

Grab the latest build from the [**Releases page**](https://github.com/sourav12368/picasa-rebirth/releases/latest).

| Your system | Download | Notes |
|---|---|---|
| **Windows** 10 / 11 | `PicasaRebirth-Windows.zip` | Unzip and run `PicasaRebirth.exe` |
| **macOS** | `PicasaRebirth-macOS.zip` | Move the app to Applications |
| **Linux** | `PicasaRebirth-Linux.zip` | Contains a `.deb` package and a binary `tar.gz` |

## Install

### Windows
1. Unzip `PicasaRebirth-Windows.zip` anywhere you like.
2. Double-click `PicasaRebirth.exe`.
3. The build is not code-signed yet, so SmartScreen may warn you the first time. Click **More info**, then **Run anyway**.

Optional: if you build from source, `packaging/windows/install-windows.ps1` installs the app for the current user and adds Start Menu and Desktop shortcuts and an "Open with" entry for images. It never changes your default photo app.

### macOS
1. Unzip `PicasaRebirth-macOS.zip`.
2. Move **Picasa Rebirth.app** to your **Applications** folder.
3. The app is not signed or notarized yet. The first time, **right-click it and choose Open**, then confirm.

### Linux
1. Unzip `PicasaRebirth-Linux.zip`.
2. Either install the `.deb` with `sudo apt install ./picasa-rebirth_2.0.0_*.deb`, or extract `picasa-rebirth-linux.tar.gz` and run `bin/picasa-rebirth` from the extracted folder.
3. Launch **Picasa Rebirth** from your application menu, or run `picasa-rebirth`.

New to the app? Read the [**User Guide**](docs/USER_GUIDE.md).

## Features

**Library**
- Folders grouped by year in a sidebar, with photo counts, plus **All photos** and **Starred** views.
- Thumbnail grid with a size slider, search and a **Photo Tray** for holding a selection.
- Drag in a folder or use **Add Folder** to build your library.

**Viewer**
- Dark, distraction-free viewer with a floating control bar.
- Smooth zoom, fit / 100%, pan, rotate, mirror, star and an info overlay.
- A filmstrip you can show or hide with `Ctrl+2`, and GIF / animation playback.
- **Open directly**: open any photo from Explorer, "Open with", `Ctrl+O` or by dragging it in, with no need to import its folder first.

**Edit**
- Picasa-style panel with **Basic Fixes**, **Tuning** and **Effects** tabs.
- Auto enhance, crop, straighten, red-eye, retouch, text, resize, background removal, flip, rotate and more, with Undo / Redo.
- Save over the original or **Save as** a new file.

**Slideshow**
- Interval presets of 2, 3, 5, 10, 15, 30 and 60 seconds.
- A **manual timer** for any value from 0.5 to 3600 seconds.
- **Manual advance** mode that changes photos only when you tell it to.
- Press `Space` to start or pause.

**Overlay and Ghost mode**
- Pin the window on top of everything (`F4`).
- **Ghost** mode makes it see-through (`Alt+G`) with an opacity slider.
- **Click-through** lets you work in the app behind it; press `\` to get control back.
- Border styles, rounded corners and fullscreen (`F11`).

**Settings, shortcuts and macros**
- A Settings window with General, Appearance, Shortcuts, Overlay and Advanced tabs.
- Remap any key, and record, save and replay macros (`Ctrl+M`).
- Light, Dark, System and Mixed themes.

## Screenshots

<table>
  <tr>
    <td><img src="docs/images/library.png" alt="Library"><br><sub>Library</sub></td>
    <td><img src="docs/images/edit-panel.png" alt="Edit panel"><br><sub>Edit panel</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/slideshow-popover.png" alt="Slideshow timer"><br><sub>Slideshow presets and manual timer</sub></td>
    <td><img src="docs/images/viewer-menu.png" alt="Right-click menu"><br><sub>Right-click menu with submenus</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/ghost-mode.png" alt="Ghost mode"><br><sub>Ghost mode and opacity</sub></td>
    <td><img src="docs/images/settings-dark.png" alt="Settings in dark theme"><br><sub>Settings, dark theme</sub></td>
  </tr>
</table>

## Keyboard shortcuts

| Action | Keys |
|---|---|
| Previous / next photo | `Left` / `Right` |
| Zoom in / out | `+` / `-` |
| Fit / 100% | `0` |
| Start / pause slideshow | `Space` |
| Rotate left / right | `Ctrl+Left` / `Ctrl+Right` |
| Toggle filmstrip | `Ctrl+2` |
| Photo info | `Ctrl+D` |
| Fullscreen | `F11` |
| Pin on top | `F4` |
| Ghost overlay | `Alt+G` |
| Ghost opacity up / down | `Alt+Up` / `Alt+Down` |
| Click-through on / off | `\` |
| Cycle border style | `F12` |
| Open a photo | `Ctrl+O` |
| Add a folder (Library) | `Ctrl+Shift+O` |
| Save / Save as | `Ctrl+S` / `Ctrl+Alt+S` |
| Settings | `Ctrl+,` |
| Keyboard shortcuts editor | `Ctrl+K` |
| Macros | `Ctrl+M` |
| Help | `F1` |

Every shortcut can be changed in **Settings > Shortcuts**. The full list is in the [User Guide](docs/USER_GUIDE.md#9-settings-keyboard-shortcuts-and-macros).

## Build from source

You need a recent stable [Rust](https://rustup.rs) toolchain.

| OS | Requirements |
|---|---|
| **Windows** | MSVC build tools and the Windows SDK. Build from PowerShell or a Developer prompt, not Git Bash. |
| **macOS** | Xcode command line tools (`xcode-select --install`) |
| **Linux** | `sudo apt-get install -y build-essential pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev dpkg-dev libxkbcommon-x11-dev libfontconfig1-dev libfreetype6-dev libvulkan-dev clang libclang-dev` |

```sh
git clone https://github.com/sourav12368/picasa-rebirth.git
cd picasa-rebirth
cargo test
cargo build --release
```

The binary is written to `target/release/` (`one-photo-viewer`, the crate's internal name). A clean build takes around 10 minutes.

## Project structure

```
picasa-rebirth/
├── src/                 Application code (Rust + GPUI)
│   ├── ui/              Library, viewer, edit panel, settings, dialogs, theme
│   ├── app.rs           Main window and state
│   ├── keymap.rs        Keyboard remapping
│   ├── image_ops.rs     Image loading and processing
│   └── ...              Config, effects, metadata, macros, overlay, platform code
├── assets/phosphor/     Icon set (Phosphor, MIT)
├── packaging/           Logo sources, icons and installers for each OS
├── docs/
│   ├── USER_GUIDE.md    Guide for users
│   ├── images/          Screenshots used in the docs
│   └── development/     Design, architecture and feature notes
├── .github/workflows/   CI that builds all three platforms
├── CHANGELOG.md
└── AGENTS.md            Contributor guide
```

## Contributing

Bug reports and ideas are welcome. Please use the [issue templates](https://github.com/sourav12368/picasa-rebirth/issues/new/choose). If you want to send code, read [AGENTS.md](AGENTS.md) for build steps and ground rules, and the notes in [docs/development](docs/development/). Never include Google artwork in a contribution.

## Credits

- [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework from Zed Industries.
- [Phosphor Icons](https://phosphoricons.com), used under the MIT license (see `assets/phosphor/LICENSE`).

## License

Picasa Rebirth is released under the [MIT License](LICENSE). Phosphor icons in `assets/phosphor/` are MIT licensed (see `assets/phosphor/LICENSE`).

## Disclaimer

Picasa is a trademark of Google LLC. Picasa Rebirth is an independent fan tribute. It is not affiliated with, sponsored by or endorsed by Google. The logo is original artwork.
