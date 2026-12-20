# Changelog

All notable changes to Picasa Rebirth are listed here.

## 2.0.0

Picasa Rebirth 2.0 is a full rebuild on GPUI (the UI framework behind the Zed editor), with a new macOS-style look and native builds for Windows, macOS and Linux.

### New
- **Library**: folders grouped by year in a sidebar, a resizable thumbnail grid, stars, search and a Photo Tray.
- **Viewer**: dark full-window viewer with a frosted control bar, smooth zoom, a filmstrip you can show or hide (`Ctrl+2`), and GIF/animation playback.
- **Edit**: Basic Fixes, Tuning and Effects, with undo history.
- **Slideshow**: interval presets (2 to 60 s), a custom timer, a manual-advance mode, and `Space` to start or pause.
- **Overlay**: pin on top (`F4`), Ghost opacity, click-through, border styles and overlay fullscreen (`F11`).
- **Settings**: a new settings window with a shortcut editor and macros.
- **Open directly**: open a photo from Explorer, "Open with", `Ctrl+O` or by dragging it in, without adding its folder to the Library. The Windows installer script adds Picasa Rebirth to "Open with" without changing your default app.
- New five-petal app icon.
- Windows release builds no longer open a console window.

### Downloads
- Windows: `PicasaRebirth-Windows.zip`. Unzip and run `PicasaRebirth.exe`.
- macOS: `PicasaRebirth-macOS.zip`.
- Linux: `PicasaRebirth-Linux.zip` (.deb and binary).

### Known limits
- The macOS and Linux builds pass CI but have not been tested by hand yet.
- Nearest-pixel zoom is not available in this version.

## 1.21.0

The last release built on eframe/egui, before the GPUI rebuild.
