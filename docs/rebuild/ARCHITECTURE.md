# Rebuild architecture

Keep the one-photo-viewer binary name and the existing config paths. The reference implementation is
`git show eaf0faf:src/app.rs` and its siblings. [Feature inventory](FEATURES.md) line references
are frozen at that revision. [Control map](PARITY.md) follows checkbox order including both
nested screenshot cases. [Screens](SCREENS.md) defines geometry. [Spike](GPUI_NOTES.md) records
observations and limits. A mapped row is still pending until exercised.

## Ownership and data flow

| Owner | Contract |
| --- | --- |
| main.rs | Parse paths as OS strings. Load or explicitly reset config once. Open a GPUI window on the main thread. Empty launch enters Library, a file selects Viewer and a folder populates Library. Preserve GUI subsystem and remembered window rules. |
| app.rs | Replace the eframe root with a GPUI entity holding config, current route, library selection, viewer and edit state. Replace ui.rs with ui/mod.rs and focused render functions. Keep existing action logic as each feature moves across. |
| ui/theme.rs and ui/controls.rs | Construct light and dark Theme values from DESIGN §2.6. Apply OS material and inactive state separately. Keep viewer chrome dark and honour the user's image background. Use shared button, slider, popup and text entry implementations. |
| library.rs and ui/library.rs | A folder index owns ordered files, year groups and counts. Selection uses full paths and a range anchor. The ordered, deduplicated tray outlives filtering and navigation. Only explicit user paths enter the index. Persist chosen roots and stars beside app preferences. |
| viewer.rs and ui/viewer.rs | Share one current path, sorted neighbour list and thumbnail store with Library. Hold zoom, pan, transition clock, playback and viewport transform here. Invert the same transform for crop, brush and zoom box. Keep pan in logical pixels and crop in oriented image pixels. |
| ui/edit.rs, effects.rs, image_ops.rs | Keep decoding, transforms, background removal and encoding independent of GPUI. Preview a working copy. Apply commits one undo step, Cancel discards preview and Done closes editing. Only a save or export command writes files. |
| ui/settings.rs and config.rs | Use one live config shared by the settings window and main view. Preserve serde defaults, legacy migration, mixed menu/theme values and paths. Fresh installs start light. Distinguish system appearance from mixed. Flush on changes and shutdown. |
| commands.rs, keymap.rs and macro_script.rs | Translate GPUI keystrokes to the existing KeyCombo representation at the edge. Keep serialized mappings and macro grammar. Menus, shortcuts and scripts invoke one dispatcher. Expose the resolved chord in help and tooltips. |
| ui/dialogs.rs, metadata.rs and platform.rs | Preserve EXIF parsing and OS operations. Dialogs own drafts and cancellation. Borrow live native handles only on the UI thread. Restore focus and window level after every modal exit. |

A drop, picker result or startup path enters the same open routine. Validate before replacing
the current selection. Keep the previous image until a replacement decodes. On rename, update the
index, tray, stars and current path together after success. On failed trash or export keep the
source and selection intact. Test writes only against disposable copies.

Focus priority runs from modal to text field to active tool to screen to global commands.
Use explicit Ctrl/Cmd for static bindings and fallible KeyBinding::load for user input.
Keep the legacy Escape chain and remaps. Suspend playback timers during blocking dialogs.
When the user navigates, increment a generation number. Submit decode, metadata, scan, export
and edit work to the background executor with immutable inputs. On completion update a weak
entity only if path, generation and edit revision still match. Bound concurrent decodes,
coalesce preview requests and reserve capacity for the active photo before prefetch.

Virtualize fixed-height grid rows. Compute visible folders with cumulative row counts, paint the
current sticky heading above the list and push it off at the next boundary. Recompute columns
on resize while preserving the first visible path. Cache by path, file revision and size bucket.
Refresh recency on hits. Bound cached pixel bytes, evict old entries via Window::drop_image
and discard obsolete queued jobs. Keep full resolution for sampling, saves and 100% zoom.
Use BGRA only at upload. Interpolate on animation frames and stop requesting frames at rest.
Preserve aspect ratio through the CPU rotation proxy. Use timers for slideshow, GIF and hide delays.

## Platform and packaging

Use the spike pins for gpui and gpui_platform 0.3.0, font-kit, wayland, x11 and raw-window-handle
0.6. Retain existing codecs, clipboard, EXIF, trash and dialogs. Remove direct eframe, egui
and winit. Keep Cargo.lock. For the screenshot CLI use the platform test-support feature for
Window::render_to_image (gpui/src/window.rs, gated). Verify availability per backend. Capture
the rendered scene after the existing warmup without taking focus, reading the desktop or
starting playback. Save a decoded nonblank PNG or exit with a diagnostic. Verify the frame
matches the selected surface. Use a temporary config location for test runs.

Embed the original petal mark and only used Phosphor 2.1.1 SVGs with their MIT licence.
Resolve them through AssetSource. Use system font candidates in DESIGN §4. No downloaded
fonts or runtime asset directory. Run packaging/generate_icons.py from committed masters
and PNGs. Check platform icon sizes after packaging.

| Target | Window hooks | Build and distribution |
| --- | --- | --- |
| Windows | D3D11, native caption hit regions, raw HWND via HasWindowHandle. SetWindowPos and layered styles as in spike G. Save previous flags and restore on exit. Keep an input recovery path independent of the overlay. | PowerShell MSVC and GPUI_FXC_PATH per spike. Verify SDK discovery on hosted runner. Package GUI executable and ICO in the Windows zip on CI. Avoid local install during QA. |
| macOS | Native traffic lights, NSWindow level, accessory activation, Spaces, watchdog and passthrough via existing ObjC hooks. Pause elevation for sheets. | Enable gpui_platform/runtime_shaders for macOS to avoid standalone Metal compiler dependence. Check bundle executable, ICNS and archived app. |
| Ubuntu | Client move/resize, opaque GNOME fallback, optional KDE effects. Preserve X11 hooks and surface unavailable Wayland operations explicitly. | Keep GTK, XCB and Wayland packages, add the list from GPUI_NOTES and verify runtime linkage with ldd. Inspect tar and deb hicolor trees and desktop entry. |

## Dropped (ponytail)

None planned. Preserve quirks and distinguish existing platform limitations in FEATURES §16
from regressions. Remove dead implementation only after checking serialization and call sites.

## Implementation stages

Each stage must pass a Windows PowerShell release build with the environment in GPUI_NOTES,
launch, produce and visually verify a fresh --screenshot PNG under checks/stage-N/, run relevant
tests, tick only exercised requirements, and commit on gpui-rebuild. Keep each stage runnable.
Use one worker per stage and review its diff and evidence before proceeding.

| Stage | Files | Additional acceptance |
| --- | --- | --- |
| 1. GPUI shell | Cargo.toml, Cargo.lock, main.rs, app.rs, config.rs, ui/mod.rs, ui/theme.rs, ui/library.rs, assets | Retire the eframe entry and UI. Show light Library skeleton, real title controls and original mark. Verify dark override, nonblank inactive capture, isolated reset and clean exit. |
| 2. Library | library.rs, ui/library.rs, ui/controls.rs, image_ops.rs, config.rs | Open folder, drop and search. Test mixed years, empty/error state, 2,000 entries, sticky headings, resize, range select, star and persistent tray across folders. |
| 3. Viewer | viewer.rs, ui/viewer.rs, commands.rs, keymap.rs, app.rs | Double-click and CLI image load, navigate, fit and 1:1, anchored wheel and pinch, drag, rotation, slide, zoom, GIF, slideshow, pill and filmstrip. Verify rapid navigation cannot show stale images. |
| 4. Edit | ui/edit.rs, effects.rs, image_ops.rs, viewer.rs | Exercise all three tabs, crop presets and coordinate inversion, colour, resize, alpha, undo and revert. Decode exported fixtures and compare dimensions and pixels. |
| 5. Files and tools | commands.rs, ui/dialogs.rs, metadata.rs, platform.rs, ui/library.rs | Exercise tray and context actions, save/export, clipboard, GIF maker, print preview, metadata, rename, trash, explicit permanent-delete confirmation and cancellation on fixtures. Check failure recovery. |
| 6. Overlay | platform.rs, ui/viewer.rs, app.rs, config.rs | Exercise F4/F11, all chrome and background modes, ghost, opacity, passthrough and recovery over a test window. Verify modal level restoration and remembered bounds. |
| 7. Settings and automation | ui/settings.rs, ui/controls.rs, config.rs, keymap.rs, macro_script.rs, commands.rs | Load old JSON, round-trip settings, change appearance, remap and resolve conflict, replay presets and cancel a macro. Check text input, focus and shortcut precedence. |
| 8. Integration | app.rs, ui/mod.rs, ui/dialogs.rs, commands.rs, tests, FEATURES.md | Connect help, about, error paths and remaining mapped actions. Exercise restart, config migration, empty and corrupt files and cross-screen flows. Run full tests and produce captures for independent parity and design review. |
