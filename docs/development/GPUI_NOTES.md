# GPUI 0.3.0 Windows spike

The runnable spike source was a separate scratch project and is not part of this repository.
Paths below refer to that checkout unless a crate version is given. The examples
exercise APIs separately. They use generated JPEGs and prototype dimensions.
Use DESIGN.md for the shipping components.

## Reproduce

The spike uses the following Cargo settings. Keep the app's broader codec support
and measure its release profile separately.

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = { version = "=0.3.0", features = ["font-kit", "wayland", "x11"] }
anyhow = "1"
image = { version = "0.25", default-features = false, features = ["jpeg", "png"] }
raw-window-handle = "0.6"
smol = "2"
rfd = "0.18"

[target.'cfg(windows)'.dependencies]
windows = { version = "0.62", features = ["Win32_Foundation", "Win32_UI_WindowsAndMessaging", "Win32_Graphics_Dwm"] }

[profile.release]
opt-level = 3
lto = false
codegen-units = 16
```

Run this in a background PowerShell session on the portable MSVC machine.

```powershell
. "$HOME\msvc\setup_x64.ps1"
$env:GPUI_FXC_PATH = "$HOME\msvc\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe"
Set-Location "$HOME\picasa-gpui-spike"
cargo build --release --locked --examples
if ($LASTEXITCODE) { throw "Spike build failed" }
$bin = ".\target\release\examples"
if (!(Test-Path .\samples\big_6000x4000.jpg)) { & "$bin\gen_samples.exe" }
& "$bin\a_titlebar.exe"
```

Loading MSVC alone failed at `gpui_renderer_d3d11-0.3.0/build.rs:151` with
“Failed to find the Windows SDK”. Point GPUI at the SDK's x64 shader compiler as
above. Never use Git Bash to build on this machine.

For CI, `gpui_platform-0.3.0/Cargo.toml` forwards `runtime_shaders` (underscore)
to the Apple backends. Enable it on macOS if the runner lacks the Metal compiler.
The same manifest forwards `wayland` and `x11` to the Linux backend. Retain the
existing GTK, Wayland and XCB headers on Ubuntu and include
`libxkbcommon-x11-dev libfontconfig1-dev libfreetype6-dev libvulkan-dev clang libclang-dev`
in the first CI trial. These are proposed CI inputs pending native builds.

## A. Client decorations

`examples/a_titlebar.rs` opens a window inside `gpui_platform::application().run`.
The root view implements `Render`. Put these fields in `WindowOptions`.

```rust
titlebar: Some(TitlebarOptions {
    title: Some("Picasa Rebirth".into()),
    appears_transparent: true,
    traffic_light_position: Some(point(px(14.), px(12.))),
}),
window_decorations: Some(WindowDecorations::Client),
```

In `src/lib.rs::title_bar`, label the empty stretch of the row with
`.window_control_area(WindowControlArea::Drag)`. Keep interactive controls outside
that stretch. Give the three Windows buttons `Min`, `Max` and `Close` areas so
native hit testing owns them. Avoid dispatching a second click action on Windows.
Linux uses `minimize_window`, `zoom_window` and `remove_window` on click.
On macOS reserve 78 px on the left for native traffic lights and omit custom
buttons. On both non-Windows paths the spike calls `start_window_move()` on
single mouse down and `titlebar_double_click()` on double click. Check both
paths on their native desktops.

## B. Window material

In `examples/b_blur.rs`, set `WindowOptions.window_background` on open. Keys 1–5
select Opaque, Transparent, Blurred, MicaBackdrop and MicaAltBackdrop. The action
listener updates the view and window together.

```rust
    fn set(&mut self, m: WindowBackgroundAppearance, w: &mut Window, cx: &mut Context<Self>) {
        self.mode = m;
        w.set_background_appearance(m); // switchable at runtime
        cx.notify();
    }
```

Leave the root clear and tint only the sidebar or toolbar with translucent HSLA.
An opaque root covers the backdrop. Set `SPIKE_BACKDROP=1` to place stripes
behind the sample. Compare default blur with `SPIKE_MODE=transparent` to tell
diffusion from simple alpha blending. Use solid theme fills if the OS suppresses
effects. The API is window-wide and does not blur sibling photo content.

## C. Viewer

`examples/c_viewer.rs::load` decodes on the background executor. It caps the
preview at 4096 px on its long edge. Keep full-resolution source data for edits.
The conversion in `src/lib.rs` swaps red and blue for GPUI's BGRA bytes.

```rust
pub fn rgba_to_render_image(mut buf: image::RgbaImage) -> Arc<RenderImage> {
    for pixel in buf.chunks_exact_mut(4) { pixel.swap(0, 2); }
    Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))
}
```

In `Viewer::render`, capture viewport bounds in the canvas prepaint callback.
In paint, use the first rectangle to clip and the second for position and scale
(`gpui-0.3.0/src/window.rs:5917`).

```rust
                let (vw, vh) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let s = (vw / iw).min(vh / ih) * zoom;
                let (dw, dh) = (iw * s, ih * s);
                let c = bounds.center();
                let origin = point(c.x + px(pan.x - dw / 2.0), c.y + px(pan.y - dh / 2.0));
                let image_bounds = Bounds::new(origin, size(px(dw), px(dh)));
                // `bounds` clips (visible = bounds ∩ image_bounds); image_bounds positions/scales.
                let _ = window.paint_image(bounds, image_bounds, Corners::default(), img, 0, false);
```

Dragging adds pointer deltas to pan. GPUI 0.3.0 uses `.on_scroll` with
`&gpui::ScrollEvent`. The initial `.on_scroll_wheel` call compiled with a deprecation warning.
On wheel zoom add
`(pointer - center - pan) * (1 - new_zoom / old_zoom)` to pan on each axis.
This keeps the photo point under the cursor fixed. Interpolate from elapsed time
and call `window.request_animation_frame()` while moving. The spike uses 350 ms
for zoom and 450 ms for a quarter turn.

The public `paint_image` signature has no rotation parameter. The spike rotates
a proxy via `rotate_bilinear` on each frame, computes `imageops::rotate90`
on the background executor and swaps when both the animation and exact
preview are ready. Release replaced atlas entries with `window.drop_image(old)`.
The free function `imageops::thumbnail(..., 640, 640)` can stretch rectangular
photos into squares. Preserve aspect ratio in production and reject stale load
or rotate results after navigation. `SPIKE_DEMO=1` scripts rotation and zoom.

## D. Library grid

`examples/d_grid.rs::render` virtualizes 2,000 logical items over 120 repeated
JPEGs. Compute `cols = ((width / CELL).floor() as usize).max(1)` for 160 px
cells and `rows = COUNT.div_ceil(cols)`. Pass rows to
`uniform_list("grid", rows, cx.processor(...))` and attach
`.track_scroll(&self.scroll)`. For each requested row, generate only valid
indices `row * cols + column`. Use the grid's measured width once a sidebar exists.

`Grid::request` deduplicates cached and in-flight keys. Its worker checks the
visible range before spending time on a 256 px thumbnail.

```rust
            let path = samples_dir().join(format!("sample_{:03}.jpg", ix % 120));
            let res = cx
                .background_executor()
                .spawn(async move {
                    // cancel jobs that scrolled far out of view before they start
                    let (l, h) = (lo.load(Ordering::Relaxed), hi.load(Ordering::Relaxed));
                    if ix + 400 < l || ix > h + 400 {
                        return None;
                    }
                    decode_render_image(&path, 256).ok()
                })
                .await;
```

Back in `this.update`, remove the in-flight key even after failure, insert
successful results, queue evictions, then `cx.notify()`. Drain evictions with
`window.drop_image` on the next render. The 700-entry queue is FIFO in practice
because hits do not refresh recency. Use stable file keys and a byte budget for
the real library. `SPIKE_AUTOSCROLL=1` advances half a row per frame for ten
seconds after warmup. The printed render count does not establish unique file
throughput or prove that scrolling reached the final row.

## E. Controls

In `examples/e_widgets.rs`, register `application().with_assets(Assets)` using
the `AssetSource` implementation in `src/lib.rs`. Replace manifest-relative
disk reads with embedded SVG bytes for packaging.
`svg().path("icons/star.svg").size(px(18.)).text_color(rgb(0x3a3a3c))`
tints a monochrome icon. GPUI defaults to `.SystemUIFont`
(`gpui-0.3.0/src/style.rs:490`). Inherit it or set a platform family at
the root, then override weight via `.font_weight(gpui::FontWeight::SEMIBOLD)`.

The slider stores measured track bounds in a cell. Start the drag on left down,
listen for window-level move and release in the canvas paint callback to track
outside the thumb, and notify on changes. Its normalization is

```rust
    fn set_from_x(&mut self, x: Pixels) {
        let b = self.track.get();
        if b.size.width > px(0.) {
            self.value = f32::from((x - b.origin.x) / b.size.width).clamp(0.0, 1.0);
        }
    }
```

Toggle the popover from the button. For a context menu save the right-down
position, then render `deferred(anchored().position(pos).anchor(Anchor::TopLeft)
.snap_to_window_with_margin(px(8.)).child(menu)).priority(1)`.
Dismiss with `.on_mouse_down_out(...)`. Use `SPIKE_MENU=1` or
`SPIKE_POPOVER=1` separately for capture. Add keyboard navigation and focus
restoration to the shipping controls.

## F. Commands, drop and dialogs

In `examples/f_input.rs`, declare `actions!(app, [OpenFiles, NextPhoto]);`.
The first run panicked at `binding.rs:47` when `KeyBinding::new` parsed
`secondary-o`. Select an explicit platform chord for every such binding.

```rust
let open = if cfg!(target_os = "macos") { "cmd-o" } else { "ctrl-o" };
cx.bind_keys([KeyBinding::new(open, OpenFiles, Some("Photos"))]);
```

Create a focus handle,
call `window.focus(&v.focus_handle(cx), cx)` on open and apply
`.key_context("Photos").track_focus(&self.focus)` to the receiving view.
Connect typed actions with `.on_action(cx.listener(...))`. The sample logs
photo commands without performing destructive operations.

```rust
            .on_drop(cx.listener(|t, paths: &ExternalPaths, _, cx| {
                let v: Vec<PathBuf> = paths.paths().to_vec();
                t.say(format!("DROP {} path(s): {}", v.len(), v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")), cx);
            }))
            .drag_over::<ExternalPaths>(|s, _, _, _| s.bg(rgba(0x0a84ff22)).border_2().border_color(rgb(ACCENT)))
```

For native selection use `cx.prompt_for_paths(PathPromptOptions { files: true,
directories: true, multiple: true, prompt: Some("Open photos".into()) })`.
Await the receiver in a detached `cx.spawn` task and handle
`Ok(Ok(Some(paths)))`, cancellation, dialog errors and channel closure.
`PathPromptOptions` lacks extension filters. Ctrl/Cmd+Shift+O starts
`rfd::AsyncFileDialog::new().add_filter("Images", &["jpg", "png"]).set_parent(window).pick_files()`.
Await that future and route selected paths and dropped paths to the same loader.

## G. Overlay and native window

`examples/g_window.rs` uses the explicit trait method because the inherent
`Window::window_handle()` returns a GPUI handle. Resolve the native handle
on the UI thread while its window lives.

```rust
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(windows)]
fn hwnd_of(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}
```

Keep the following operations in the Windows section of `platform.rs` as in
`g_window.rs::plat`. Preserve all unrelated extended style bits.

| Key | Operation | Verification |
| --- | --- | --- |
| T | `SetWindowPos` with `HWND_TOPMOST` or `HWND_NOTOPMOST` and `SWP_NOMOVE \| SWP_NOSIZE \| SWP_NOACTIVATE` | Inspect `WS_EX_TOPMOST` via `GetWindowLongPtrW`. |
| F / F11 | `window.toggle_fullscreen()` | Read `is_fullscreen()` after the transition. |
| O | Add `WS_EX_LAYERED`, call `SetLayeredWindowAttributes` with `LWA_ALPHA` | Read `GetLayeredWindowAttributes` and check visually over another window. |
| E | Change the root element's `.opacity(...)` | Check content fading separately from native window alpha. |
| X | Set `WS_EX_LAYERED` and `WS_EX_TRANSPARENT`, then clear only `WS_EX_TRANSPARENT` to restore input | Check the style bit, actual clicks underneath and a recovery control outside the click-through region. |
| P | Open a separate `WindowKind::PopUp` pill | Verify activation and stacking per desktop. |
| M / N | `zoom_window()` / `minimize_window()` | Check maximization via `is_maximized()` and restore manually. |

`SPIKE_SELFTEST=1` exercises selected state transitions. Style readback alone
cannot verify compositor output or pointer delivery. The spike's HWND hooks
are Windows-only. macOS and Ubuntu overlay behavior still requires native tests.

## Windows 11 results (2026-12-20)

The locked release build of all examples took 59.39 s with a partially populated target.
After correcting the static chords and deprecated scroll handler it passed in 20.17 s.
The inherited timings both had exit 101, so no clean-build time is claimed.
The hello baseline was 12,731,392 bytes. Only the sibling spike contains the example source edits.

| Example | EXE bytes | Window captures |
|---|---:|---|
| a_titlebar | 12,820,480 | [Caption controls](spike-titlebar.png) |
| b_blur | 12,974,080 | [Blurred](spike-blur.png) · [Transparent](spike-transparent.png) |
| c_viewer | 13,925,376 | [Mid-turn](spike-viewer.png) |
| d_grid | 15,698,944 | [Idle](spike-grid.png) · [Fast scroll](spike-scroll.png) |
| e_widgets | 13,914,112 | [Slider and context menu](spike-widgets.png) |
| f_input | 12,981,248 | [Input after binding fix](spike-input.png) |
| g_window | 12,980,736 | [Window controls](spike-window.png) |

Use visible windows with shot.ps1 and winrect.ps1. Hidden viewer and grid runs returned
zero measured frames. The caption sample reports Server decorations even with Client
requested. Transparent reveals the test stripes. Blurred gives flat grey and a black
caption here, so use an opaque fallback with legible controls. The spike does not
establish native blur quality, actual file drops, picker interaction or macOS traffic lights.

* SPIKE_DEMO=1 recorded 168 frame intervals, median 7.3 ms, p95 16.3 ms,
  max 19.4 ms. CPU rotation alone took 10.7 ms median and 13.8 ms p95.
* SPIKE_AUTOSCROLL=1 recorded 1,225 renders over 10 s, median 7.7 ms,
  p95 14.2 ms, p99 16.5 ms. The 1,415.7 ms maximum includes the initial
  idle interval because last_render survives the warmup reset. The 2,000
  slots reuse 120 source images. There were 1,950 decodes, 1,289 skips
  and 700 cached entries. Fast scrolling exposed empty cells. Render rate
  includes time at the final row. Prioritize the current viewport in production.
  The idle grid requires manual close since it ignores SPIKE_EXIT_AFTER.
* SPIKE_SELFTEST=1 read back topmost true, alpha 220, click-through true,
  fullscreen true then false, and maximized true. Use a separate unmodified
  capture for the controls to avoid exposing unrelated windows underneath.
