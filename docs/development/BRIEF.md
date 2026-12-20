# Picasa Rebirth 2.0 — Design Brief

Product and technical direction for the 2.0 rebuild.

## What we are building
Picasa Rebirth is a tribute to Google's abandoned Picasa, but more feature-rich. Version 2.0 is a
full UI/UX rebuild that should feel like **a stock macOS app built by Apple in collaboration with
Google**: Apple's materials, spacing, typography and restraint (frosted-glass/vibrancy sidebars and
toolbars, unified title bar, SF-style iconography), with Google Material colour science for the palette.
It must look and work the same on **macOS, Windows and Ubuntu**.

## Product shape
- **Library** (start screen): sidebar of folders grouped by year with counts; thumbnail grid with sticky
  per-folder headers (name, date, count) and a thumbnail-size slider; a Picasa-style **Photo Tray** at the
  bottom for holding a selection with actions (Rotate, Slideshow, Export, Delete…).
- **Viewer**: double-click opens the photo in a dark viewer with the existing zoom/slide animations, a
  frosted floating control pill (prev/next, slideshow, rotate, zoom, star, info) and an auto-hiding filmstrip.
- **Edit panel**: Picasa's Basic Fixes / Tuning / Effects tabs as a slide-in side panel, wired to the
  existing crop, colour, resize, background-removal and other tools.
- **Everything the current app can do must still work** (overlay/ghost/click-through/always-on-top, shortcuts,
  keymap editor, macros, GIF maker, print, metadata/EXIF, rename/delete/trash, clipboard…). The text toolbar
  moves into the edit panel, right-click menu and a compact corner group.
- Light theme by default, optional dark theme.

## Logo
An **homage**, not a trace of Google's trademark: a pinwheel/aperture of five rounded overlapping petals in
the spirit of Picasa's mark, drawn with our own geometry, where each petal uses the **complementary colour**
(255-R, 255-G, 255-B) of Picasa's original petal colours (red #EA4335→#15BCCA, yellow #FBBC05→#0443FA,
green #34A853→#CB57AC, purple #8E24AA→#71DB55, blue #4285F4→#BD7A0B). Must read well from 16 px to 1024 px.
Outputs: master SVG + .ico (Windows), .icns (macOS), PNG set (Linux), and the in-app vector version.

## Technical direction
- Rewrite the UI from eframe/egui to **GPUI** (Zed's Rust UI framework, https://github.com/zed-industries/gpui)
  for GPU-accelerated native rendering on all three OSes. Keep UI-agnostic logic (image ops, EXIF, keymap,
  macros, config) and adapt it rather than rewriting it.
- **Slim the code** following the ponytail philosophy (reference repo below): the best code is code never written —
  delete dead code, unused deps (e.g. `chrono`), duplicate paths and speculative options.

## Building
- Windows: build from PowerShell with the MSVC environment loaded, never from Git Bash (Git's `link.exe`
  shadows the MSVC linker). `cargo build --release`.
- A clean release build takes about 10+ minutes (LTO).
- CI (`.github/workflows/build-all.yml`) builds macOS, Windows and Linux on every push.
- Never copy Google's Picasa logo or other Google artwork.
