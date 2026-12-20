# Picasa Rebirth - Feature Inventory (parity checklist for the GPUI rewrite)

Source of truth: `src/*.rs` (main, app, ui, config, keymap, macro_script, image_ops, effects, metadata, platform), `README.md`, `MECHANICS.md`, `mechanics.json`.
Every item is a checkbox the rewrite must tick. References are `file:line` into the current egui/eframe code.

Legend for coupling tags:
- `[AGNOSTIC]` pure logic, no egui/eframe types; can be lifted into the new crate unchanged.
- `[EGUI]` uses egui/eframe types (`Context`, `Ui`, `Pos2`, `Rect`, `Vec2`, `TextureHandle`, `ViewportCommand`, `eframe::Frame`) and must be re-expressed in GPUI.
- `[MIXED]` logic is portable but the signature or a few lines touch egui types.
- `[OS]` calls OS APIs directly (see section 14).

Line numbers are for the files as read at the start of the rebuild. Note `app.rs` holds state and actions; `ui.rs` holds the frame loop, input, drawing and all windows.

---

## 1. Command line, startup, process model

- [x] CLI `--screenshot <file.png>`: render ~115 frames without taking focus, request a viewport screenshot, save PNG, close window. Disables slide/zoom animations, preloading, topmost sync, click-through. `main.rs:25-28`, `main.rs:78-85`, `ui.rs:341-379` (`screenshot_frames >= 115`, `ui.rs:374`) `[EGUI]`
  - [x] Screenshot mode: window created inactive (`with_active(false)`), Windows level `AlwaysOnBottom` `main.rs:79-85`
  - [ ] macOS screenshot: event loop `with_activate_ignoring_other_apps(false)` `main.rs:95-100`
- [x] CLI `--reset-config`: write default config and use it `main.rs:29-30`, `main.rs:36-39` `[AGNOSTIC]`
- [x] CLI positional `<path>` (first non-dash arg): open image or folder at startup `main.rs:31-33`, `app.rs:397-399` `[AGNOSTIC]`
- [x] Windows release build is GUI subsystem (no console) `main.rs:2`
- [x] Initial window size: saved size (min 300x300) when `remember_size`, else 1280x720 `main.rs:44-51` `[AGNOSTIC]`
- [ ] Min inner size 120x120 (relaxed for narrow overlays) `main.rs:62`
- [x] Window transparent always on (`with_transparent(true)`) `main.rs:63`
- [ ] Decorations only when border style is `SystemDefault` and not starting native fullscreen `main.rs:64`
- [ ] Start always-on-top when `always_on_top` `main.rs:65-69`
- [x] Restore position when `remember_position` and a saved pos exists `main.rs:72-76`
- [ ] Start native fullscreen only if `remember_fullscreen && was_fullscreen && !always_on_top && background != Transparent && overlay_opacity >= 0.99` `main.rs:53-57`
- [ ] macOS: start with `ActivationPolicy::Accessory` when always-on-top and not fullscreen/screenshot `main.rs:92-105`
- [ ] System UI font loading: first existing of SFNS/SFCompact/HelveticaNeue (macOS), Ubuntu-R/DejaVuSans/LiberationSans (Linux), segoeui (Windows) as proportional; SFNSMono/DejaVuSansMono/consola as monospace `main.rs:122-161` `[EGUI]` (font-path list is reusable data)
- [x] Window title "Picasa Rebirth" `main.rs:60`
- [ ] Drag-and-drop of files/folders onto window: 1 path -> `open_path`, many -> `open_multiple` `ui.rs:381-397` `[MIXED]`
- [ ] On exit: clear macOS topmost state `ui.rs:290-292`

## 2. Configuration (`AppConfig`, JSON, serde default)

Location: `ProjectDirs("com","PicasaRebirth","Picasa Rebirth")` config dir, file `picasa_rebirth.config.json`; subdirs `keymaps/`, `macro/` `config.rs:298-321`. Legacy migration from `OnePhotoViewer / One Photo Viewer / opv.config.json` `config.rs:306-309`, `config.rs:333-343`. `block_config_save` disables all saves `config.rs:350-352`. `remember_bg=false` forces Black at load `config.rs:327-329`. All `[AGNOSTIC]`.

Window and chrome
- [x] `block_config_save` (false) - never write config `config.rs:170`
- [x] `border_style` (Minimal) - SolidWindow | Minimal | AutoHide | SystemDefault; F12 cycles; labels "Solid window / Minimal / Auto hide / OS default" `config.rs:171`, `config.rs:32-57`
- [ ] `border_width` (2.0, range 1.0..=6.0) `config.rs:172`, `ui.rs:159`
- [ ] `bar_opacity` (0.82, range 0.30..=1.0) - top bar, toolbar, filmstrip, border alpha `config.rs:173`
- [ ] `corner_radius` (8; menu toggles 0/8) `config.rs:174`, `ui.rs:1956-1960`
- [x] `dark_mode` (true), `dark_menu` (true) -> `ThemeMode` Dark/Light/Mixed via `theme_mode()`/`apply_theme_mode()` which also sets `border_color` (#3E3E46 dark/mixed, #C8C8D0 light) `config.rs:175-176`, `config.rs:362-388`
- [x] `border_color` ([0x3e,0x3e,0x46,0xff]); legacy #272727 is lifted to (0x4a,0x50,0x5c) at draw time `config.rs:177`, `ui.rs:199-211`
- [x] `background` (Black) - Black | White | Transparent | Custom([r,g,b,a]); `to_rgba()` black/white/(0,0,0,0)/custom `config.rs:6-29`
- [ ] `remember_bg` (true), `remember_position` (false), `remember_size` (false), `remember_fullscreen` (false) `config.rs:179-182`
- [ ] `window_size` ([1280,720]), `window_pos` (None), `was_fullscreen` (false) - updated every frame from `outer_rect` while not fullscreen `config.rs:183-185`, `ui.rs:135-144`
- [x] `always_on_top` (false) `config.rs:186`
- [x] `overlay_opacity` (1.0, clamp 0.10..=1.0) `config.rs:194`

View and navigation
- [ ] `fit_window` (false) - left-drag moves the window instead of panning (XOR with Shift) `config.rs:187`, `ui.rs:892`
- [x] `fit_window_at_resize` (false) - declared, no behaviour found `config.rs:188`
- [ ] `stretch` (false) - fit mode enlarges small images; Ctrl+Up sets true, Ctrl+Down sets false `config.rs:189`, `app.rs:667`, `app.rs:1700`, `app.rs:1715`
- [ ] `loop_images` (true) - ring wraps `config.rs:190`
- [ ] `random_order` (false) `config.rs:191`
- [ ] `zoom_effect` (false) - slideshow Ken-Burns: scale *= 1.0008 per frame `config.rs:192`, `ui.rs:423-426`
- [ ] `smooth_animations` (true) - enables spring zoom, slide transition, 1.15 wheel factor `config.rs:193`
- [ ] `wheel_step` (false) - wheel switches images instead of zooming `config.rs:195`, `ui.rs:853-858`
- [ ] `exit_by_escape` (false) `config.rs:196`
- [ ] `max_step_hz` (20; menu 20/10/5/2/1) - throttle for next/prev `config.rs:212`, `app.rs:579-587`
- [ ] `scaling_threshold` (2.0) - zoom >= this uses NEAREST sampling when not animating `config.rs:215`, `app.rs:899-901` **Dropped in stage 8**: GPUI 0.3 `paint_image` has no sampler choice; slider removed, field still read for legacy JSON.
- [ ] `natural_sort` (true), `subfolders_at_folder_open` (false) `config.rs:218`, `config.rs:182`
- [ ] `auto_hide_prev_next` (true) - edge arrows only appear within 70 px of left/right edge `config.rs:201`, `ui.rs:1099-1102`

Panels and info
- [ ] `show_toolbar` (false, Ctrl+1), `show_thumbnails` (false, Ctrl+2), `auto_hide_thumbnails` (false, Ctrl+3), `thumbnail_animations` (true), `thumbnail_size` (96.0) `config.rs:197-200`, `config.rs:228`
- [ ] Title info toggles: `show_app_name`, `show_scale`, `show_filename`, `show_date`, `show_time`, `show_dimensions`, `show_filesize` (all true) `config.rs:202-208`, `app.rs:1517-1549`
- [ ] `show_info_bar` (false, Ctrl+D) - floating caption/info card `config.rs:209`
- [ ] `toolbar: ToolbarConfig` - 19 booleans all true: open, save, save_as, delete, print, reset, crop, copy, paste, rotate_left, rotate_right, resize, color, info, maps, always_on_top, background, slideshow, menu `config.rs:118-165`

Slideshow and tools
- [ ] `slide_time_sec` (5.0; presets 0.1/0.5/1/3/5/10/20/30; floor 0.05 at use) `config.rs:210`, `ui.rs:416`, `ui.rs:1836`
- [ ] `slideshow_start` (false) `config.rs:211`, `app.rs:347`
- [ ] `eraser_size` ([30,30], wheel +-4 clamp 1..=1000) `config.rs:213`, `ui.rs:839-845`
- [ ] `remover_size` ([1,1], wheel +-1 clamp 1..=100) `config.rs:214`, `ui.rs:846-852`
- [x] `viewer_color: ColorAdjustments` - global viewer colour correction combined with per-image colour `config.rs:222`, `effects.rs:130-145`

I/O and prompts
- [ ] `jpeg_quality` (90; slider 10..=100; clamp 1..=100 at encode) `config.rs:216`, `image_ops.rs:357`
- [ ] `default_save_format` (".png") `config.rs:217`
- [x] `save_dialog_disable` (false) - declared, unused `config.rs:220`
- [x] `refresh_image_if_edited` (true) - declared, unused `config.rs:221`
- [ ] `last_directory` ("") - set on open, used as initial dialog dir `config.rs:224`
- [ ] `never_ask_trash`, `never_ask_perm_delete` (false) - suppress delete prompts `config.rs:225-226`
- [ ] `active_keymap_path` (None) - keymap auto-loaded at start `config.rs:227`, `app.rs:238-242`
- [x] Config editor window edits raw JSON, "Apply & Save" / "Reset to Defaults" `ui.rs:2830-2866`
- [ ] `ColorAdjustments` (12 fields, defaults brightness 0, contrast 0, saturation 1, hue 0, gamma 1, temperature 0, tint 0, red/green/blue 0, opacity 0, negative false), `is_identity()` eps 1e-5 `config.rs:66-116` `[AGNOSTIC]`

## 3. Keyboard shortcuts (all dispatched through `execute_key_combo`, `app.rs:1653-1923`)

Key names are produced by `key_to_name` (`keymap.rs:44-62`): arrows -> Left/Right/Up/Down, Plus and Equals -> `OemPlus`, Minus -> `OemMinus`, others `format!("{key:?}")` (so digits are `Num0`..`Num9`, letters `A`..`Z`, `F1`..`F12`, `Backslash`). Ctrl = ctrl OR mac_cmd OR command (`keymap.rs:16-23`). Only non-repeat key-down events are dispatched `ui.rs:538-549`. Keys are blocked while `has_modal_open()` (rename, config editor, keymap recording, delete prompt) `ui.rs:509-514`, `ui.rs:169-171`. Every dispatched combo is also appended to the macro when recording `app.rs:1654-1656`.

Navigation
- [x] Left / R: previous image (no mods) `app.rs:1674-1676`, `app.rs:1719`
- [x] Right / F: next image (no mods) `app.rs:1685-1687`, `app.rs:1720`
- [x] PageUp / PageDown: previous / next frame of multi-frame image (wraps) `app.rs:1721-1742`
- [x] Space: toggle slideshow `app.rs:1844-1847`; F9 start `app.rs:1894-1897`; F10 stop `app.rs:1898`

View
- [ ] W/A/S/D (no mods, held): pan 50 px per frame, cancels fit mode and zoom spring `ui.rs:568-593`
- [ ] Up / Down (no mods, held): continuous zoom +-0.1 per frame `ui.rs:594-601`
- [ ] + / = and -: zoom +-0.1 (Alt = /100 fine) `app.rs:1743-1744`
- [x] 0 / E (no mods), Ctrl+0: toggle Fit <-> 100% `app.rs:1745-1746`
- [x] Ctrl+Up: fit with stretch on; Ctrl+Down: fit with stretch off `app.rs:1698-1717`
- [ ] F3: toggle `fit_window` (drag moves window) `app.rs:1867-1870`
- [x] F5: reload current image (discards edits) `app.rs:1876`
- [x] F11: toggle fullscreen `app.rs:1899`
- [x] F12: cycle border style `app.rs:1900`
- [ ] Ctrl+1 toolbar, Ctrl+2 thumbnails, Ctrl+3 auto-hide thumbnails `app.rs:1747-1758`
- [ ] Ctrl+D: toggle info overlay `app.rs:1774-1777`

Editing
- [x] Ctrl+Left / Ctrl+Right: rotate 90 CCW / CW `app.rs:1668-1669`, `app.rs:1679-1680`
- [x] Shift+Left / Shift+Right: mirror horizontal (both do the same; Right also mirrors H) `app.rs:1670-1671`, `app.rs:1681-1682`
- [x] Shift+Up / Shift+Down: mirror vertical `app.rs:1690-1691`, `app.rs:1705-1706`
- [ ] Alt+Left / Alt+Right: free-rotate -0.5 / +0.5 deg per press; releasing Alt resets the free-rotate base `app.rs:1672-1673`, `app.rs:1683-1684`, `ui.rs:552-566`
- [x] Ctrl+A: select visible image area as crop `app.rs:1759`
- [x] Enter: apply crop `app.rs:1835`
- [x] Delete: with selection -> fill selection with background; otherwise request delete to trash; Shift+Delete -> permanent `app.rs:1836-1842`
- [x] Insert: inpaint selection from edges `app.rs:1843`
- [x] Ctrl+C copy, Ctrl+X cut (copy then delete selection), Ctrl+V paste `app.rs:1768-1773`
- [x] Ctrl+N: noise removal (shader2, smooth 1.2) `app.rs:1811`
- [x] Ctrl+R: toggle resize dialog `app.rs:1825`
- [ ] Ctrl+Q: reset colour adjustments (stores redo); Ctrl+W: redo colour `app.rs:1823-1824`
- [ ] Ctrl+Z: reset all (reload image, clear colour/crop/free-rotate) `app.rs:1834`

Files and system
- [x] Ctrl+O open dialog `app.rs:1812`; Ctrl+S save `app.rs:1828`; Ctrl+Alt+S save as `app.rs:1826`; Ctrl+Shift+S save selection as `app.rs:1827`
- [ ] Ctrl+E open with; Ctrl+F show in folder; Ctrl+B set wallpaper `app.rs:1778-1787`, `app.rs:1760-1767`
- [ ] F2 rename; Shift+F2 config editor; Ctrl+F2 open config folder (reveals config file) `app.rs:1850-1866`
- [ ] Ctrl+T config editor `app.rs:1829-1833`
- [x] Ctrl+I toggle EXIF window; Shift+I open GPS in Google Maps (toast "No GPS metadata in this image" if none) `app.rs:1799-1808`
- [ ] Ctrl+P toggle print preview; Shift+P send straight to `lpr` `app.rs:1813-1822`
- [x] Ctrl+G: GIF maker; Shift+G: toggle animation playback of current animated image `app.rs:1788-1798`
- [ ] Ctrl+K keymap editor; Ctrl+M macro window `app.rs:1809-1810`
- [ ] F1 help; Ctrl+F1 about/release notes `app.rs:1848-1849`

Window/overlay
- [ ] F4 toggle always-on-top; Alt+F4 close `app.rs:1871-1875`
- [x] F6 black bg (Ctrl+F6 also dark theme); F7 white bg (Ctrl+F7 also light theme); F8 transparent bg (leaves native fullscreen first) `app.rs:1877-1893`
- [x] Alt+Up / Alt+Down: overlay opacity +-0.05 with toast "Overlay opacity: N%" `app.rs:1692-1697`, `app.rs:1707-1712`
- [x] Alt+G: toggle Ghost overlay (opacity 0.58 + always on top, or back to 1.0) `app.rs:1791-1793`, `app.rs:1431-1442`
- [x] Backslash `\` (no mods): toggle click-through / hand-over `app.rs:1901`
- [ ] Escape priority chain: exit_by_escape -> close; else clear crop; else close context menu; else hide info bar; else stop slideshow and (fullscreen -> exit fullscreen, else minimize) `app.rs:1902-1920`
- [ ] Unmapped/`None` key does nothing `app.rs:1666`

## 4. Mouse, trackpad and pointer behaviour (`ui.rs:801-984`) `[EGUI]`

- [ ] Wheel: zoom around cursor. Line unit = delta*0.1; Page unit = delta*0.15; Point unit = delta/240*0.1; clamp +-0.08 per frame; Alt = fine (/100) `ui.rs:817-863`
- [ ] Wheel with `wheel_step` and no Ctrl: step prev/next when |delta|>1 `ui.rs:853-858`
- [ ] Ctrl+Shift+wheel: eraser size +-4; Ctrl+Alt+wheel: colour-key sample size +-1 `ui.rs:839-852`
- [x] Trackpad pinch (`zoom_delta`) -> `zoom_pinch` factor clamp 0.90..1.12 `ui.rs:810-814`, `app.rs:701-735`
- [x] Double-click left: toggle Fit <-> 100% `ui.rs:866-868`
- [x] Middle click: toggle Fit <-> 100% `ui.rs:929-931`
- [x] Middle drag (>20 px both axes): zoom to the dragged box (zoom spring omega 10.5), else treated as click `ui.rs:905-928`; box drawn `#BF00FFA2` 1.5 px `ui.rs:993-1002`
- [ ] Left drag: pan (cancels fit mode), or `StartDrag` window move when `fit_window ^ Shift` `ui.rs:891-899`
- [x] Ctrl+Shift + left click/drag: eraser brush `ui.rs:887-890`
- [x] Ctrl+Alt + left click/drag: colour-key background remover `ui.rs:883-886`
- [ ] Ctrl+Alt+Shift + left click: sample pixel as window background (`Custom`) `ui.rs:879-882`
- [ ] Right drag (>6 px): crop selection in image coords, aspect locked if `crop_aspect` set `ui.rs:940-962`
- [ ] Right click (no drag): open context menu at cursor `ui.rs:963-974`
- [ ] Left/middle click in viewport closes the context menu `ui.rs:976-983`
- [ ] Brush cursor outline `#88888888` sized `brush*zoom` (min 4 px) `ui.rs:1004-1024`
- [ ] Crop box: fill `#008BFF18`, stroke `#008BFFBF` 1.5 px, with floating "WxH" bar: Crop / Copy / Del / Inpaint / X `ui.rs:1026-1091`
- [ ] Prev/next edge arrows: 38 px circular glass buttons, tooltips "Previous image (Left)" / "Next image (Right)" `ui.rs:1094-1152`
- [ ] Fullscreen cursor auto-hide after 2000 ms idle `ui.rs:432-435`
- [ ] Top-edge hover (<= 26 px, 58 px with toolbar) reveals auto-hide top bar `ui.rs:449-464`
- [ ] Auto-hide filmstrip reveals when pointer within `thumbnail_size + 30` px of bottom `ui.rs:466-478`

## 5. Context menu (right click; also top bar right click, toolbar "Menu") `ui.rs:1674-2202` `[EGUI]`

Panel: min width 256, radius 12, position clamped to window (260 x 450 margin) `ui.rs:1677-1703`; header logo + "Picasa Rebirth - Community" `ui.rs:1704-1710`; rows via `menu_row(label, shortcut)` 24 px high `ui.rs:2903-2935`.

- [ ] Copy to clipboard (Ctrl+C); Paste clipboard (Ctrl+V) `ui.rs:1712-1719`
- [x] Open (Ctrl+O); Save (Ctrl+S); Save as (Ctrl+Alt+S) `ui.rs:1721-1732`
- [x] Save selection as (PNG) (Ctrl+Shift+S) - only when a selection exists `ui.rs:1733-1738`
- [ ] Open with (Ctrl+E); Show in folder (Ctrl+F); Use as wallpaper (Ctrl+B, silent on error); Delete (Del / Shift+Del; always trash) `ui.rs:1739-1760`
- [ ] Submenu "Crop selection (Enter)": Apply crop; Select window area (Ctrl+A); Clear selection (Esc, only with selection); 18 aspect presets (`CROP_PRESETS`, `ui.rs:18-37`): Crop free, 16:9, 14:8.5 Legal Landscape, 16:10, 17:11 Ledger, 3:2, 17:10 A4 Landscape, 4:3, 11:8.5 Letter Landscape, 1:1, 8.5:11 Letter Portrait, 3:4, 10:17 A4 Portrait, 2:3, 11:17 Tabloid, 10:16, 8.5:14 Legal Portrait, 9:16 (sets `crop_aspect` then selects window area) `ui.rs:1763-1784`
- [ ] Submenu "Rotate image": Left, Right, Mirror horizontal, Mirror vertical, free-rotate slider -45..45 deg `ui.rs:1786-1812`
- [ ] Resize image (Ctrl+R); Color adjustment `ui.rs:1814-1821`
- [ ] Submenu "Slideshow": Start/Stop (Space); interval presets 0.1/0.5/1/3/5/10/20/30 s (checked); checkboxes Zoom effect, Infinite loop, Random `ui.rs:1824-1856`
- [ ] Submenu "Background & PNG transparency": Ghost video compare (Alt+G; label says 45% but code uses 58%); Window opacity slider 10..100 and preset buttons 25/45/65/85/100; Auto-remove background (PNG); Color tolerance slider 0..80 (default 18); Transparent/Black/White background; help text for brush shortcuts; Eraser px slider 1..256; Key sample px slider 1..32 `ui.rs:1859-1923`
- [ ] Top-level Black (F6) / White (F7) / Transparent (F8) background rows (duplicate of submenu) `ui.rs:1924-1935`
- [ ] Submenu "Border style (F12)": four styles (selectable), Rounded corners checkbox, Border width 1..6 step 0.5, "UI & border opacity %" 30..100 `ui.rs:1938-1975`
- [ ] Submenu "Information displayed": View image information (Ctrl+I), checkboxes Short app name, Zoom level, Filename, Date taken, Time taken, Pixel dimensions, File size, Image description (Ctrl+D) `ui.rs:1977-2007`
- [ ] Submenu "More settings": Configure toolbar; Show toolbar (Ctrl+1); Show thumbnails (Ctrl+2); Auto hide thumbnails (Ctrl+3); Animate thumbnail loading; Window color theme (Dark Ctrl+F6 / Light Ctrl+F7 / Mixed); Max step/s (20/10/5/2/1 Hz); Viewer color correction; JPEG quality slider; Edit keyboard shortcuts (Ctrl+K); Batch script / Macro (Ctrl+M); Make GIF animation (Ctrl+G); Noise removal (Ctrl+N); Show config file (Shift+F2); Open config folder (Ctrl+F2); Release notes (Ctrl+F1); checkboxes Sort images naturally, Move/zoom entire window (F3), Always on top (F4), Remember size, Remember position, Remember full screen, Remember background, Switch images with mouse wheel, Open small images outstretched, Smooth Picasa zoom & slide transitions, Exit by Esc `ui.rs:2009-2132`
- [ ] Bottom rows: Always on top (F4), Fullscreen (F11), Hand over control to app behind (`\`), Info overlay (Ctrl+D), Thumbnail strip (Ctrl+2), Print (Ctrl+P), Help (F1), Exit (Alt+F4); checked state shown as "[x] " prefix `ui.rs:2134-2194`

## 6. Windows, dialogs and overlays

Top bar `ui.rs:1154-1379` `[EGUI]`
- [ ] 24 px (20 when ultra-narrow < 170 px; narrow < 270 px) translucent bar with title text from `title_summary()` joined by "  |  " (app name, zoom %, `*`dirty filename, date, time, WxH, size, `[i/n]`) `app.rs:1517-1549`
- [x] Visible: Minimal always (not fullscreen/overlay); AutoHide on hover; SolidWindow/SystemDefault never `ui.rs:438-464`
- [ ] macOS: traffic-light dots Close/Minimize/Fullscreen (#FF5F57, #FFBD2E, #28C840, 11 px) `ui.rs:1192-1244`
- [ ] Non-macOS: buttons Full/Win, `_` minimize, `[ ]` maximize/restore, `X` close `ui.rs:1345-1375`
- [x] Buttons: Pass (click-through), Ghost / N%, Top / Top* (always on top) `ui.rs:1297-1343`
- [ ] Drag title to move window; double-click toggles maximize; right-click opens context menu `ui.rs:1283-1295`
- [ ] Logo glyph at left `ui.rs:1246-1249`

Toolbar (Ctrl+1) 32 px `ui.rs:1381-1484` `[EGUI]`
- [ ] Buttons (each gated by `ToolbarConfig`): Open, Save, SaveAs, Del, Print, Reset, Crop (select-all or apply), Copy, Paste, RotL, RotR, Resize, Color, Info, Maps, Pin/Unpin, BG (Black -> White -> Transparent -> Black), Slide/Stop, Menu `ui.rs:1402-1480`
- [ ] "Configure Toolbar" window: 19 checkboxes `ui.rs:2868-2898`

Filmstrip (Ctrl+2/3) `ui.rs:1494-1625` `[EGUI]`
- [ ] Height `thumbnail_size + 24`; horizontal scroll; tile `ts x (ts+10)`; current tile border 2.5 px #15BCCA and scale 1 + 0.08*ease(0.24 s); hover scale 1.04, border 1.5; click selects index `ui.rs:1503-1556`
- [ ] Thumbnail reveal: fade smoothstep + pop 0.90 -> 1.00 over 0.22 s `ui.rs:1559-1571`
- [ ] Loading shimmer: gray 52 + sin(time*5 + idx*0.55)*45 pulse `ui.rs:1583-1595`
- [ ] Centre current tile with animated scroll (1800 pt/s, 0.16-0.30 s) when index changes `ui.rs:1597-1610`
- [ ] Thumbnails decoded at max 128x128 `image::imageops::thumbnail` by worker pool `app.rs:287-291`

Info overlay (Ctrl+D) `ui.rs:1627-1672` `[EGUI]`
- [ ] Floating card: file name (strong), `WxH`, single-line "Caption / notes..." edit (140 px, in-memory only), x button

Toast `ui.rs:253-284` `[EGUI]`
- [ ] Bottom-centre pill, 3 s lifetime, radius 16, dark `rgba(24,27,35,232)` / light `rgba(246,247,251,238)`, offset above filmstrip by 20 px

Zoom HUD `ui.rs:662-683` `[EGUI]`
- [ ] 68x26 pill bottom-right showing "N%" for 900 ms after any zoom (`app.rs:680`)

Welcome / no-image view `ui.rs:693-799` `[EGUI]`
- [ ] Card 470x196 (compact logo + name if viewport < 260 px wide), "COMMUNITY EDITION" badge, hint "Drop an image or folder - Right-click anywhere for tools", buttons: Open Image (Ctrl+O), Shortcuts (F1), About / Notes, Ghost Overlay / Ghost N%

Colour Adjustment window `ui.rs:2216-2245`, `ui.rs:2937-2956` `[EGUI]`
- [ ] Sliders: Brightness -0.5..0.5 step 0.01; Contrast -1..1 step 0.02; Hue -180..180 step 2; Saturation 0..2 step 0.02; Gamma 0..2 step 0.02; Temperature -0.6..0.6 step 0.005; Tint -0.4..0.4 step 0.005; Red/Green/Blue -1..1 step 0.02; Alpha -1..1 step 0.02 (per-image only); Negative checkbox
- [ ] Buttons Reset (Ctrl+Q), Redo (Ctrl+W); changes mark image dirty
- [x] "Viewer Color Correction" window: same sliders without Alpha, Reset; persisted in `viewer_color` `ui.rs:2247-2265`

Resize window `ui.rs:2268-2327` `[EGUI]`
- [ ] Shows current size; Lock aspect ratio; W and H text fields linked by aspect; percent slider 10..200; Ok (Ctrl+R) / Cancel; Lanczos3 `app.rs:1106-1125`, `image_ops.rs:639-641`; errors "Invalid width value" / "Invalid height value" / "Invalid dimensions"

EXIF window `ui.rs:2329-2368` `[EGUI]`
- [x] "View on Google Maps (Shift+I)" (only if GPS), "Copy text" (clipboard `key: value\n`), striped scroll grid of entries

Keymap editor `ui.rs:2370-2488` `[EGUI]`
- [ ] Presets (replace all entries): Disable Space, Exit by Escape (Alt+F4 -> Escape), Simplify Ctrl (20 Ctrl+X -> X pairs)
- [ ] Record Remap (two-step: "Press ORIGINAL key..." then "Press NEW key..."), Delete Selected, Clear All, Save..., Open... (dialogs rooted at `keymaps/`; save/open sets `active_keymap_path`)
- [x] List of `from -> to` rows, selectable

Macro window `ui.rs:2490-2567` `[EGUI]`
- [x] Record Keys / Stop Recording; Add Delay (+ ms DragValue, default 200); Loop Start; Loop End (+ xN DragValue, default 1; 0 = repeat files.len() times); presets "Rotate Right + Save + Next" and "Rotate Left + Save + Next"; Run / Stop Run; Clear; Save... / Open... (rooted at `macro/`); numbered step list

GIF maker window `ui.rs:2569-2601` `[EGUI]`
- [x] Shows loaded count; Frame delay 20..5000 ms (default 200); Max width (1280) / Max height (720); Infinite loop; status line; "Create GIF..." (save dialog `animation.gif`) / Close `app.rs:1925-1952`

Print preview `ui.rs:2603-2709` `[EGUI]`
- [x] Paper A4/Letter, Landscape, Center H, Center V, Rotate (+90 deg cycle), Margin 0..50 mm, Scale 10..200 %; 260 px page canvas; "Print (OS Printer)" (lpr), "Save Print Layout PNG..." (saves full rendered image, not the layout), "Default" `app.rs:36-61`

Rename `ui.rs:2711-2737`, `app.rs:1359-1384`
- [x] F2 text field prefilled with file name; Enter or Ok applies; extension is re-appended if the new name has none; file moved on disk; reloads

Delete prompt `ui.rs:2739-2766`, `app.rs:1314-1357`
- [x] "Are you sure you want to move image to the Trash?" / "...remove image permanently?"; "Never show this question again" checkbox (stored per kind); Yes / No; trash via `trash` crate, permanent via `fs::remove_file`; after delete, selects same index clamped, toast "Moved to Trash" / "Deleted permanently"

Help window `ui.rs:2769-2806`, About window `ui.rs:2808-2828`, Config editor `ui.rs:2830-2866`
- [x] Help text (mouse, background removal, shortcuts) is static strings to be preserved/updated
- [x] About text names v1.21.0 Community Edition and egui/eframe (must be updated) (now Picasa Rebirth 2.0, GPUI 0.3.0)

Theme `ui.rs:296-339` `[EGUI]`
- [ ] Dark/Light visuals; dark window fill #161920, accent #15BCCA; light window fill #F5F6FA, accent #0A84FF; widget radius `max(corner_radius,8)`; button padding (10,4); item spacing (7,5); transparent panel fill when overlay

Window border `ui.rs:184-226` `[EGUI]`
- [ ] Double stroke (colour + 1 px white specular), width: Solid = base+1.5 (2.5..8), Minimal/AutoHide = base; alpha = border alpha * (0.72+0.28*bar_opacity) clamped 120..255; hidden when SystemDefault, fullscreen, or AutoHide while bar hidden

Logo `ui.rs:2958-3013` `[EGUI]`
- [ ] 5-petal aperture in complementary colours (21,188,202), (4,67,250), (203,87,172), (113,219,85), (189,122,11); used in top bar, context menu, welcome card, about window

## 7. Animations and timing constants

- [x] Zoom spring: critically damped in log-scale, `omega` clamp 4..40; default 16.0 for wheel/pinch/keys, 9.5 for Fit<->100% toggle, 10.5 for zoom-box; dt clamped 0.0005..0.05 s; stop when |diff|<2e-4, |vel|<2e-3, pan error<0.2 px; pan interpolated by scale progress `app.rs:679-699`, `app.rs:737-785`, `app.rs:2001-2016` `[AGNOSTIC]` (`step_zoom_spring` is pure)
- [x] Zoom limits: scale 0.01..100; max displayed dimension 15000 px (blocks zoom-in beyond); min 1e-5 `app.rs:719-722`, `app.rs:860-863`
- [x] Wheel factor: `1.15^(d/0.1)` when smooth animations on, else linear `1+d` / `1/(1-d)` `app.rs:850-859`
- [x] Zoom anchored at cursor `app.rs:867-876`
- [x] Fit zoom: `min(vw/iw, vh/ih)` with 4 px padding, min viewport 32; capped at 1.0 unless `stretch` `app.rs:656-668`
- [x] Slide transition: 0.32 s; direction +1/-1; outgoing image moves `dir * slide_dist * ease`, shrinks 4%, fades `1 - smoothstep`; incoming starts offset `slide_dist*(1-ease)` at 96% scale -> 100%, fades `smoothstep`; `slide_dist = clamp(0.18*viewport_w, 80, 260)` `app.rs:589-616`, `ui.rs:632-656`
- [x] Easing: `picasa_ease_exp(t) = (1-e^(-8t))/(1-e^-8)`; `picasa_smoothstep(t) = t^2(3-2t)` `effects.rs:243-260` `[AGNOSTIC]`
- [ ] Filmstrip active scale 0.24 s ease; reveal 0.22 s; animating while within 0.28 s of navigation or 0.26 s of a reveal `ui.rs:1505`, `ui.rs:1565`, `app.rs:803-814`
- [x] Zoom HUD visible 900 ms `app.rs:680`
- [ ] Toast 3 s, repaint every 200 ms `ui.rs:255`, `ui.rs:280`
- [ ] Animated GIF/WebP playback: per-frame delay min 20 ms; repaint 20 ms `ui.rs:399-412`; frame delays from decoder, den==0 -> 100 ms, floor 20 ms `image_ops.rs:287`
- [ ] Slideshow tick uses `slide_time_sec` (floor 0.05 s); stops at end when not looping; repaint 50 ms `ui.rs:414-430`
- [ ] Texture filter flips to NEAREST at zoom >= `scaling_threshold` when spring idle `app.rs:899-901`
- [x] All animations skipped in screenshot mode or when `smooth_animations` off `app.rs:591-594`, `app.rs:681-687`

## 8. Image pipeline, formats, editing (`image_ops.rs`, `effects.rs`, `app.rs`)

Formats
- [x] Readable extensions (`STANDARD_EXTS`): jpg jpeg jpe jif jfif jfi png bmp gif tif tiff ico webp pnm tga dds hdr qoi `image_ops.rs:13-16` `[AGNOSTIC]`
- [ ] NOT implemented despite MECHANICS.md / README claims: heic heif avif wmp and RAW (3fr arw kdc dng erf fff mrw nef orf pef raf raw rw2 srw cr2 cr3 nrw) - gap to decide on `MECHANICS.md:114-116`
- [x] Animated GIF and animated WebP decode to frames; others single frame `image_ops.rs:271-345`
- [x] Save formats via dialog filters: PNG, JPEG (quality), BMP, TIFF, GIF; JPEG converts to RGB `image_ops.rs:347-365`, `app.rs:1172-1177`
- [x] Natural sort (`natural_cmp`, Explorer-like, case-insensitive, leading-zero aware) and plain sort `image_ops.rs:29-96` `[AGNOSTIC]`
- [ ] Folder scan, optional recursion `image_ops.rs:83-112`
- [x] `RingIndex`: current/step/peek, infinite loop, random shuffled order with current first `image_ops.rs:114-244` `[AGNOSTIC]`
- [ ] Open path: folder -> list, index 0; file -> siblings in parent folder (non-recursive), selects file (inserts if unsupported) `app.rs:411-433`
- [x] Open multiple files (filter supported, natural sort) `app.rs:435-447`
- [ ] Open dialog multi-select, starts at `last_directory` `app.rs:1132-1145`

Loading and caches
- [ ] Preload worker: prefetches deltas [+1,-1,+2,+3,-2], keeps 4, drops others; disabled with <=1 file or screenshot `app.rs:464-489`, `app.rs:258-267`
- [ ] Thumbnail worker pool: `clamp(cores/4, 2, 4)` threads sharing a channel; max 4 uploads per frame `app.rs:269-296`, `app.rs:501-519`
- [x] Metadata read on every load, resize fields and caption reset `app.rs:559-565`
- [ ] Load failure -> toast with error `app.rs:573-575`

Edits (all operate on `base_rgba`, mark `dirty`)
- [x] Rotate 90 CW/CCW; mirror H/V `image_ops.rs:643-657`
- [ ] Free rotate: rotates from a stored base by accumulated angle, zoomed to hide corners, bilinear `image_ops.rs:663-716`, `app.rs:1002-1017`
- [x] Crop to selection (pixel rect floor/ceil, clamped) `app.rs:1019-1068`, `image_ops.rs:630-637`
- [x] Select all: visible intersection of image and viewport, else full image `app.rs:1040-1056`
- [ ] Delete selection: fill with `background.to_rgba()`; if alpha<255 forces PNG save `app.rs:1070-1084`, `image_ops.rs:526-535`
- [x] Insert (inpaint): ring of border pixels, circular box filter width 21, inverse-distance blend; needs >=3x3 `image_ops.rs:540-628`
- [x] Noise removal: 3x3 edge-preserving blend, step=round(1.2); `xx = clamp(0.01*(1/diff - 1),0,1)`; multithreaded rows if >=32768 px `effects.rs:149-241`
- [x] Colour pipeline (shader1): negative -> gamma LUT -> hue (Rodrigues) -> brightness -> temp/tint/RGB with luma factor `1-4(0.5-lum)^2` -> saturation -> contrast -> opacity; multithreaded if >=65536 px; identity short-circuit `effects.rs:6-127`, `effects.rs:130-145` `[AGNOSTIC]`
- [x] Eraser brush: paints rect of `eraser_size` centred at cursor with background fill `image_ops.rs:376-395`
- [x] Colour-key remover: collects distinct colours in `remover_size` box, replaces all matching pixels image-wide `image_ops.rs:400-436`
- [ ] Auto-remove background: flood fill from border pixels within `bg_tolerance` (default 18, per-channel) of any corner colour; sets background Transparent; forces PNG; toast variants `image_ops.rs:445-523`, `app.rs:1489-1505`
- [ ] Sample pixel as background -> `Custom` `app.rs:1507-1515`
- [x] Transparent-aware: `image_has_transparency` `image_ops.rs:439-441`
- [x] Resize (Lanczos3) `image_ops.rs:639-641`
- [ ] Reset all / reset colour with redo slot `app.rs:949-971`
- [x] Save: renders colour pipeline into output; Save As reopens target; forces PNG prompt if transparent and current format has no alpha (png/tif/tiff/gif ok); default name `stem + default_save_format` (or ".png" when transparent); jpg -> png extension swap when transparent; toasts "Saved ..." / "Save failed: ..." `app.rs:1147-1231`
- [x] Save selection: crops rendered image first `app.rs:1151-1160`
- [x] Clipboard copy (selection or whole, rendered, via `arboard` image) / cut / paste: paste into selection resizes+alpha-composites; otherwise becomes a temp "pasted image" `app.rs:1233-1312`
- [x] GIF maker: scale to fit max_w/max_h (aspect kept, based on first frame), Triangle resize to common size, `gif` encoder, speed 10, delay `max(20ms)/10` centiseconds, optional infinite repeat `image_ops.rs:719-766`
- [x] EXIF: `ImageMetadata` (file_name, size, WxH, date_taken `YYYY-MM-DD`, time_taken, GPS decimal, entries list: Filename, Path, Pixel dimensions, File size, GPS Coordinates, then every EXIF field) `metadata.rs:30-87` `[AGNOSTIC]`
- [x] `format_file_size` B / KB (1 dp) / MB (2 dp) / GB (2 dp) `metadata.rs:18-28` `[AGNOSTIC]`
- [x] GPS DMS -> decimal with S/W sign `metadata.rs:89-122`
- [x] Google Maps URL `https://www.google.com/maps/search/?api=1&query={lat},{lon}` `app.rs:1802-1804`

## 9. Key remapping and macros (logic) `[AGNOSTIC]` except `KeyCombo::from_egui`

- [x] `KeyCombo {ctrl, alt, shift, key:String}`, display "Ctrl + Alt + Shift + Key", key "None" -> "None" `keymap.rs:7-42`
- [x] `KeyRemap::remap`: pressed matches a `to` -> returns its `from`; else matches a `from` -> suppressed (`None`); else unchanged; indexed by display string `keymap.rs:112-129`, `keymap.rs:82-91`
- [x] Persist as JSON array of `KeyMapEntry {from,to,tag}` `keymap.rs:93-110`
- [x] Presets `keymap.rs:131-208`
- [x] `MacroStep` {Key, DelayMs, LoopStart, LoopEnd(n)}; JSON persistence; runner with `pc`, `loop_stack`, `wait_until` `macro_script.rs:1-60`; runner executes one step per frame, honouring delay, `LoopEnd(0)` = repeat file-count times `app.rs:1954-1996`
- [x] Presets: "Rotate Right + Save + Next" (loop: Ctrl+Right, Ctrl+S, Right, 100 ms, LoopEnd 1) and Left variant (note: still steps Right) `macro_script.rs:62-112`

## 10. Window / overlay / ghost / click-through / always-on-top behaviour

- [ ] Always on top: `set_always_on_top` sets egui window level, re-promotes 4 frames, saves config; if currently native fullscreen, converts to borderless overlay fullscreen `app.rs:1551-1569`
- [ ] Periodic topmost re-assertion every 650 ms when on top and not native fullscreen; also on focus loss and for `topmost_promote_frames` `ui.rs:87-115`
- [x] Ghost overlay: `overlay_opacity < 0.95` toggles back to 1.0, else 0.58 + always on top; Alt+Up/Down +-0.05 (clamped 0.10..1.0); opacity < 0.99 forces background Transparent `app.rs:1412-1442`
- [x] Transparent overlay predicate: background Transparent or opacity < 0.99 `app.rs:1386-1388`
- [x] Image drawn with alpha `overlay_opacity` (macOS uses window alpha instead, image alpha 1.0) `ui.rs:627-631`
- [ ] Transparent background hint toast when image has no alpha `app.rs:1403-1408`
- [x] Click-through (hand-over): window ignores mouse, forces always-on-top, `\` returns control (global hotkey on macOS, key-state poll on Windows); closes context menu; toasts; repaint every 120 ms while active `app.rs:1444-1464`, `ui.rs:67-78`
- [x] Overlay fullscreen: borderless window sized to monitor instead of native fullscreen (keeps transparency); saved normal rect restored on exit `app.rs:1589-1642`, `ui.rs:79-86`
- [x] Fullscreen toggle uses overlay path when transparent overlay or always-on-top, else native `app.rs:1594-1613`
- [ ] Decorations toggled with border style (only SystemDefault shows OS chrome) `app.rs:1571-1587`, `app.rs:1644-1651`
- [ ] Persist size/position while not fullscreen `ui.rs:135-144`
- [x] Clear colour of window = transparent for overlays, else black/white/custom `ui.rs:40-55`
- [ ] Modal-safe elevation: `ModalElevationGuard` drops macOS level while native dialogs are open `platform.rs:614-641`, used in `app.rs:1133`, `app.rs:1171`, `app.rs:1930`, `ui.rs:2421`, `ui.rs:2434`, `ui.rs:2540`, `ui.rs:2550`, `ui.rs:2680`

## 11. Theme / chrome modes
- [ ] Theme modes Dark / Light / Mixed with associated border colours `config.rs:362-388`
- [x] Background modes and Ctrl+F6/F7 combined theme+background changes `app.rs:1877-1886`
- [x] Border styles with per-style top bar and border draw rules `ui.rs:438-464`, `ui.rs:184-226`

## 12. Platform behaviour (`platform.rs`) - per function per OS

| Function (`platform.rs`) | Windows | macOS | Linux |
|---|---|---|---|
| `show_in_folder` `:4-20` | `explorer /select,<path>` | `open -R <path>` | `xdg-open <parent dir>` |
| `open_with_system` `:22-37` | `rundll32 shell32.dll,OpenAs_RunDLL <path>` (Open-with dialog) | `open <path>` | `xdg-open <path>` |
| `open_url` `:39-52` | `cmd /C start <url>` | `open <url>` | `xdg-open <url>` |
| `set_desktop_wallpaper` `:54-97` | Err("Wallpaper setting not supported on this OS") | `osascript -e 'tell application "System Events" to tell every desktop to set picture to "<abs>"'` | `gsettings set org.gnome.desktop.background picture-uri file://<abs>` plus `picture-uri-dark`; GNOME only |
| `print_image_file` `:99-117` | Err("only available on macOS and Linux") | `lpr <path>` | `lpr <path>` |
| `ModalElevationGuard::pause`/`Drop` `:614-641` | no-op | ref-counted; drops NSWindow level to 0, restores 2000 + orderFront | no-op |
| `clear_macos_topmost_window` `:643-653` | no-op | clears statics, unregisters hotkeys | no-op |
| `set_click_through_passthrough` `:657-753` | `GetWindowLongPtrW/SetWindowLongPtrW(GWL_EXSTYLE)` toggling `WS_EX_LAYERED|WS_EX_TRANSPARENT`, `SetWindowPos(HWND_TOPMOST, NOMOVE|NOSIZE|NOACTIVATE|NOZORDER...)` flags 0x1\|0x2\|0x10\|0x20; arm-delay 180 ms | caches NSWindow from `RawWindowHandle::AppKit`, starts watchdog, `setIgnoresMouseEvents:`, arms Carbon hotkey after 180 ms | no-op (only egui `MousePassthrough` viewport command) |
| `poll_passthrough_return` `:756-781` | `GetAsyncKeyState(VK_OEM_5 = 0xDC)` edge-detect on key-down | consumes `PASSTHROUGH_RETURN_REQ` set by Carbon hotkey handler | always false |
| `apply_always_on_top_over_fullscreen` `:787-923` | `SetWindowPos(HWND_TOPMOST/HWND_NOTOPMOST, flags 0x1\|0x2\|0x10\|0x40)`; skipped when `!reorder && always_on_top` | full NSWindow state machine (below) | `wmctrl -i -r 0x<id> -b add,above,stays_on_top` only when on top, not native fullscreen, `reorder`; Xlib/Xcb handles only (no Wayland) |
| `apply_overlay_fullscreen_bounds` `:927-1012` | no-op | aarch64 only: saves `NSWindow.frame`, sets frame to `screen.frame` via `setFrame:display:`, restores on disable | no-op |

macOS always-on-top details (`macos_topmost`, `platform.rs:119-612`) - all via raw `objc_msgSend` (AppKit/CoreFoundation/Carbon/objc link):
- [ ] `NSApplication.setActivationPolicy:` Accessory (1) while elevated, Regular (0) otherwise `:350-371`
- [ ] Window `setCollectionBehavior:` = CanJoinAllSpaces(1<<0) | IgnoresCycle(1<<6) | FullScreenAuxiliary(1<<8) | CanJoinAllApplications(1<<18); original behaviour saved and restored `:373-397`, `:440-471`
- [ ] `setLevel:` 2000 when elevated, 3 for plain topmost when native fullscreen/paused logic allows, else 0 `:442-470`
- [ ] `setHidesOnDeactivate:NO`, `setCanHide:NO`, `isOnActiveSpace` check with `orderOut:`+`orderFrontRegardless` re-home `:452-461`
- [ ] Transparency: `setAlphaValue:` clamp 0.10..1, `setOpaque:NO`, clear `backgroundColor`, no shadow, CALayer/contentView layer non-opaque, `invalidateShadow` `:399-438`
- [ ] 0.15 s CFRunLoop timer watchdog re-applies level/behaviour/orderFront and click-through state `:474-592`
- [ ] Carbon global hotkeys: kVK_ANSI_Backslash (0x2A) plain and Option+Backslash (modifier 0x0800); `InstallEventHandler`, `RegisterEventHotKey`; handler disables click-through and flags return request `:205-312`

## 13. Other behaviours worth keeping
- [ ] Toasts for every failure/success path (e.g. "Clipboard unavailable", "No image in clipboard", "Config updated", "JSON error: ...")
- [ ] Dirty indicator `*` before filename in title `app.rs:1527`
- [ ] Multi-frame images: PageUp/PageDown steps frames; Shift+G toggles playback `app.rs:1721-1798`
- [ ] Texture upload: colour pipeline applied lazily when `texture_dirty`; zero-clone path when identity `app.rs:898-931`
- [x] Rendering of saved/copied image applies per-image colour only (not viewer colour) `app.rs:1127-1130`
- [ ] Config autosave on almost every toggle (`config.save()` inline)

## 14. OS APIs summary
- Windows: `user32` `GetWindowLongPtrW`, `SetWindowLongPtrW`, `SetWindowPos`, `GetAsyncKeyState`; shell `explorer`, `rundll32 shell32.dll,OpenAs_RunDLL`, `cmd /C start`; `rfd` dialogs; `trash` crate; `arboard`.
- macOS: Objective-C runtime (`objc_getClass`, `sel_registerName`, `objc_msgSend`), AppKit (NSApplication, NSWindow, NSColor), CoreFoundation (CFRunLoopTimer), Carbon (hotkeys); `open`, `osascript`, `lpr`.
- Linux: `xdg-open`, `gsettings`, `lpr`, `wmctrl`; GTK file dialogs via `rfd`.

---

## 15. Reusable as-is / needs adapting / UI-only

### config.rs
- Reusable as-is: `BackgroundMode` (+`to_rgba`, `is_transparent`), `BorderStyle` (+`next`, `label`), `ThemeMode`, `ColorAdjustments` (+`is_identity`), `ToolbarConfig`, `AppConfig` struct/defaults, `config_dir`, `legacy_config_path`, `config_path`, `keymap_dir`, `macro_dir`, `load`, `save`, `theme_mode`, `apply_theme_mode`.
- Needs adapting: remove dead fields (`fit_window_at_resize`, `save_dialog_disable`, `refresh_image_if_edited`, `is_transparent`), rework `BorderStyle`/`border_color`/`corner_radius`/`dark_mode`/`dark_menu`/`bar_opacity` for the new macOS-native chrome (likely collapse to light/dark/system), replace ad-hoc toolbar booleans with the edit-panel model; keep serde `#[serde(default)]` for migration.
- UI-only: none.

### keymap.rs
- Reusable as-is: `KeyCombo` (`display`), `KeyMapEntry`, `KeyRemap` (`rebuild_index`, `load_file`, `save_file`, `remap`, three presets).
- Needs adapting: `KeyCombo::from_egui` -> `from_gpui` (GPUI `Keystroke`); `key_to_name` -> map GPUI key strings to the same names (Left/Right/Up/Down/Enter/Escape/Space/Delete/Insert/PageUp/PageDown/OemPlus/OemMinus/Num0../F1../Backslash) so existing keymap/macro JSON stays valid. Consider replacing string-key display with a typed key.
- UI-only: none.

### macro_script.rs
- Reusable as-is: `MacroStep` (+`display`), `MacroRunnerState` (`load_file`, `save_file`, `start_run`, `stop`, both presets).
- Needs adapting: `wait_until: Instant` timing driven by the new frame loop; runner stepping lives in `app.rs`.
- UI-only: none.

### metadata.rs
- Reusable as-is: all (`ImageMetadata`, `format_file_size`, `read_metadata`, `extract_gps`, `dms_to_deg`).
- Needs adapting: none (consider lazy loading for library grid).
- UI-only: none.

### effects.rs
- Reusable as-is: `apply_color_shader1`, `combine_adjustments`, `apply_noise_removal_shader2`, `picasa_smoothstep`, `picasa_ease_exp`, unit tests.
- Needs adapting: consider moving colour pipeline to a GPU shader for live slider preview in the edit panel; keep CPU path for export.
- UI-only: none.

### image_ops.rs
- Reusable as-is: `STANDARD_EXTS`, `is_supported_image`, `natural_cmp`, `collect_images_in_folder`, `RingIndex`, `FrameData`, `LoadedImageData`, `load_image_from_path`, `save_image_to_path`, `PixelRect`, `paint_transparent`, `make_transparent_key`, `image_has_transparency`, `remove_background_from_edges`, `delete_selection`, `insert_selection_inpaint`, `crop_image`, `resize_image`, `rotate_90_cw/ccw`, `mirror_horizontal/vertical`, `rotate_and_crop_same_size`, `make_gif_from_files`, tests.
- Needs adapting: `collect_images_in_folder` -> library scanner returning folders grouped by year with counts and mtime/EXIF dates; add missing formats (HEIC/AVIF/RAW) or drop them from docs; `SAVE_EXTS` unused (delete); `active_image_mut` and `RingIndex::count` are `allow(dead_code)`; GIF encoder should accept per-frame palette quality and stream frames instead of reloading each file.
- UI-only: none.

### platform.rs
- Reusable as-is: `show_in_folder`, `open_with_system`, `open_url`, `set_desktop_wallpaper`, `print_image_file`, the whole `macos_topmost` module internals (raw ObjC/Carbon), `ModalElevationGuard`, `clear_macos_topmost_window`.
- Needs adapting: `set_click_through_passthrough`, `apply_always_on_top_over_fullscreen`, `apply_overlay_fullscreen_bounds`, `poll_passthrough_return` all take `&eframe::Frame` and derive handles via `raw_window_handle`; re-point to the GPUI window's `raw_window_handle` (GPUI exposes it) and drop the `eframe` import. Windows print and wallpaper are unimplemented (add `SystemParametersInfoW(SPI_SETDESKWALLPAPER)` and ShellExecute `print` verb); Linux wallpaper is GNOME-only; Linux click-through not implemented (X11 shape input / Wayland layer-shell).
- UI-only: none.

### app.rs
- Reusable as-is (after removing egui imports): `BrushMode`, `DeletePrompt`, `PrintPreviewState`, `GifMakerState`, `step_zoom_spring`, `can_step_now`, `adjacent_preload_paths`, `current_file`, `open_path`, `open_multiple`, `load_file_list`, `compute_fit_zoom` (uses `last_viewport_size: Vec2`), `commit_image`, `reset_*`, `redo_image_effects`, `apply_rotate/mirror/free_rotate_*`, `active_pixel_rect`, `apply_crop/delete_selection/insert_selection/noise_removal/resize`, `rendered_output_image`, `save_current` (dialog via `rfd`), `copy/paste_from_clipboard`, `request_delete`/`execute_delete`/`apply_rename`, `auto_remove_background`, `sample_pixel_as_background`, `title_summary`, `make_gif_now`, macro stepping logic, `set_theme_mode`.
- Needs adapting: `ZoomAnimationState` and `SlideTransitionState` (use `egui::Vec2` and `TextureHandle`); `OnePhotoViewerApp` state struct (split into model vs view state; drop `thumb_*` `ColorImage` plumbing and replace with GPUI image assets); `poll_async_workers`, `request_thumbnail_async`, `ensure_texture` (texture upload); `zoom_by`, `zoom_pinch`, `tick_animations`, `image_screen_rect`, `screen_to_image_px`, `select_all` (use `Rect`/`Pos2`); `begin_slide_transition`, `start_zoom_anim`; window-level setters `set_always_on_top`, `sync_window_flags`, `toggle_fullscreen`, `cycle_border_style`, `set_overlay_opacity`, `toggle_ghost_compare`, `set_click_through`, `set_background_mode` (call `ctx.send_viewport_cmd`); `execute_key_combo` (dispatch table is portable; viewport commands and `Rect` args are not) - convert to an `Action` enum so GPUI `actions!`/keybindings and the macro runner share it.
- UI-only: none (all of app.rs is state/logic), but the god-struct should be split.

### ui.rs
- Reusable as-is: `CROP_PRESETS` table, help/about strings, `draw_color_sliders` slider ranges/steps (as data), logo petal colours, toolbar/menu item inventories (as data), timing constants.
- Needs adapting: `handle_keyboard` (key collection, brush-mode detection, WASD/arrow hold) and `handle_viewport_pointer` (wheel/pinch/drag/crop/zoom-box gestures) - gesture maths is portable, event sources are not; `handle_timers` (animated frame advance, slideshow, cursor hide); `handle_dropped_files`; `handle_screenshot_lifecycle`; `show_top_bar_always`/`should_show_top_bar`/`should_show_thumbnails` visibility rules; `title_summary` consumers.
- UI-only (rewrite in GPUI): `impl eframe::App` (`clear_color`, `update`, `on_exit`), `apply_egui_theme`, `canvas_fill_color`, `bar_bg_color`, `fg_color`, `draw_main_viewport`, `draw_no_image_placeholder`, `draw_selection_overlays`, `draw_nav_arrows`, `draw_top_bar`, `draw_toolbar`, `get_or_load_thumb`, `draw_thumbnails_strip`, `draw_info_overlay`, `draw_context_menu`, `draw_modals`, `draw_color_windows`, `draw_resize_modal`, `draw_metadata_modal`, `draw_keymap_modal`, `draw_macro_modal`, `draw_gif_modal`, `draw_print_modal`, `draw_rename_and_delete_modals`, `draw_help_and_config_modals`, `menu_row`, `draw_picasa_rebirth_logo`.

### main.rs
- Reusable as-is: CLI parsing semantics (`--screenshot`, `--reset-config`, positional path), startup-fullscreen predicate, font candidate path lists.
- Needs adapting: `egui::ViewportBuilder`/`eframe::NativeOptions` -> GPUI `WindowOptions` (titlebar transparent, window background blur/transparent, min size, always-on-top level); macOS `ActivationPolicy::Accessory` and `with_activate_ignoring_other_apps` have no GPUI equivalent and need the raw ObjC path already in `platform.rs`.
- UI-only: `install_system_ui_fonts` (egui font definitions; GPUI uses the system font stack/`font_family`).

---

## 16. Known quirks and dead code to resolve during the rewrite
- Shift+Left and Shift+Right both mirror horizontally (`app.rs:1670`, `app.rs:1681`); help text suggests Shift+Left/Up pairing; MECHANICS lists Shift+Left/Right as mirror horizontal.
- Rotate Left macro preset steps `Right`, not `Left` after saving (`macro_script.rs:105-108`).
- Context-menu "Ghost video compare (45% + On Top)" but code uses 58% (`ui.rs:1860`, `app.rs:1436`).
- Context menu "Use as wallpaper" swallows errors (`ui.rs:1753`); keyboard path toasts them (`app.rs:1763-1766`).
- Context menu Delete never opens the permanent path (Shift+Del only).
- Unused config: `fit_window_at_resize`, `save_dialog_disable`, `refresh_image_if_edited`; unused `SAVE_EXTS`, `ColorAdjustments`'s `BackgroundMode::is_transparent`.
- "Save Print Layout PNG" saves the plain rendered image, not the layout; print preview paper/margin/scale/rotation never affect the real `lpr` print.
- `info_edit_text` caption is never persisted.
- Format list in README/MECHANICS (HEIC, AVIF, RAW, WMP) is not implemented in `STANDARD_EXTS`.
- Windows has no wallpaper or print support; Linux has no click-through, no Wayland always-on-top.
- `chrono` is listed by BRIEF as unused (not referenced in the files read).
