# One Photo Viewer — Reverse-Engineered Mechanics & Constants

Extracted directly from `OPV_Setup_v1-21-0-0.exe` (NSIS v3.11 archive containing `One Photo Viewer.exe` v1.21.0.0 `.NET 4.0` WPF assembly and `CSHelpLib.dll`).

## 1. Window, Layout & Theme Defaults
- **Default window size**: `1280 x 720` (`722 x 1280` with 2px outer border) when `remembersize = false` (`MainWindow::.ctor`, RVA `0x154f8`, IL `0x279c..0x2b07`), with startup window state/position restoration in `MainWindow::Window_Loaded` (RVA `0x225b0`, IL `0x0006..0x02c3`).
- **Minimum window size**: `300 x 300` (`MainWindow::fitWindowNow`, RVA `0x2b06c`, IL `0x106..0x111`).
- **Top bar (`topPanel`) height**: `23.0` logical px (`MainWindow::resetImageSize` IL `0x40`, `MainWindow::setStyleNoSave` IL `0x10b`); top-edge drag threshold `Y < 20.0` (`MainWindow::grid_MouseLeftButtonDown`, RVA `0x2f14c`, IL `0x1d`).
- **Dark mode (`Ctrl+F6`)** (`MainWindow::Window_KeyUp` IL `0xe4a`, `MainWindow::setColors` RVA `0x279c8`):
  - `darkmode = true`, `darkmenu = true`
  - `border_color = #FF272727`
  - `titleColorActive = #7F2C2C2C`
  - `ContextMenu` background `#FF202020`, foreground `#FFE0E0E0` (`menuForegroundLight`)
- **Light mode (`Ctrl+F7`)** (`MainWindow::Window_KeyUp` IL `0xed9`, `MainWindow::setColors` RVA `0x279c8`):
  - `darkmode = false`, `darkmenu = false`
  - `border_color = #FFF2F2F2`
  - `titleColorActive = #7FEEEEEE`
  - `ContextMenu` background `#FFFFFFFF`, foreground `#FF000000` (`menuForegroundDark`)
- **Mixed mode**: `darkmode` and `darkmenu` set independently (`MainWindow::setColors`).
- **Background modes** (`MainWindow::setBackGround` RVA `0x27880`, `MainWindow::Window_KeyUp`):
  - `F6`: Black (`#FF000000`)
  - `F7`: White (`#FFFFFFFF`)
  - `F8` / `Ctrl+F8`: Transparent (`#02000000`, `AllowsTransparency = true`)
  - `Ctrl+Alt+Shift + Left Click` (`setBG`, RVA `0x2d510`): samples pixel color under cursor as window background.
- **Border styles (`F12`)** (`MainWindow::setStyleNoSave` RVA `0x28064`, `MainWindow::Window_KeyUp` IL `0xfd5`):
  - Cycles `Solid window` (`showFrame=false, autohideframe=false`) -> `Minimal` (`showFrame=true, autohideframe=false`, 23px translucent top bar) -> `Auto hide` (`showFrame=false, autohideframe=true`, top bar reveals on hover) -> `Windows default` (`window_style_default`).
  - `corner_radius`: `0` (sharp) or `4` (rounded corners).
- **Selection / Tool Overlays** (`mainwindow.baml`):
  - Crop selection (`cropBorder`): border `#BF008BFF`, fill `#02008BFF`.
  - Zoom selection (`zoomBorder`): border `#BF00FFA2`.
  - Eraser / Background-remover brush (`erazerBorder`): `#88888888`.

## 2. Zoom, Pan & Navigation Physics
- **Zoom step**: `+0.1` (`* 1.1`) / `-0.1` (`/ 1.1`) per wheel notch, `+` / `-` key, or `Up` / `Down` timer tick (`MainWindow::zoom`, RVA `0x2b468`, IL `0x46..0x71`; `MainWindow::grid_MouseWheel`, RVA `0x2ee00`, IL `0x00`; `MainWindow::MoveTimer_Tick`, RVA `0x2c64c`).
- **Fine zoom (`Alt`)**: when `Alt` modifier is held, `zoom` divides delta by `100.0` (`MainWindow::zoom` IL `0x0a..0x15`).
- **Zoom limits**: minimum scaled dimension `1e-5` px, maximum scaled dimension `15000.0` px (`MainWindow::zoom` IL `0xb4..0x168`).
- **Continuous keyboard pan/zoom (`MoveTimer_Tick`, RVA `0x2c64c`)**:
  - `W` / `A` / `S` / `D` (no modifiers) pans image by `50` px per timer tick (`IL_007d`).
  - `Up` / `Down` (no modifiers) continuously zooms by `+0.1` / `-0.1` per tick.
- **Cursor auto-hide in fullscreen**: `2000` ms idle (`MainWindow::fullscreen`, RVA `0x2e70c`, IL `0x08..0x0d`).
- **Slideshow defaults**: `slideTime` default `5.0` s in ctor (`10.0` s fallback in `readConfig`, clamped `[0.0, 604800.0]`), menu presets `0.1s`, `0.5s`, `1s`, `3s`, `5s`, `10s`, `20s`, `30s` (`initContextMenu` IL `0x3245..0x342d`).
- **Step rate limits (`Max step/s`)**: `20Hz`, `10Hz`, `5Hz`, `2Hz`, `1Hz` (`initContextMenu` IL `0x5209..0x5360`).

## 3. Background Removal, Eraser & Inpainting
- **Paint Eraser (`Ctrl+Shift + Left Click/Drag`)** (`MainWindow::paintTransparent`, RVA `0x2d2e4`):
  - Default `erasersize`: `30 x 30` px (`MainWindow::.ctor` IL `0x1b12..0x1b1b`).
  - Adjusted via `Ctrl+Shift + MouseWheel`, clamped `[1, 1000]` (`MainWindow::grid_MouseWheel` IL `0xbc..0xec`).
  - Paints rectangle with current `backgroundBrush` (or Transparent `#00000000` when background is `#02000000`).
- **Color-Key Background Remover (`Ctrl+Alt + Left Click/Drag`)** (`MainWindow::makeTransparent`, RVA `0x2d320`; `PixelImage::setPixels`, RVA `0x12c70`):
  - Default `removersize`: `1 x 1` px (`MainWindow::.ctor` IL `0x1b21..0x1b28`).
  - Adjusted via `Ctrl+Alt + MouseWheel`, clamped `[1, 100]` (`MainWindow::grid_MouseWheel` IL `0x1c8..0x1f4`).
  - Collects unique pixel colors within `removersize` box under cursor and replaces all matching pixels across the entire image with Transparent (or current `backgroundBrush`).
- **Selection Delete (`Delete` with active selection)** (`MainWindow::deleteSelection`, RVA `0x24db4`):
  - Fills the selected crop rectangle with Transparent (when background is `#02000000`) or current `backgroundBrush`.
- **Smart Selection Inpaint / Insert (`Insert` with active selection)** (`MainWindow::insertSelection`, RVA `0x24f80`; `PixelImage::replace`, RVA `0x12f5c`):
  - Samples top, right, bottom, and left border pixels of the selection, applies 1D circular box filter of width `21` (`IL_0066` in `insertSelection`), then blends edge samples by inverse-distance weights normalized to sum `1.0` (`PixelImage::replace` IL `0x384..0x566`).
- **Noise Removal (`Ctrl+N`)** (`MainWindow::noiseRemoval`, RVA `0x2d930`, `Shader2` `shader2.fx`):
  - 3x3 neighborhood mean with `smoothsize = 1.2` (`IL_0086`), edge weight `xx = clamp(0.01 * (1.0 / max(|rgb - meanRGB|) - 1.0), 0.0, 1.0)`, output `(1 - xx) * rgb + xx * meanRGB`.

## 4. Color Adjustment Shader (`shader1.fx`, `MainWindow::.ctor`)
Order of operations (`shader1.fx`):
1. Unpremultiply RGB by alpha.
2. Negative (`negative < 0`): `rgb = 1.0 - rgb`.
3. Gamma: `rgb = pow(rgb, 1.0 / gamma)` — slider `[0.0, 2.0]`, default `1.0`, step `0.02`.
4. Hue: Rodrigues' rotation around `(1/sqrt(3), 1/sqrt(3), 1/sqrt(3))` by `radians(hue)` — slider `[-180.0, 180.0]`, default `0.0`, step `2.0`.
5. Brightness: `rgb += brightness` — slider `[-0.5, 0.5]`, default `0.0`, step `0.01`.
6. Temperature / Tint / RGB with FCC luminance `lum = dot(rgb, (0.299, 0.587, 0.114))` and `lumfactor = 1.0 - 4.0 * (0.5 - lum)^2`:
   - `r = clamp(r + red + tint*lumfactor/2 + temp*lumfactor, 0, 1)`
   - `g = clamp(g + green - tint*lumfactor, 0, 1)`
   - `b = clamp(b + blue + tint*lumfactor/2 - temp*lumfactor, 0, 1)`
   - Temperature `[-0.6, 0.6]` (default `0.0`, step `0.005`), Tint `[-0.4, 0.4]` (default `0.0`, step `0.005`), R/G/B `[-1.0, 1.0]` (default `0.0`, step `0.02`).
7. Saturation: `lerp(lum, rgb, saturation)` — slider `[0.0, 2.0]`, default `1.0`, step `0.02`.
8. Contrast: `(rgb - 0.5) * (1.0 + contrast) + 0.5` — slider `[-1.0, 1.0]`, default `0.0`, step `0.02`.
9. Repremultiply alpha; adjust Opacity `[-1.0, 1.0]` (default `0.0`, step `0.02`).

## 5. Complete Keyboard & Mouse Bindings (`Window_KeyDown` `0x308a4`, `Window_KeyUp` `0x30f94`, `grid_Mouse*`)
- `Left` / `Right`: Previous / Next image (`R` / `F` also step Prev / Next when no modifiers)
- `PageUp` / `PageDown`: Multi-page TIFF/animated frame step
- `W` / `A` / `S` / `D`: Smooth pan Up / Left / Down / Right
- `Up` / `Down`: Smooth zoom In / Out
- `+` / `=` / `-`: Zoom in/out by `0.1` (`Alt` for fine `0.001`)
- `0` / `E` / Double-click / Middle-click: `scaleSwitch` (toggle Fit <-> 100%)
- `Ctrl+Up` / `Ctrl+Down`: `resetImageSize` (Stretch / Fit mode)
- `Ctrl+Left` / `Ctrl+Right`: Rotate `-90` / `+90` degrees
- `Shift+Left` / `Shift+Right`: Mirror horizontal
- `Shift+Up` / `Shift+Down`: Mirror vertical
- `Alt+Left` / `Alt+Right`: Free rotate `-0.5` / `+0.5` degrees (`LeftAlt` release resets state via `freeRotateReset`)
- `Ctrl+A`: Select entire window area as crop rectangle
- `Enter`: Crop to selection (`cropImage`)
- `Delete`: Delete selection (`deleteSelection`) or move file to Trash (`Shift+Delete` permanent delete)
- `Insert`: Smart edge-inpaint selection (`insertSelection`)
- `Ctrl+C` / `Ctrl+X` / `Ctrl+V`: Copy / Cut selection / Paste clipboard
- `Ctrl+O` / `Ctrl+S` / `AltGr+S` (`Ctrl+Alt+S`) / `Ctrl+Shift+S`: Open / Save / Save as / Save selection as
- `Ctrl+E` / `Ctrl+F` / `Ctrl+B`: Open with / Show in folder / Set as desktop wallpaper
- `Ctrl+G` / `Shift+G`: Make GIF from loaded images / Toggle animation playback
- `Ctrl+I` / `Shift+I` / `Ctrl+D`: View EXIF metadata / View GPS on Google Maps / Toggle info bar
- `Ctrl+K` / `Ctrl+M` / `Ctrl+N`: Keymap editor / Batch script macro / Noise removal (`shader2`)
- `Ctrl+P` / `Shift+P`: Print preview / Print
- `Ctrl+Q` / `Ctrl+W` / `Ctrl+Z`: Reset color adjustments / Redo color adjustments / Reset view & edits
- `Ctrl+R`: Apply Resize
- `Ctrl+T`: Edit text config
- `Ctrl+1` / `Ctrl+2` / `Ctrl+3`: Toggle Toolbar / Toggle Thumbnails / Toggle Auto-hide Thumbnails
- `F1` / `Ctrl+F1`: Help / Release notes
- `F2` / `Shift+F2` / `Ctrl+F2`: Rename file / Show config dialog / Open config folder
- `F3` / `F4` / `Alt+F4` / `F5`: Toggle Move-Zoom entire window / Always on top / Exit / Refresh
- `F6` / `Ctrl+F6`: Black background / Dark mode + Black background
- `F7` / `Ctrl+F7`: White background / Light mode + White background
- `F8` / `Ctrl+F8`: Transparent background (`#02000000`)
- `Space` / `F9` / `F10`: Toggle / Start / Stop Slideshow
- `F11`: Toggle Fullscreen (`maxminfull`)
- `F12`: Cycle Border style
- `Escape`: Cancel background removal -> Close if `exit_by_escape` -> Hide crop selection -> Stop slideshow & Minimize

## 6. Supported Formats (`MainWindow::.ctor` IL `0x45..0x1fa`)
- **Standard**: `jpg`, `jpeg`, `jpe`, `jif`, `jfif`, `jfi`, `png`, `bmp`, `gif`, `tif`, `tiff`, `ico`, `wmp`, `webp`, `heic`, `heif`.
- **Extended/RAW**: `3fr`, `arw`, `kdc`, `dng`, `erf`, `fff`, `mrw`, `nef`, `orf`, `pef`, `raf`, `raw`, `rw2`, `srw`, `cr2`, `cr3`, `nrw`, `avif`.
- **Default save format**: `.png`, default `jpeg_quality` (90).

## 7. Picasa Photo Viewer Animations (`picasa39-setup.exe` -> `GooglePhotoViewer.exe`)
- **Normalized exponential ease curve** (`0x42ea50` + `0x504dc0`): `(1 - exp(-8 * t)) / (1 - exp(-8))` (clamped `[0, 1]`), giving fast response with smooth asymptotic settle.
- **Cubic smoothstep curve** (`0x42ea30`): `t * t * (3 - 2 * t)`.
- **Zoom factor & limits** (`0x42fb9d`, `0x42f8d0`, `0x42faad`, `0x42f590`): `1.15^steps` wheel/key multiplier, zoom clamped `[0.01, 100.0]` (Fit/100% animation `0.55–0.60 s`, wheel zoom glide `0.24 s`), cursor-anchored pan locked linearly to scale progression.
- **Forward / Reverse photo transition** (`0x41c3e0` -> `0x41c9c0`, `0x42c930` -> `0x42c9d8`, `0x422e70`): directional horizontal slide + crossfade transition (`0.20–0.32 s`, easing via `0x42ea50`).
- **Filmstrip & Thumbnail Container** (`0x425bc0` `ss/filmstrip`, `0x440310` filmstrip layout/scroll, `0x4409a0` `ss/filmcontainer`): async thumbnail strip with thread-safe container visibility & smooth photo-change centering.
- **Status & Viewer HUD Bindings** (`0x42f0e0` `ss/statustext` + `ss/zoomtext`, `0x424e30` `ss/fullscreen` / `ss/next` / `ss/prev` / `ss/zoom_plus` / `ss/zoom_minus` action bindings, `0x428c20` `ss/previewimage` + `ss/actions` layout): timed zoom HUD reveal & action pill layout.

## 8. Cross-Platform Notes (Estimated / Adapted for macOS, Windows & Linux)
- File dialogs, Trash deletion, Clipboard, Show-in-folder, Open-with, Wallpaper setting, and Printing use native macOS (`open`, `osascript`, `lpr`, AppKit/CoreFoundation/rfd), Linux (`xdg-open`, `gsettings`, `lpr`, GTK/XDG/wmctrl/rfd), and Windows (`SetWindowPos`, Win32/rfd) backends (`estimated` platform bindings).
- Extended UI polish & overlay ergonomics: `border_width` default `2.0 px` (`1.0..=6.0`), `bar_opacity` default `0.82` (`0.30..=1.0`), `thumbnail_animations` toggleable (`true`), `minimum_window_size` relaxed to `120 x 120 px` for narrow transparent overlays, single-key screen-control handover (`Backslash` `\`, Carbon global hotkey return on macOS & `VK_OEM_5` on Windows), and macOS strict overlay mode (`CanJoinAllSpaces | IgnoresCycle | FullScreenAuxiliary | CanJoinAllApplications`, `NSApplicationActivationPolicyAccessory`, `level = 2000`, `isOnActiveSpace` auto-rejoin).
