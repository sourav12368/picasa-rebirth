# Slim Rules and Dead-Code Audit

Scope: `src/*.rs` and `Cargo.toml` of the current eframe/egui codebase (`one-photo-viewer` 1.21.0).
Method: grep-based reference counting only. Nothing was built. Each finding below was checked with
a repository-wide search, but a `cargo check` plus `cargo +nightly udeps` run should confirm the
dependency and dead-code results before deletion.

---

## (a) Condensed slimming rules (checklist for implementers)

Source: `picasa-refs/ponytail/.agents/rules/ponytail.md` and `skills/ponytail/SKILL.md`, condensed for a
Rust desktop app. Principle: the best code is the code never written.

### Before writing
- [ ] Read the task and the code it touches. List every place the change must reach: callers, tests,
      config, exports, the keymap and macro JSON formats, and the platform modules.
- [ ] Check what the change could break for users: data loss, exposed data, callers that stop working.
      That is scope. Extra features are not.

### Choose the first option that fully works
- [ ] 1. Does it need to exist? Skip features, options and flexibility nobody asked for.
- [ ] 2. Does the codebase already have a helper or pattern for it? Use it the way surrounding code does.
- [ ] 3. Is it std or an existing platform/egui feature? Use it.
- [ ] 4. Is the crate already in `Cargo.toml`? Use it. Never add a dependency for a few lines.
- [ ] 5. Can it be one readable line? Write one line.
- [ ] 6. Otherwise, write the minimum code that works.

### While writing
- [ ] Be lazy about the solution, never about the change. Finish every part the task needs.
- [ ] No abstraction, wrapper, option, config flag or "for later" code nobody asked for.
- [ ] Deletion beats addition. Keep the existing module layout and conventions.
- [ ] Use the shortest working diff, but a one-liner that needs decoding is not short.
- [ ] Comments only for the why that code cannot show, one line.
- [ ] Bug fix: grep every caller of the touched function first, then fix the root cause once.
- [ ] Code that is moved or merged keeps its error handling and input validation.
- [ ] On equal size, pick the option that is correct on edge cases.
- [ ] Non-trivial new logic (a branch loop, a parser, file or pixel handling, a security or money path,
      a whole new module) gets one small test or an `assert`-based self-check. Trivial changes do not.
- [ ] A known shortcut gets a comment: `shortcut: <the limit>, <when to upgrade>`.

### Never cut
- [ ] Validation at trust boundaries (file paths, JSON config and keymap/macro import, clipboard input).
- [ ] Error handling that prevents data loss (save, delete, trash, overwrite confirmations).
- [ ] Security and platform safety (FFI, unsafe blocks, OS permission checks).
- [ ] Accessibility (focus, keyboard reach, contrast, hit size of controls).
- [ ] Hardware calibration the platform needs (HiDPI scale, Retina, Windows DPI).
- [ ] Anything the user asked for. The brief requires overlay, ghost, click-through, always-on-top,
      shortcuts, keymap editor, macros, GIF maker, print, EXIF, rename/delete/trash, clipboard.

### Rust-desktop specific rules for the GPUI rebuild
- [ ] One place per concern: image ops, EXIF, keymap, macros, config stay UI-agnostic and are adapted, not rewritten.
- [ ] Do not keep `#[allow(dead_code)]`. Delete the item, or use it. A stale allow hides dead code.
- [ ] Do not copy a UI block more than twice. Extract a function with a parameter for what differs
      (for example the two nav arrows, or the four always-on-top toggles).
- [ ] Platform FFI declarations appear once per module. Shared window-handle lookup is one helper per OS.
- [ ] Config is serialized in one function (`AppConfig::to_editor_text`), not inline at each call site.
- [ ] File dialogs go through one helper that applies `last_directory`.
- [ ] No config field without a UI path or a documented reason. Speculative flags are removed, not hidden.
- [ ] Functions over about 120 lines are split by panel or by action group before they are ported.
- [ ] Unused parameters are removed, not prefixed with `_`.
- [ ] Before adding any crate, check whether `std`, `image`, `egui`/`gpui`, or an existing dep covers it.

---

## (b) Audit findings

Columns: file:line, finding, recommended action. Action values: delete, merge, keep-because.

### B1. Unused and dead code

| file:line | Finding | Action |
|---|---|---|
| `Cargo.toml:24` | `chrono = "0.4"` has no use in `src/`. The only `DateTime`-style match is an EXIF tag at `metadata.rs:61`, which is from `exif`, not chrono. | delete the dependency |
| `src/image_ops.rs:18-19` | `SAVE_EXTS` is never referenced. It carries `#[allow(dead_code)]`. | delete |
| `src/image_ops.rs:164-167` | `RingIndex::count()` has no callers. It carries `#[allow(dead_code)]`. | delete |
| `src/image_ops.rs:229` | `RingIndex::peek` is used at `app.rs:467`. The `#[allow(dead_code)]` on line 229 is stale. | keep-because (used). Remove the allow. |
| `src/image_ops.rs:264-268` | `LoadedImageData::active_image_mut` has no callers. It carries `#[allow(dead_code)]`. | delete |
| `src/config.rs:24-28` | `BackgroundMode::is_transparent` has no callers. It carries `#[allow(dead_code)]`. | delete |
| `src/config.rs:170` | `block_config_save` is read at `config.rs:350`. No UI path sets it, so it only changes when the user hand-edits the JSON. | delete (or document as an advanced JSON-only switch) |
| `src/config.rs:188`, `config.rs:252` | `fit_window_at_resize` is declared and defaulted, and never read anywhere else. | delete |
| `src/config.rs:220` | `save_dialog_disable` is declared and defaulted, never read. | delete |
| `src/config.rs:221`, `config.rs:285` | `refresh_image_if_edited` is declared and defaulted, never read. | delete |
| `src/ui.rs:1094` | `draw_nav_arrows(&mut self, _ui: &mut Ui, ...)`: the `_ui` parameter is unused. | delete parameter (and the `_ui` argument at `ui.rs:690`) |
| `src/ui.rs:1486` | `get_or_load_thumb(&mut self, _ctx: ...)`: `_ctx` is unused. | delete parameter |
| `src/ui.rs:801` | `handle_viewport_pointer(&mut self, _ui: ...)`: `_ui` is unused. | delete parameter |

Other `_`-prefixed parameters (`app.rs`, `ui.rs:40` `clear_color(_visuals)`, `ui.rs:290` `on_exit(_gl)`)
are trait-required signatures. Keep them.

### B2. Duplicated code paths

| file:line | Finding | Action |
|---|---|---|
| `src/ui.rs:1094-1152` | `draw_nav_arrows` has two near-identical blocks (left/right). Each repeats the 38 px circle, the `bg`/`rim` hover colours (lines 1110-1119 and 1134-1143), the painter calls and the click. They differ only in x-position, glyph, tooltip and step direction. | merge into one `nav_arrow(ctx, id, pos, glyph, tooltip) -> bool` helper, called twice |
| `src/ui.rs:1341-1342`, `ui.rs:1458-1459`, `ui.rs:2101-2102`, `ui.rs:2141-2142` | The always-on-top toggle `let next = !always_on_top; self.set_always_on_top(ctx, next);` is written four times. | merge into `toggle_always_on_top(ctx)` in `app.rs` |
| `src/app.rs:1831`, `app.rs:1855`, `ui.rs:2081`, `ui.rs:2860` | `serde_json::to_string_pretty(&self.config).unwrap_or_default()` plus the open-config-editor steps are repeated four times. | merge into `AppConfig::to_editor_text()` and `open_config_editor()` |
| `src/app.rs:1134`, `app.rs:1172`, `app.rs:1931`, `ui.rs:2422`, `ui.rs:2435`, `ui.rs:2541`, `ui.rs:2551`, `ui.rs:2683` | `rfd::FileDialog::new()` is built in eight places, with the `last_directory` set_directory logic repeated at `app.rs:1135` and `app.rs:1178`. | merge into `file_dialog(&self) -> rfd::FileDialog` helper |
| `src/platform.rs:163-165`, `platform.rs:667-668`, `platform.rs:804-805`, `platform.rs:958-959` | The macOS `objc_msgSend` and `sel_registerName` extern declarations are repeated in four functions. | merge into one `extern "C"` block at module level |
| `src/platform.rs:660-675`, `platform.rs:797-815`, `platform.rs:930-965` | The `use raw_window_handle::{HasWindowHandle, RawWindowHandle};` and `handle.as_raw()` AppKit lookup are repeated three times for macOS. | merge into `fn appkit_view(frame) -> Option<*mut c_void>` |
| `src/app.rs:1243`, `app.rs:1258`, `ui.rs:2352` | `arboard::Clipboard::new()` plus `set_text` or `set_image` appears three times. | merge into `clipboard_text(s)` / `clipboard_image(img)` helpers in `app.rs` |
| `src/app.rs:1653-1924` vs `src/ui.rs:1674-2203` (context menu) | The same actions (save, crop, rotate, toggle always-on-top, config file) are wired both in `execute_key_combo` and in the context menu. | merge: menu rows call `execute_action(Action)`, and shortcuts map to the same enum |

### B3. Speculative or rarely useful options

| file:line | Finding | Action |
|---|---|---|
| `src/config.rs:170-220` (about 50 bools) | Many toggles exist only to be set in the Config window and have no other consumer. Candidates with no or one reader: `fit_window_at_resize`, `save_dialog_disable`, `refresh_image_if_edited`, `block_config_save`. | delete the four above. Review the rest with the owner. |
| `src/config.rs:299-307` | Two `ProjectDirs` lookups (`PicasaRebirth` and the legacy `OnePhotoViewer`) for config migration. | keep-because (existing users' settings). Remove after one release. |
| `Cargo.toml:28-29` `[profile.dev.package."*"] opt-level = 3` | Forces optimized dependencies in debug builds. | keep-because (image decoding is slow in debug). Note for CI time. |
| `src/platform.rs:119-612` | Full Carbon-hotkey and macOS topmost-timer code for passthrough. | keep-because (overlay, ghost and click-through are required by the brief). Move behind one module boundary. |

### B4. Oversized functions (split before porting to GPUI)

| file:line | Lines | Action |
|---|---|---|
| `src/ui.rs:1674-2203` `draw_context_menu` | about 530 | split by menu group (file, edit, view, tools). Use the action enum from B2. |
| `src/app.rs:1653-1924` `execute_key_combo` | about 272 | merge with the menu actions (see B2). |
| `src/ui.rs:57-289` `update` | about 233 | split into the handlers already present (screenshot, dropped files, timers, keyboard, draw). |
| `src/ui.rs:1154-1380` `draw_top_bar` | about 227 | split into left, centre and right groups. Keep the three width tiers. |
| `src/app.rs:233-402` `new` | about 170 | keep-because (constructor), but move the default-state construction into one `Default` impl. |
| `src/ui.rs:2769-2902` `draw_help_and_config_modals` | about 134 | split into `draw_help_modal` and `draw_config_modal`. |
| `src/ui.rs:1494-1626` `draw_thumbnails_strip` | about 133 | keep-because (single layout pass) after moving the thumbnail cache into its own struct. |

### B5. Dependencies (`Cargo.toml`)

| Crate | Usage (src) | Action |
|---|---|---|
| `chrono` | none | delete |
| `rand` | `image_ops.rs:6`, `image_ops.rs:155` (one shuffle) | keep-because. Replacing it with a hand-written shuffle is not worth it. |
| `winit` | `main.rs:97` only (macOS activation policy) | keep-because for now. Check whether `eframe` re-exports the needed type, then remove it. |
| `raw-window-handle` | `platform.rs:660-965` | keep-because (window handles for the platform code). |
| `serde`, `serde_json` | `config.rs`, `keymap.rs`, `macro_script.rs`, `app.rs`, `ui.rs` | keep-because |
| `directories` | `config.rs:1`, `config.rs:299-307` | keep-because |
| `gif` | `image_ops.rs:744-761` (GIF maker) | keep-because |
| `kamadak-exif` | `metadata.rs:1` | keep-because |
| `trash`, `arboard`, `rfd` | `app.rs`, `ui.rs` | keep-because |
| `image` | `image_ops.rs`, `app.rs:288` | keep-because (features list can be trimmed: `dds`, `hdr`, `qoi`, `tga`, `pnm` are accepted by `STANDARD_EXTS` at `image_ops.rs:14-15`, so keep them unless the list is cut too) |
| `eframe`, `egui` | all UI files | keep-because until the GPUI port. Both are removed in that port. |

Note: `Cargo.toml:2` package name is `one-photo-viewer` and `Cargo.toml:5` description says "egui photo viewer".
Rename during the GPUI port, since the product name is Picasa Rebirth.

---

## Summary counts
- Dependencies to delete: 1 (`chrono`).
- Dead items to delete: 5 (`SAVE_EXTS`, `RingIndex::count`, `active_image_mut`, `BackgroundMode::is_transparent`, plus 3 unused parameters).
- Config fields to delete: 4.
- Duplicate paths to merge: 8.
- Oversized functions to split: 7.

Re-run `cargo check` and `cargo clippy -- -W dead_code -W unused` after each deletion batch. The Windows build needs the MSVC setup in `docs/rebuild/BRIEF.md`, not Git Bash.
