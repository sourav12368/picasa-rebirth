use super::{
    controls::{button, col, key_cap, row, section_group, segmented, setting_row, step_slider, toggle_switch, BtnKind},
    library::icon,
    theme::Theme,
};
use crate::{
    app::Photos,
    config::{
        format_interval, parse_interval_sec, AppConfig, BackgroundMode, BorderStyle, SlideshowMode,
        ThemeMode, ToolbarConfig, SLIDESHOW_PRESETS,
    },
    keymap::{KeyCombo, KeyMapEntry, KeyRemap},
    macro_script::MacroStep,
    platform,
};
use gpui::{prelude::*, *};
use std::time::{Duration, Instant};

pub const TAB_GENERAL: usize = 0;
pub const TAB_APPEARANCE: usize = 1;
pub const TAB_SHORTCUTS: usize = 2;
pub const TAB_OVERLAY: usize = 3;
pub const TAB_ADVANCED: usize = 4;

const TABS: [(&str, &str); 5] = [
    ("General", "sliders-horizontal"),
    ("Appearance", "palette"),
    ("Shortcuts", "sliders"),
    ("Overlay", "eye"),
    ("Advanced", "magic-wand"),
];

const SAVE_FORMATS: [&str; 5] = [".png", ".jpg", ".bmp", ".tif", ".gif"];
const STEP_RATES: [u32; 5] = [20, 10, 5, 2, 1];
const SLIDE_LABELS: [&str; 7] = ["2s", "3s", "5s", "10s", "15s", "30s", "60s"];
const UI_SCALES: [f32; 4] = [0.9, 1.0, 1.15, 1.3];

pub struct SettingsState {
    pub overlay_open: bool,
    pub tab: usize,
    pub window: Option<AnyWindowHandle>,
    pub config_draft: String,
    pub config_editing: bool,
    pub config_select_all: bool,
    pub config_status: String,
    pub slide_interval_input: String,
    pub slide_interval_editing: bool,
    pub slide_interval_select_all: bool,
    pub slide_interval_error: Option<String>,
    pub keymap_selected: Option<usize>,
    pub record_stage: u8,
    pub record_from: Option<KeyCombo>,
    pub chip_editing: Option<usize>,
    pub keymap_status: String,
    pub macro_open: bool,
    pub macro_delay_input: String,
    pub macro_loop_input: String,
    pub macro_field: Option<usize>,
    pub macro_status: String,
    pub macro_tick_pending: bool,
    pub toolbar_expanded: bool,
    pub viewer_color_expanded: bool,
    pub help_open: bool,
    pub about_open: bool,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            overlay_open: false,
            tab: TAB_GENERAL,
            window: None,
            config_draft: String::new(),
            config_editing: false,
            config_select_all: false,
            config_status: String::new(),
            slide_interval_input: "5".into(),
            slide_interval_editing: false,
            slide_interval_select_all: false,
            slide_interval_error: None,
            keymap_selected: None,
            record_stage: 0,
            record_from: None,
            chip_editing: None,
            keymap_status: String::new(),
            macro_open: false,
            macro_delay_input: "200".into(),
            macro_loop_input: "1".into(),
            macro_field: None,
            macro_status: String::new(),
            macro_tick_pending: false,
            toolbar_expanded: false,
            viewer_color_expanded: false,
            help_open: false,
            about_open: false,
        }
    }
}

impl SettingsState {
    pub fn is_capturing_key(&self) -> bool {
        self.record_stage > 0 || self.chip_editing.is_some()
    }

    pub fn cancel_capture(&mut self) {
        self.record_stage = 0;
        self.record_from = None;
        self.chip_editing = None;
    }

    pub fn has_modal(&self) -> bool {
        self.overlay_open || self.macro_open || self.help_open || self.about_open
    }
}

pub struct SettingsWindow {
    pub app: Entity<Photos>,
    focus: FocusHandle,
}

impl Render for SettingsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focus.is_focused(w) {
            w.focus(&self.focus, cx);
        }
        let app_ref = self.app.clone();
        let (dark, size) = {
            let s = app_ref.read(cx);
            let sys_dark = matches!(
                w.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            );
            (s.config.effective_dark_mode(sys_dark), w.viewport_size())
        };
        let t = Theme::new(dark);
        let panel = self.app.update(cx, |s, cx| {
            s.render_settings_panel(t, dark, f32::from(size.width), f32::from(size.height), false, cx)
        });
        let app_key = self.app.clone();
        div()
            .size_full()
            .bg(t.window)
            .text_color(t.label)
            .font_family(Theme::font())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(move |_, e: &KeyDownEvent, w, cx| {
                let consumed = app_key.update(cx, |s, cx| s.handle_settings_key(e, w, cx));
                if consumed {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(panel)
    }
}

fn page_title(text: &'static str) -> Div {
    div().text_size(px(20.)).font_weight(FontWeight::SEMIBOLD).child(text)
}

fn system_dark(w: &Window) -> bool {
    matches!(
        w.appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

pub fn toolbar_entries(tb: &mut ToolbarConfig) -> [(&'static str, &mut bool); 19] {
    [
        ("Open", &mut tb.open),
        ("Save", &mut tb.save),
        ("Save as", &mut tb.save_as),
        ("Delete", &mut tb.delete),
        ("Print", &mut tb.print),
        ("Reset", &mut tb.reset),
        ("Crop", &mut tb.crop),
        ("Copy", &mut tb.copy),
        ("Paste", &mut tb.paste),
        ("Rotate left", &mut tb.rotate_left),
        ("Rotate right", &mut tb.rotate_right),
        ("Resize", &mut tb.resize),
        ("Color", &mut tb.color),
        ("Info", &mut tb.info),
        ("Maps", &mut tb.maps),
        ("Always on top", &mut tb.always_on_top),
        ("Background", &mut tb.background),
        ("Slideshow", &mut tb.slideshow),
        ("Menu", &mut tb.menu),
    ]
}

fn builtin_shortcuts() -> Vec<(&'static str, KeyCombo)> {
    let kc = |ctrl, alt, shift, key: &str| KeyCombo {
        ctrl,
        alt,
        shift,
        key: key.into(),
    };
    vec![
        ("Open image", kc(true, false, false, "O")),
        ("Save image", kc(true, false, false, "S")),
        ("Show in folder", kc(true, false, false, "F")),
        ("Settings", kc(true, false, false, "Comma")),
        ("Shortcuts", kc(true, false, false, "K")),
        ("Macros", kc(true, false, false, "M")),
        ("Config editor", kc(true, false, false, "T")),
        ("Play / pause slideshow", kc(false, false, false, "Space")),
        ("Previous image", kc(false, false, false, "Left")),
        ("Next image", kc(false, false, false, "Right")),
        ("Rotate left", kc(true, false, false, "Left")),
        ("Rotate right", kc(true, false, false, "Right")),
        ("Resize", kc(true, false, false, "R")),
        ("Noise removal", kc(true, false, false, "N")),
        ("Reset colour", kc(true, false, false, "Q")),
        ("Redo colour", kc(true, false, false, "W")),
        ("Toggle filmstrip", kc(true, false, false, "Num2")),
        ("Auto-hide filmstrip", kc(true, false, false, "Num3")),
        ("Always on top", kc(false, false, false, "F4")),
        ("Ghost overlay", kc(false, true, false, "G")),
        ("Hand over control", kc(false, false, false, "Backslash")),
        ("Fullscreen", kc(false, false, false, "F11")),
        ("Cycle border", kc(false, false, false, "F12")),
        ("Exit", kc(false, true, false, "F4")),
    ]
}

fn edit_text_line(buf: &mut String, select_all: &mut bool, k: &KeyCombo, e: &KeyDownEvent, multiline: bool, digits_only: bool) -> bool {
    if k.ctrl && k.key == "A" {
        *select_all = true;
        return true;
    }
    if k.key == "Backspace" || k.key == "Delete" {
        if *select_all {
            buf.clear();
        } else {
            buf.pop();
        }
        *select_all = false;
        return true;
    }
    if multiline && k.key == "Enter" {
        if *select_all {
            buf.clear();
            *select_all = false;
        }
        buf.push('\n');
        return true;
    }
    if !k.ctrl && !k.alt {
        if let Some(ch) = &e.keystroke.key_char {
            if ch.chars().any(char::is_control)
                || (digits_only && !ch.chars().all(|c| c.is_ascii_digit()))
            {
                return true;
            }
            if *select_all {
                buf.clear();
                *select_all = false;
            }
            buf.push_str(ch);
            return true;
        }
    }
    false
}

impl Photos {
    pub fn effective_dark(&self, w: &Window) -> bool {
        self.config.effective_dark_mode(system_dark(w))
    }

    pub fn apply_screenshot_settings_env(&mut self) {
        if !self.screenshot {
            return;
        }
        if let Ok(tab) = std::env::var("PICASA_SETTINGS_TAB") {
            self.settings.tab = match tab.as_str() {
                "general" => TAB_GENERAL,
                "appearance" => TAB_APPEARANCE,
                "shortcuts" => TAB_SHORTCUTS,
                "overlay" => TAB_OVERLAY,
                "advanced" => TAB_ADVANCED,
                _ => TAB_GENERAL,
            };
            self.settings.overlay_open = true;
            self.settings.config_draft = self.config.to_editor_text();
        }
        if std::env::var_os("PICASA_SHORTCUT_CONFLICT").is_some() {
            self.keymap.entries = vec![
                KeyMapEntry {
                    from: KeyCombo {
                        ctrl: true,
                        alt: false,
                        shift: false,
                        key: "Right".into(),
                    },
                    to: KeyCombo {
                        ctrl: false,
                        alt: false,
                        shift: false,
                        key: "Space".into(),
                    },
                    tag: "Custom".into(),
                },
                KeyMapEntry {
                    from: KeyCombo {
                        ctrl: false,
                        alt: true,
                        shift: false,
                        key: "F4".into(),
                    },
                    to: KeyCombo {
                        ctrl: false,
                        alt: false,
                        shift: false,
                        key: "Escape".into(),
                    },
                    tag: "Exit by Escape".into(),
                },
            ];
            self.keymap.rebuild_index();
            self.settings.keymap_selected = Some(0);
            self.settings.keymap_status = "Conflict detected — pick another key or reset".into();
        }
        if std::env::var_os("PICASA_MACRO_PRESET").is_some() {
            self.macros.steps = crate::macro_script::MacroRunnerState::preset_next_rotate_right();
            self.settings.macro_status = "Loaded preset: Rotate Right + Save + Next".into();
        }
        if std::env::var_os("PICASA_SETTINGS_DARK").is_some() {
            self.config.apply_theme_mode(ThemeMode::Dark);
        }
        if std::env::var_os("PICASA_TOOLBAR_EXPAND").is_some() {
            self.settings.toolbar_expanded = true;
        }
        if let Ok(name) = std::env::var("PICASA_DIALOG") {
            match name.as_str() {
                "macro" => self.settings.macro_open = true,
                "help" => self.settings.help_open = true,
                "about" => self.settings.about_open = true,
                _ => {}
            }
        }
    }

    pub fn open_settings(&mut self, tab: usize, cx: &mut Context<Self>) {
        self.close_lib_menu();
        self.viewer.close_menu();
        self.viewer.close_slideshow_popover();
        self.overlay.popover = false;
        let sec = self.config.slide_time_sec;
        self.settings.slide_interval_input = if (sec - sec.round()).abs() < 0.005 {
            format!("{:.0}", sec.round())
        } else {
            format!("{sec}")
        };
        self.settings.slide_interval_editing = false;
        self.settings.slide_interval_error = None;
        self.settings.tab = tab.min(TAB_ADVANCED);
        if tab == TAB_ADVANCED && self.settings.config_draft.is_empty() {
            self.settings.config_draft = self.config.to_editor_text();
        }
        if self.screenshot {
            self.settings.overlay_open = true;
            cx.notify();
            return;
        }
        if let Some(handle) = self.settings.window {
            let ok = handle
                .update(cx, |_, w, _| {
                    w.activate_window();
                })
                .is_ok();
            if ok {
                cx.notify();
                return;
            }
            self.settings.window = None;
        }
        let app_entity = cx.entity();
        let app_close = app_entity.clone();
        let bounds = Bounds::centered(None, size(px(560.), px(640.)), cx);
        let opened = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Settings".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(480.), px(420.))),
                is_resizable: false,
                ..Default::default()
            },
            move |w, cx| {
                let focus = cx.focus_handle();
                w.focus(&focus, cx);
                let weak_app = app_close.downgrade();
                w.on_window_should_close(cx, move |_, cx| {
                    if let Some(a) = weak_app.upgrade() {
                        a.update(cx, |s, cx| {
                            s.settings.cancel_capture();
                            s.settings.config_editing = false;
                            s.settings.window = None;
                            cx.notify();
                        });
                    }
                    true
                });
                cx.new(|_| SettingsWindow {
                    app: app_entity,
                    focus,
                })
            },
        );
        cx.spawn(async move |this, cx| match opened.await {
            Ok(win) => {
                this.update(cx, |s, cx| {
                    s.settings.window = Some(win.into());
                    cx.notify();
                })
                .ok();
            }
            Err(_) => {
                this.update(cx, |s, cx| {
                    s.settings.overlay_open = true;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        cx.notify();
    }

    pub fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings.cancel_capture();
        self.settings.config_editing = false;
        self.settings.overlay_open = false;
        if let Some(handle) = self.settings.window.take() {
            let _ = handle.update(cx, |_, w, _| w.remove_window());
        }
        cx.notify();
    }

    pub fn handle_settings_key(
        &mut self,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let k = KeyCombo::from_gpui(&e.keystroke);
        if self.settings.is_capturing_key() {
            if k.key == "Escape" {
                self.settings.cancel_capture();
                self.settings.keymap_status = "Key capture cancelled".into();
                return true;
            }
            if matches!(k.key.as_str(), "Control" | "Shift" | "Alt" | "Meta" | "Super") {
                return true;
            }
            if let Some(idx) = self.settings.chip_editing.take() {
                if let Some(entry) = self.keymap.entries.get_mut(idx) {
                    entry.to = k.clone();
                    self.keymap.rebuild_index();
                    self.settings.keymap_status = self
                        .keymap
                        .conflict_for(idx)
                        .unwrap_or_else(|| format!("Updated shortcut to {}", k.display()));
                }
                return true;
            }
            if self.settings.record_stage == 1 {
                self.settings.record_from = Some(k.clone());
                self.settings.record_stage = 2;
                self.settings.keymap_status =
                    format!("Original: {}. Now press NEW key (Esc cancels)…", k.display());
                return true;
            }
            if self.settings.record_stage == 2 {
                if let Some(from) = self.settings.record_from.take() {
                    let idx = self.keymap.entries.len();
                    self.keymap.entries.push(KeyMapEntry {
                        from: from.clone(),
                        to: k.clone(),
                        tag: "Custom".into(),
                    });
                    self.keymap.rebuild_index();
                    self.settings.keymap_selected = Some(idx);
                    self.settings.keymap_status = self
                        .keymap
                        .conflict_for(idx)
                        .unwrap_or_else(|| format!("Mapped {} → {}", from.display(), k.display()));
                }
                self.settings.record_stage = 0;
                return true;
            }
        }
        if self.settings.slide_interval_editing {
            if k.key == "Escape" {
                self.settings.slide_interval_editing = false;
                self.settings.slide_interval_select_all = false;
                self.settings.slide_interval_error = None;
                return true;
            }
            if k.key == "Enter" {
                match parse_interval_sec(&self.settings.slide_interval_input) {
                    Ok(sec) => {
                        self.config.slideshow_mode = SlideshowMode::Timer;
                        self.config.slide_time_sec = sec;
                        self.config.save();
                        self.settings.slide_interval_editing = false;
                        self.settings.slide_interval_select_all = false;
                        self.settings.slide_interval_error = None;
                    }
                    Err(msg) => {
                        self.settings.slide_interval_error = Some(msg.to_string());
                    }
                }
                return true;
            }
            if k.ctrl && k.key == "A" {
                self.settings.slide_interval_select_all = true;
                return true;
            }
            if k.key == "Backspace" || k.key == "Delete" {
                if self.settings.slide_interval_select_all {
                    self.settings.slide_interval_input.clear();
                } else {
                    self.settings.slide_interval_input.pop();
                }
                self.settings.slide_interval_select_all = false;
                self.settings.slide_interval_error = None;
                return true;
            }
            if !k.ctrl && !k.alt {
                if let Some(ch) = &e.keystroke.key_char {
                    if ch.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
                        if self.settings.slide_interval_select_all {
                            self.settings.slide_interval_input.clear();
                            self.settings.slide_interval_select_all = false;
                        }
                        if self.settings.slide_interval_input.len() < 12 {
                            self.settings.slide_interval_input.push_str(ch);
                        }
                        self.settings.slide_interval_error = None;
                    }
                    return true;
                }
            }
        }
        if self.settings.config_editing {
            if k.key == "Escape" {
                self.settings.config_editing = false;
                self.settings.config_select_all = false;
                return true;
            }
            if edit_text_line(
                &mut self.settings.config_draft,
                &mut self.settings.config_select_all,
                &k,
                e,
                true,
                false,
            ) {
                return true;
            }
        }
        if k.key == "Escape" {
            if self.settings.window.is_some() {
                w.remove_window();
            } else {
                self.close_settings(cx);
            }
            return true;
        }
        if k.ctrl && k.key == "K" {
            self.settings.tab = TAB_SHORTCUTS;
            return true;
        }
        if k.ctrl && k.key == "M" {
            self.settings.macro_open = true;
            return true;
        }
        false
    }

    pub fn handle_macro_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let k = KeyCombo::from_gpui(&e.keystroke);
        if k.key == "Escape" {
            if self.settings.macro_field.take().is_some() {
                return true;
            }
            self.settings.macro_open = false;
            cx.notify();
            return true;
        }
        if let Some(field) = self.settings.macro_field {
            if k.key == "Enter" {
                self.settings.macro_field = None;
                return true;
            }
            let buf = if field == 0 {
                &mut self.settings.macro_delay_input
            } else {
                &mut self.settings.macro_loop_input
            };
            let mut sel = false;
            if edit_text_line(buf, &mut sel, &k, e, false, true) {
                return true;
            }
        }
        false
    }

    pub fn start_macro_run(&mut self, cx: &mut Context<Self>) {
        if self.macros.steps.is_empty() {
            self.settings.macro_status = "Add a step or load a preset first.".into();
            cx.notify();
            return;
        }
        self.macros.recording = false;
        self.macros.start_run();
        self.settings.macro_status = "Running macro…".into();
        self.schedule_macro_tick(cx);
        cx.notify();
    }

    pub fn stop_macro_run(&mut self, cx: &mut Context<Self>) {
        let was_running = self.macros.running;
        self.macros.stop();
        self.settings.macro_status = if was_running {
            "Macro cancelled".into()
        } else {
            "Macro stopped".into()
        };
        cx.notify();
    }

    fn schedule_macro_tick(&mut self, cx: &mut Context<Self>) {
        if self.settings.macro_tick_pending || !self.macros.running {
            return;
        }
        self.settings.macro_tick_pending = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
            this.update(cx, |s, cx| {
                s.settings.macro_tick_pending = false;
                if !s.macros.running {
                    cx.notify();
                    return;
                }
                let file_count = s.viewer.files.len().max(1);
                if let Some(combo) = s.macros.step_ready(Instant::now(), file_count) {
                    if let Some(cmd) = crate::commands::Command::from_key(&combo) {
                        let step_no = s.macros.pc;
                        s.settings.macro_status =
                            format!("Step {step_no}/{}: {}", s.macros.steps.len(), combo.display());
                        s.dispatch_macro_command(cmd, cx);
                    }
                }
                if s.macros.running {
                    s.schedule_macro_tick(cx);
                } else if s.settings.macro_status.starts_with("Running")
                    || s.settings.macro_status.starts_with("Step ")
                {
                    s.settings.macro_status = "Macro complete".into();
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn dispatch_macro_command(&mut self, cmd: crate::commands::Command, cx: &mut Context<Self>) {
        use crate::commands::Command::*;
        match cmd {
            Step(d) => self.navigate(d, cx),
            Rotate(_) | Mirror(_) => self.edit_transform(cmd),
            File(a) => self.file_action(a, cx),
            Reload => self.load_current(0, cx),
            Slide(b) => {
                self.viewer.toggle_slideshow(
                    b,
                    self.config.slideshow_mode,
                    self.config.slide_time_sec,
                    Instant::now(),
                );
            }
            Star => {
                if let Some(p) = self.viewer.current().cloned() {
                    self.star(p, cx);
                }
            }
            Info => {
                self.config.show_info_bar = !self.config.show_info_bar;
                self.config.save();
            }
            Strip => {
                self.config.show_thumbnails = !self.config.show_thumbnails;
                self.config.save();
            }
            Toolbar => {
                self.config.show_toolbar = !self.config.show_toolbar;
                self.config.save();
            }
            _ => {}
        }
    }

    fn open_keymap_dialog(&mut self, save: bool, cx: &mut Context<Self>) {
        let dir = AppConfig::keymap_dir();
        let _ = std::fs::create_dir_all(&dir);
        let picker = rfd::AsyncFileDialog::new()
            .set_title(if save { "Save keymap" } else { "Open keymap" })
            .set_directory(&dir)
            .add_filter("Keymap JSON", &["json"]);
        cx.spawn(async move |this, cx| {
            let _pause = platform::ModalElevationGuard::pause();
            let chosen = if save {
                picker.set_file_name("keymap.json").save_file().await
            } else {
                picker.pick_file().await
            };
            if let Some(file) = chosen {
                let path = file.path().to_path_buf();
                this.update(cx, |s, cx| {
                    if save {
                        match s.keymap.save_file(&path) {
                            Ok(()) => {
                                s.config.active_keymap_path =
                                    Some(path.to_string_lossy().into_owned());
                                s.config.save();
                                s.settings.keymap_status = format!("Saved {}", path.display());
                            }
                            Err(e) => s.settings.keymap_status = format!("Save failed: {e}"),
                        }
                    } else if let Some(loaded) = KeyRemap::load_file(&path) {
                        s.keymap = loaded;
                        s.config.active_keymap_path = Some(path.to_string_lossy().into_owned());
                        s.config.save();
                        s.settings.keymap_selected = None;
                        s.settings.keymap_status = format!("Loaded {}", path.display());
                    } else {
                        s.settings.keymap_status = "Invalid keymap JSON".into();
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn open_macro_dialog(&mut self, save: bool, cx: &mut Context<Self>) {
        let dir = AppConfig::macro_dir();
        let _ = std::fs::create_dir_all(&dir);
        let picker = rfd::AsyncFileDialog::new()
            .set_title(if save { "Save macro" } else { "Open macro" })
            .set_directory(&dir)
            .add_filter("Macro JSON", &["json"]);
        cx.spawn(async move |this, cx| {
            let _pause = platform::ModalElevationGuard::pause();
            let chosen = if save {
                picker.set_file_name("macro.json").save_file().await
            } else {
                picker.pick_file().await
            };
            if let Some(file) = chosen {
                let path = file.path().to_path_buf();
                this.update(cx, |s, cx| {
                    if save {
                        match s.macros.save_file(&path) {
                            Ok(()) => {
                                s.settings.macro_status = format!("Saved {}", path.display())
                            }
                            Err(e) => s.settings.macro_status = format!("Save failed: {e}"),
                        }
                    } else {
                        match s.macros.load_file(&path) {
                            Ok(()) => {
                                s.settings.macro_status = format!("Loaded {}", path.display())
                            }
                            Err(e) => s.settings.macro_status = format!("Load failed: {e}"),
                        }
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    pub fn render_settings_panel(
        &mut self,
        t: Theme,
        dark: bool,
        width: f32,
        height: f32,
        overlay: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let active_tab = self.settings.tab;
        let entity = cx.entity();
        let mut tab_bar = row()
            .w_full()
            .h(px(52.))
            .flex_none()
            .px(px(12.))
            .justify_center()
            .gap(px(8.))
            .bg(t.sidebar)
            .when(overlay, |d| d.rounded_t(px(14.)))
            .border_b_1()
            .border_color(t.separator);
        for (i, (label, glyph)) in TABS.iter().enumerate() {
            let active = i == active_tab;
            tab_bar = tab_bar.child(
                div()
                    .id(("set-tab", i))
                    .min_w(px(62.))
                    .h(px(42.))
                    .px(px(8.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .when(active, |d| d.bg(t.tint))
                    .when(!active, |d| d.hover(move |s| s.bg(t.hover)))
                    .on_click(Self::click(cx, move |s| {
                        s.settings.cancel_capture();
                        s.settings.config_editing = false;
                        s.settings.tab = i;
                        if i == TAB_ADVANCED && s.settings.config_draft.is_empty() {
                            s.settings.config_draft = s.config.to_editor_text();
                        }
                    }))
                    .child(icon(glyph, 16., if active { t.accent_text } else { t.secondary }))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(if active { t.accent_text } else { t.secondary })
                            .child(*label),
                    ),
            );
        }
        if overlay {
            let ent = entity.clone();
            tab_bar = tab_bar.child(
                div()
                    .id("set-close")
                    .ml(px(4.))
                    .size(px(28.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(move |s| s.bg(t.hover))
                    .on_click(move |_, _, cx| {
                        ent.update(cx, |s, cx| s.close_settings(cx));
                    })
                    .child(icon("x", 14., t.secondary)),
            );
        }
        let body = match active_tab {
            TAB_GENERAL => self.settings_general(t, dark, cx),
            TAB_APPEARANCE => self.settings_appearance(t, dark, cx),
            TAB_SHORTCUTS => self.settings_shortcuts(t, cx),
            TAB_OVERLAY => self.settings_overlay(t, dark, cx),
            _ => self.settings_advanced(t, cx),
        };
        let body_h = (height - 52.).max(100.);
        div()
            .w(px(width))
            .h(px(height))
            .flex()
            .flex_col()
            .bg(t.window)
            .when(overlay, |d| {
                d.rounded(px(14.))
                    .border_1()
                    .border_color(t.separator)
                    .shadow_lg()
            })
            .text_color(t.label)
            .font_family(Theme::font())
            .overflow_hidden()
            .child(tab_bar)
            .child(
                div()
                    .id("settings-scroll")
                    .w_full()
                    .h(px(body_h))
                    .overflow_y_scroll()
                    .px(px(24.))
                    .pt(px(20.))
                    .pb(px(28.))
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(body),
            )
    }

    fn act(cx: &Context<Self>, f: impl Fn(&mut Photos) + 'static) -> impl Fn(&mut Window, &mut App) {
        let ent = cx.entity();
        move |_, cx| {
            ent.update(cx, |s, cx| {
                f(s);
                cx.notify()
            });
        }
    }

    fn click(
        cx: &Context<Self>,
        f: impl Fn(&mut Photos) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
        let act = Self::act(cx, f);
        move |_, w, cx| act(w, cx)
    }

    fn choice_row(
        &self,
        id: &'static str,
        label: &'static str,
        desc: Option<&'static str>,
        opts: &[&'static str],
        sel: usize,
        t: Theme,
        dark: bool,
        cx: &Context<Self>,
        apply: impl Fn(&mut Photos, usize) + Clone + 'static,
    ) -> AnyElement {
        let ent = cx.entity();
        let pick = move |i, _: &mut Window, cx: &mut App| {
            ent.update(cx, |s, cx| {
                apply(s, i);
                s.config.save();
                cx.notify();
            });
        };
        setting_row(label, desc, segmented(id, opts, sel, t, dark, pick), t).into_any_element()
    }

    fn slider_row(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
        desc: Option<&'static str>,
        value: f32,
        (min, max): (f32, f32),
        readout: String,
        t: Theme,
        cx: &Context<Self>,
        apply: impl Fn(&mut Photos, f32) + 'static,
    ) -> AnyElement {
        let ent = cx.entity();
        let slider = step_slider(id, value, min, max, readout, t, move |v, _, cx| {
            ent.update(cx, |s, cx| {
                apply(s, v);
                s.config.save();
                cx.notify();
            });
        });
        setting_row(label, desc, slider, t).into_any_element()
    }

    fn toggle_row(
        &self,
        id: &'static str,
        label: &'static str,
        desc: Option<&'static str>,
        value: bool,
        t: Theme,
        cx: &Context<Self>,
        apply: impl Fn(&mut Photos) + 'static,
    ) -> AnyElement {
        setting_row(
            label,
            desc,
            toggle_switch(id, value, t, Self::act(cx, move |s| {
                apply(s);
                s.config.save();
            })),
            t,
        )
        .into_any_element()
    }

    fn settings_general(&self, t: Theme, dark: bool, cx: &Context<Self>) -> Div {
        let c = &self.config;
        let step_idx = STEP_RATES
            .iter()
            .position(|&r| r == c.max_step_hz)
            .unwrap_or(0);
        let fmt_idx = SAVE_FORMATS
            .iter()
            .position(|&f| f == c.default_save_format.as_str())
            .unwrap_or(0);
        let slide_idx = SLIDESHOW_PRESETS
            .iter()
            .position(|&v| (v - c.slide_time_sec).abs() < 0.005)
            .unwrap_or(usize::MAX);
        let mode_idx = match c.slideshow_mode {
            SlideshowMode::Timer => 0,
            SlideshowMode::ManualAdvance => 1,
        };
        let editing_int = self.settings.slide_interval_editing;
        let int_input = if editing_int {
            format!("{}▏", self.settings.slide_interval_input)
        } else if self.settings.slide_interval_input.is_empty() {
            format!("{:.1}", c.slide_time_sec)
        } else {
            self.settings.slide_interval_input.clone()
        };
        let int_err = self.settings.slide_interval_error.clone();
        let int_desc = match c.slideshow_mode {
            SlideshowMode::ManualAdvance => "Manual advance (no timer)".to_string(),
            SlideshowMode::Timer => format!("Current: {} (0.5–3600 s)", format_interval(c.slide_time_sec)),
        };
        col()
            .gap(px(16.))
            .child(page_title("General"))
            .child(section_group(
                Some("Opening & window state"),
                vec![
                    self.toggle_row("g-rem-bg", "Remember background", None, c.remember_bg, t, cx, |s| s.config.remember_bg = !s.config.remember_bg),
                    self.toggle_row("g-rem-pos", "Remember window position", None, c.remember_position, t, cx, |s| s.config.remember_position = !s.config.remember_position),
                    self.toggle_row("g-rem-size", "Remember window size", None, c.remember_size, t, cx, |s| s.config.remember_size = !s.config.remember_size),
                    self.toggle_row("g-rem-full", "Remember fullscreen", None, c.remember_fullscreen, t, cx, |s| s.config.remember_fullscreen = !s.config.remember_fullscreen),
                    self.toggle_row("g-sub", "Include subfolders", None, c.subfolders_at_folder_open, t, cx, |s| s.config.subfolders_at_folder_open = !s.config.subfolders_at_folder_open),
                    self.toggle_row("g-nat", "Natural sort order", None, c.natural_sort, t, cx, |s| s.config.natural_sort = !s.config.natural_sort),
                ],
                t,
            ))
            .child(section_group(
                Some("Navigation"),
                vec![
                    self.toggle_row("g-wheel", "Wheel switches images", Some("Scroll wheel steps instead of zooming"), c.wheel_step, t, cx, |s| s.config.wheel_step = !s.config.wheel_step),
                    self.toggle_row("g-esc", "Escape exits app", Some("Close immediately instead of clearing crop or leaving fullscreen"), c.exit_by_escape, t, cx, |s| s.config.exit_by_escape = !s.config.exit_by_escape),
                    self.toggle_row("g-loop", "Loop images", None, c.loop_images, t, cx, |s| s.config.loop_images = !s.config.loop_images),
                    self.toggle_row("g-rand", "Shuffle order", None, c.random_order, t, cx, |s| s.config.random_order = !s.config.random_order),
                    self.choice_row("g-hz", "Max step rate", Some("Hold-key navigation throttle"), &["20", "10", "5", "2", "1"], step_idx, t, dark, cx, move |s, i| { s.config.max_step_hz = STEP_RATES[i]; }),
                ],
                t,
            ))
            .child(section_group(
                Some("Slideshow"),
                vec![
                    self.toggle_row("g-ss-start", "Start slideshow on open", None, c.slideshow_start, t, cx, |s| s.config.slideshow_start = !s.config.slideshow_start),
                    self.toggle_row("g-ss-zoom", "Ken-Burns zoom effect", None, c.zoom_effect, t, cx, |s| s.config.zoom_effect = !s.config.zoom_effect),
                    self.choice_row("g-ss-mode", "Advance mode", Some("Manual advance runs full-screen on arrows or click"), &["Timer", "Manual advance"], mode_idx, t, dark, cx, move |s, i| {
                        s.config.slideshow_mode = if i == 1 { SlideshowMode::ManualAdvance } else { SlideshowMode::Timer };
                        s.settings.slide_interval_error = None;
                    }),
                    self.choice_row("g-int", "Interval presets", None, &SLIDE_LABELS, slide_idx, t, dark, cx, move |s, i| {
                        let sec = SLIDESHOW_PRESETS[i];
                        s.config.slideshow_mode = SlideshowMode::Timer;
                        s.config.slide_time_sec = sec;
                        s.settings.slide_interval_input = format!("{:.0}", sec);
                        s.settings.slide_interval_editing = false;
                        s.settings.slide_interval_error = None;
                    }),
                    div()
                        .w_full()
                        .min_h(px(44.))
                        .px(px(12.))
                        .py(px(6.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .child(div().text_size(px(13.)).text_color(t.label).child("Manual interval (s)"))
                                        .child(div().text_size(px(11.)).text_color(t.secondary).child(int_desc)),
                                )
                                .child(
                                    row()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .id("g-int-custom")
                                                .w(px(74.))
                                                .h(px(26.))
                                                .px(px(8.))
                                                .rounded(px(5.))
                                                .bg(t.control_fill)
                                                .border_1()
                                                .border_color(if editing_int { Theme::accent() } else { t.separator })
                                                .cursor_text()
                                                .flex()
                                                .items_center()
                                                .text_size(px(12.))
                                                .text_color(t.label)
                                                .on_click(Self::click(cx, |s| {
                                                    s.settings.slide_interval_editing = true;
                                                    s.settings.slide_interval_select_all = true;
                                                    s.settings.slide_interval_error = None;
                                                }))
                                                .child(int_input),
                                        )
                                        .child(button("g-int-set", "Set", BtnKind::Primary, t, Self::act(cx, |s| {
                                            match parse_interval_sec(&s.settings.slide_interval_input) {
                                                Ok(sec) => {
                                                    s.config.slideshow_mode = SlideshowMode::Timer;
                                                    s.config.slide_time_sec = sec;
                                                    s.config.save();
                                                    s.settings.slide_interval_editing = false;
                                                    s.settings.slide_interval_select_all = false;
                                                    s.settings.slide_interval_error = None;
                                                }
                                                Err(msg) => {
                                                    s.settings.slide_interval_error = Some(msg.to_string());
                                                }
                                            }
                                        }))),
                                ),
                        )
                        .when_some(int_err, |d, msg| {
                            d.child(div().text_size(px(11.)).text_color(t.destructive).child(msg))
                        })
                        .into_any_element(),
                ],
                t,
            ))
            .child(section_group(
                Some("Saving"),
                vec![
                    self.choice_row("g-fmt", "Default format", None, &SAVE_FORMATS, fmt_idx, t, dark, cx, move |s, i| { s.config.default_save_format = SAVE_FORMATS[i].into(); }),
                    self.slider_row("g-jpg", "JPEG quality", None, c.jpeg_quality as f32, (10., 100.), format!("{}%", c.jpeg_quality), t, cx, move |s, val| { s.config.jpeg_quality = val.round().clamp(10., 100.) as u8; }),
                ],
                t,
            ))
    }

    fn settings_appearance(&self, t: Theme, dark: bool, cx: &Context<Self>) -> Div {
        let c = &self.config;
        let ent = cx.entity();
        let theme_idx = if c.follow_system_theme {
            2
        } else {
            match c.theme_mode() {
                ThemeMode::Light => 0,
                ThemeMode::Dark => 1,
                ThemeMode::Mixed => 3,
            }
        };
        let scale_idx = UI_SCALES
            .iter()
            .position(|&v| (v - c.interface_size).abs() < 0.05)
            .unwrap_or(1);
        let mut root = col()
            .gap(px(16.))
            .child(page_title("Appearance"))
            .child(section_group(
                Some("Theme & motion"),
                vec![
                    self.choice_row("a-theme", "Theme", Some("Light default, Dark, System, or Mixed"), &["Light", "Dark", "System", "Mixed"], theme_idx, t, dark, cx, move |s, i| match i {
                        0 => s.config.apply_theme_mode(ThemeMode::Light),
                        1 => s.config.apply_theme_mode(ThemeMode::Dark),
                        2 => s.config.follow_system_theme = true,
                        _ => s.config.apply_theme_mode(ThemeMode::Mixed),
                    }),
                    self.toggle_row("a-trans", "Reduce transparency", Some("Use solid opaque fills for chrome and glass"), c.reduce_transparency, t, cx, |s| s.config.reduce_transparency = !s.config.reduce_transparency),
                    self.toggle_row("a-anim", "Smooth zoom & slide", None, c.smooth_animations, t, cx, |s| s.config.smooth_animations = !s.config.smooth_animations),
                    self.choice_row("a-scale", "Interface size", None, &["0.9×", "1.0×", "1.15×", "1.3×"], scale_idx, t, dark, cx, move |s, i| s.config.interface_size = UI_SCALES[i]),
                ],
                t,
            ))
            .child(section_group(
                Some("Chrome & filmstrip"),
                vec![
                    self.toggle_row("a-tb", "Show toolbar (Ctrl+1)", None, c.show_toolbar, t, cx, |s| s.config.show_toolbar = !s.config.show_toolbar),
                    self.toggle_row("a-strip", "Show filmstrip (Ctrl+2)", None, c.show_thumbnails, t, cx, |s| s.config.show_thumbnails = !s.config.show_thumbnails),
                    self.toggle_row("a-astrip", "Auto-hide filmstrip (Ctrl+3)", None, c.auto_hide_thumbnails, t, cx, |s| s.config.auto_hide_thumbnails = !s.config.auto_hide_thumbnails),
                    self.toggle_row("a-arrows", "Auto-hide edge arrows", None, c.auto_hide_prev_next, t, cx, |s| s.config.auto_hide_prev_next = !s.config.auto_hide_prev_next),
                    self.slider_row("a-tsize", "Thumbnail size", None, c.thumbnail_size, (48., 160.), format!("{:.0} px", c.thumbnail_size), t, cx, move |s, val| { s.config.thumbnail_size = val.round().clamp(48., 160.); }),
                ],
                t,
            ))
            .child(
                row()
                    .child(button(
                        "a-cfg-tb",
                        if self.settings.toolbar_expanded {
                            "Hide toolbar buttons (19)"
                        } else {
                            "Configure toolbar (19)…"
                        },
                        BtnKind::Secondary,
                        t,
                        Self::act(cx, move |s| {
                            s.settings.toolbar_expanded = !s.settings.toolbar_expanded;
                        }),
                    ))
                    .child(button(
                        "a-cfg-vc",
                        if self.settings.viewer_color_expanded {
                            "Hide viewer colour"
                        } else {
                            "Viewer colour correction…"
                        },
                        BtnKind::Secondary,
                        t,
                        Self::act(cx, move |s| {
                            s.settings.viewer_color_expanded = !s.settings.viewer_color_expanded;
                        }),
                    )),
            );
        if self.settings.toolbar_expanded {
            let mut tb_clone = c.toolbar.clone();
            let labels: Vec<&'static str> = toolbar_entries(&mut tb_clone)
                .iter()
                .map(|(l, _)| *l)
                .collect();
            let values: Vec<bool> = toolbar_entries(&mut tb_clone)
                .iter()
                .map(|(_, v)| **v)
                .collect();
            let mut rows = Vec::new();
            for (i, label) in labels.into_iter().enumerate() {
                rows.push(
                    setting_row(
                        label,
                        None,
                        toggle_switch(("tb", i), values[i], t, Self::act(cx, move |s| {
                            let entries = toolbar_entries(&mut s.config.toolbar);
                            *entries[i].1 = !*entries[i].1;
                            s.config.save();
                        })),
                        t,
                    )
                    .into_any_element(),
                );
            }
            root = root.child(section_group(Some("Toolbar buttons"), rows, t));
        }
        if self.settings.viewer_color_expanded {
            let vc = &c.viewer_color;
            let specs: Vec<(&'static str, f32, f32, f32)> = vec![
                ("Brightness", vc.brightness, -0.5, 0.5),
                ("Contrast", vc.contrast, -1.0, 1.0),
                ("Hue", vc.hue, -180.0, 180.0),
                ("Saturation", vc.saturation, 0.0, 2.0),
                ("Gamma", vc.gamma, 0.1, 2.0),
                ("Temperature", vc.temperature, -0.6, 0.6),
                ("Tint", vc.tint, -0.4, 0.4),
                ("Red", vc.red, -1.0, 1.0),
                ("Green", vc.green, -1.0, 1.0),
                ("Blue", vc.blue, -1.0, 1.0),
            ];
            let mut rows = Vec::new();
            for (i, (label, val, min, max)) in specs.into_iter().enumerate() {
                let ent_i = ent.clone();
                rows.push(
                    setting_row(
                        label,
                        None,
                        step_slider(
                            ("vc", i),
                            val,
                            min,
                            max,
                            format!("{val:.2}"),
                            t,
                            move |next, _, cx| {
                                ent_i.update(cx, |s, cx| {
                                    let vc = &mut s.config.viewer_color;
                                    match i {
                                        0 => vc.brightness = next,
                                        1 => vc.contrast = next,
                                        2 => vc.hue = next,
                                        3 => vc.saturation = next,
                                        4 => vc.gamma = next,
                                        5 => vc.temperature = next,
                                        6 => vc.tint = next,
                                        7 => vc.red = next,
                                        8 => vc.green = next,
                                        _ => vc.blue = next,
                                    }
                                    s.config.save();
                                    s.regrade();
                                    cx.notify();
                                });
                            },
                        ),
                        t,
                    )
                    .into_any_element(),
                );
            }
            rows.push(
                setting_row(
                    "Negative",
                    None,
                    toggle_switch("vc-neg", vc.negative, t, Self::act(cx, move |s| {
                        s.config.viewer_color.negative = !s.config.viewer_color.negative;
                        s.config.save();
                        s.regrade();
                    })),
                    t,
                )
                .into_any_element(),
            );
            rows.push(
                setting_row(
                    "Reset viewer colour",
                    Some("Excluded from saved and copied exports"),
                    button("vc-reset", "Reset", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        s.config.viewer_color = Default::default();
                        s.config.save();
                        s.regrade();
                    })),
                    t,
                )
                .into_any_element(),
            );
            root = root.child(section_group(Some("Viewer colour correction"), rows, t));
        }
        root
    }

    fn settings_shortcuts(&self, t: Theme, cx: &Context<Self>) -> Div {
        let ent = cx.entity();
        let selected = self.settings.keymap_selected;
        let record_stage = self.settings.record_stage;
        let chip_edit = self.settings.chip_editing;
        let mut remap_rows: Vec<AnyElement> = Vec::new();
        if self.keymap.entries.is_empty() {
            remap_rows.push(
                div()
                    .px(px(12.))
                    .py(px(10.))
                    .text_size(px(12.))
                    .text_color(t.secondary)
                    .child("No custom remaps. Click Record remap or apply a preset below.")
                    .into_any_element(),
            );
        } else {
            for (i, entry) in self.keymap.entries.iter().enumerate() {
                let conflict = self.keymap.conflict_for(i);
                let is_sel = selected == Some(i);
                let is_edit = chip_edit == Some(i);
                let name = crate::commands::Command::from_key(&entry.from)
                    .map(|c| c.label().to_string())
                    .unwrap_or_else(|| entry.from.display());
                let e_del = ent.clone();
                let mut chips = row().gap(px(4.));
                if is_edit {
                    chips = chips.child(key_cap("Press keys…", true, t));
                } else {
                    for tok in entry.to.display_tokens() {
                        chips = chips.child(key_cap(tok, is_sel, t));
                    }
                }
                remap_rows.push(
                    div()
                        .id(("km-row", i))
                        .w_full()
                        .min_h(px(if conflict.is_some() { 46. } else { 36. }))
                        .px(px(12.))
                        .py(px(6.))
                        .cursor_pointer()
                        .when(is_sel, |d| d.bg(t.tint))
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .on_click(Self::click(cx, move |s| {
                            s.settings.keymap_selected = Some(i);
                        }))
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_size(px(13.))
                                        .text_color(t.label)
                                        .child(format!("{name}  ({})", entry.from.display())),
                                )
                                .child(
                                    row()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .id(("km-chip", i))
                                                .cursor_pointer()
                                                .on_click(Self::click(cx, move |s| {
                                                    s.settings.cancel_capture();
                                                    s.settings.chip_editing = Some(i);
                                                    s.settings.keymap_selected = Some(i);
                                                    s.settings.keymap_status =
                                                        "Press new key (Esc cancels)…".into();
                                                }))
                                                .child(chips),
                                        )
                                        .child(button(
                                            ("km-rst", i),
                                            "Reset",
                                            BtnKind::Borderless,
                                            t,
                                            move |_, cx| {
                                                e_del.update(cx, |s, cx| {
                                                    if i < s.keymap.entries.len() {
                                                        s.keymap.entries.remove(i);
                                                        s.keymap.rebuild_index();
                                                        s.settings.keymap_selected = None;
                                                        s.settings.keymap_status =
                                                            "Removed remap".into();
                                                        cx.notify();
                                                    }
                                                });
                                            },
                                        )),
                                ),
                        )
                        .when_some(conflict, |d, msg| {
                            d.child(
                                row()
                                    .gap(px(4.))
                                    .child(icon("info", 12., t.warning))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(t.warning)
                                            .child(msg),
                                    ),
                            )
                        })
                        .into_any_element(),
                );
            }
        }
        let mut builtin_rows: Vec<AnyElement> = Vec::new();
        for (name, combo) in builtin_shortcuts() {
            let resolved = self.keymap.effective_chord(&combo);
            builtin_rows.push(
                div()
                    .w_full()
                    .h(px(30.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_size(px(12.)).text_color(t.label).child(name))
                    .child(key_cap(resolved, false, t))
                    .into_any_element(),
            );
        }
        let e_rec = ent.clone();
        let e_open = ent.clone();
        let e_save = ent.clone();
        let rec_label = match record_stage {
            1 => "Press ORIGINAL key…",
            2 => "Press NEW key…",
            _ => "Record remap",
        };
        col()
            .gap(px(12.))
            .child(page_title("Keyboard shortcuts"))
            .child(section_group(Some("Active remaps"), remap_rows, t))
            .when(!self.settings.keymap_status.is_empty(), |d| {
                d.child(
                    div()
                        .text_size(px(12.))
                        .text_color(t.accent_text)
                        .child(self.settings.keymap_status.clone()),
                )
            })
            .child(
                row()
                    .flex_wrap()
                    .child(button(
                        "km-rec",
                        rec_label,
                        if record_stage > 0 {
                            BtnKind::Primary
                        } else {
                            BtnKind::Secondary
                        },
                        t,
                        move |_, cx| {
                            e_rec.update(cx, |s, cx| {
                                if s.settings.record_stage > 0 {
                                    s.settings.cancel_capture();
                                    s.settings.keymap_status = "Cancelled".into();
                                } else {
                                    s.settings.cancel_capture();
                                    s.settings.record_stage = 1;
                                    s.settings.keymap_status =
                                        "Press ORIGINAL key (Esc cancels)…".into();
                                }
                                cx.notify();
                            });
                        },
                    ))
                    .child(button("km-open", "Open…", BtnKind::Secondary, t, move |_, cx| {
                        e_open.update(cx, |s, cx| s.open_keymap_dialog(false, cx));
                    }))
                    .child(button("km-save", "Save…", BtnKind::Secondary, t, move |_, cx| {
                        e_save.update(cx, |s, cx| s.open_keymap_dialog(true, cx));
                    }))
                    .child(button("km-del", "Delete selected", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        if let Some(i) = s.settings.keymap_selected.take() {
                            if i < s.keymap.entries.len() {
                                s.keymap.entries.remove(i);
                                s.keymap.rebuild_index();
                                s.settings.keymap_status = "Deleted selected remap".into();
                            }
                        }
                    })))
                    .child(button("km-clr", "Reset all", BtnKind::Destructive, t, Self::act(cx, move |s| {
                        s.keymap.entries.clear();
                        s.keymap.rebuild_index();
                        s.config.active_keymap_path = None;
                        s.config.save();
                        s.settings.keymap_selected = None;
                        s.settings.keymap_status = "Cleared all remaps".into();
                    }))),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(button("km-p1", "Disable Space", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        s.keymap.entries = KeyRemap::preset_disable_space();
                        s.keymap.rebuild_index();
                        s.settings.keymap_status = "Applied preset: Disable Space".into();
                    })))
                    .child(button("km-p2", "Exit by Escape", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        s.keymap.entries = KeyRemap::preset_exit_by_escape();
                        s.keymap.rebuild_index();
                        s.settings.keymap_status = "Applied preset: Exit by Escape".into();
                    })))
                    .child(button("km-p3", "Simplify Ctrl", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        s.keymap.entries = KeyRemap::preset_simplify_ctrl();
                        s.keymap.rebuild_index();
                        s.settings.keymap_status =
                            "Applied preset: Simplify Ctrl (20 bindings)".into();
                    }))),
            )
            .child(section_group(Some("Effective shortcuts"), builtin_rows, t))
    }

    fn settings_overlay(&self, t: Theme, dark: bool, cx: &Context<Self>) -> Div {
        let c = &self.config;
        let border_idx = match c.border_style {
            BorderStyle::SolidWindow => 0,
            BorderStyle::Minimal => 1,
            BorderStyle::AutoHide => 2,
            BorderStyle::SystemDefault => 3,
        };
        col()
            .gap(px(16.))
            .child(page_title("Overlay"))
            .child(section_group(
                Some("Window behaviour"),
                vec![
                    self.toggle_row("o-pin", "Always on top (F4)", Some("Pin viewer above other windows"), c.always_on_top, t, cx, |s| {
                        s.config.always_on_top = !s.config.always_on_top;
                        s.overlay.promote = 4;
                    }),
                    self.toggle_row("o-move", "Move/zoom entire window (F3)", Some("Left drag moves window instead of panning"), c.fit_window, t, cx, |s| s.config.fit_window = !s.config.fit_window),
                    self.toggle_row("o-stretch", "Stretch small images", Some("Enlarge images smaller than viewport when fitting"), c.stretch, t, cx, |s| s.config.stretch = !s.config.stretch),
                    self.slider_row("o-alpha", "Overlay opacity", Some("Below 99% forces transparent background"), c.overlay_opacity * 100., (10., 100.), format!("{:.0}%", c.overlay_opacity * 100.), t, cx, move |s, val| { let a = (val / 100.).clamp(0.10, 1.0);
                                    s.config.overlay_opacity = a;
                                    if a < 0.99 {
                                        s.config.background = BackgroundMode::Transparent;
                                    } }),
                ],
                t,
            ))
            .child(section_group(
                Some("Border & chrome"),
                vec![
                    self.choice_row("o-bstyle", "Border style (F12)", None, &["Solid", "Minimal", "Auto hide", "OS"], border_idx, t, dark, cx, move |s, i| { s.config.border_style = match i {
                                    0 => BorderStyle::SolidWindow,
                                    1 => BorderStyle::Minimal,
                                    2 => BorderStyle::AutoHide,
                                    _ => BorderStyle::SystemDefault,
                                }; }),
                    self.slider_row("o-bw", "Border width", None, c.border_width, (1., 6.), format!("{:.1} px", c.border_width), t, cx, move |s, val| { s.config.border_width = (val * 2.).round() / 2.; }),
                    self.slider_row("o-bar", "Chrome opacity", None, c.bar_opacity * 100., (30., 100.), format!("{:.0}%", c.bar_opacity * 100.), t, cx, move |s, val| { s.config.bar_opacity = (val / 100.).clamp(0.30, 1.0); }),
                    self.toggle_row("o-rad", "Rounded corners (8 px)", None, c.corner_radius > 0, t, cx, |s| {
                        s.config.corner_radius = if s.config.corner_radius > 0 { 0 } else { 8 };
                    }),
                ],
                t,
            ))
            .child(
                div()
                    .px(px(12.))
                    .text_size(px(12.))
                    .text_color(t.secondary)
                    .child("Tip: Ghost (Alt+G) sets 58% opacity and pins the window. Press \\ anytime to recover control from click-through."),
            )
    }

    fn settings_advanced(&self, t: Theme, cx: &Context<Self>) -> Div {
        let c = &self.config;
        let ent = cx.entity();
        let e_rev = ent.clone();
        let draft = if self.settings.config_draft.is_empty() {
            c.to_editor_text()
        } else {
            self.settings.config_draft.clone()
        };
        let path_str = AppConfig::config_path().display().to_string();
        col()
            .gap(px(16.))
            .child(page_title("Advanced"))
            .child(section_group(
                Some("Prompts & rendering"),
                vec![
                    self.toggle_row("ad-trash", "Skip Move to Trash confirmation", None, c.never_ask_trash, t, cx, |s| s.config.never_ask_trash = !s.config.never_ask_trash),
                    self.toggle_row("ad-perm", "Skip permanent delete confirmation", None, c.never_ask_perm_delete, t, cx, |s| s.config.never_ask_perm_delete = !s.config.never_ask_perm_delete),
                    self.toggle_row("ad-block", "Block config writes (read-only)", None, c.block_config_save, t, cx, |s| s.config.block_config_save = !s.config.block_config_save),
                ],
                t,
            ))
            .child(section_group(
                Some("Files & automation"),
                vec![
                    setting_row(
                        "Config file",
                        None,
                        button("ad-rev", "Reveal folder", BtnKind::Secondary, t, move |_, cx| {
                            e_rev.update(cx, |_, _| {
                                let _ = platform::show_in_folder(&AppConfig::config_path());
                            });
                        }),
                        t,
                    )
                    .into_any_element(),
                    setting_row(
                        "Batch macros (Ctrl+M)",
                        Some("Record, loop, save and replay key sequences"),
                        button("ad-mac", "Open Macros…", BtnKind::Secondary, t, Self::act(cx, move |s| {
                            s.settings.macro_open = true;
                        })),
                        t,
                    )
                    .into_any_element(),
                ],
                t,
            ))
            .child(
                div()
                    .px(px(12.))
                    .text_size(px(11.))
                    .text_color(t.secondary)
                    .child(path_str),
            )
            .child(
                col()
                    .gap(px(6.))
                    .child(
                        row()
                            .justify_between()
                            .child(
                                div()
                                    .pl(px(12.))
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.secondary)
                                    .child("Raw config JSON (Ctrl+T / Shift+F2)"),
                            )
                            .when(self.settings.config_editing, |d| {
                                d.child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(t.accent_text)
                                        .child("Editing — Esc leaves text field"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("ad-json")
                            .w_full()
                            .h(px(150.))
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(t.grouped)
                            .border_1()
                            .border_color(if self.settings.config_editing {
                                Theme::accent()
                            } else {
                                t.separator
                            })
                            .overflow_y_scroll()
                            .cursor_text()
                            .text_size(px(11.))
                            .text_color(t.label)
                            .on_click(Self::click(cx, move |s| {
                                if s.settings.config_draft.is_empty() {
                                    s.settings.config_draft = s.config.to_editor_text();
                                }
                                s.settings.config_editing = true;
                            }))
                            .child(if self.settings.config_editing {
                                format!("{draft}▏")
                            } else {
                                draft
                            }),
                    )
                    .when(!self.settings.config_status.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(12.))
                                .text_color(if self.settings.config_status.starts_with("JSON") {
                                    t.destructive
                                } else {
                                    t.accent_text
                                })
                                .child(self.settings.config_status.clone()),
                        )
                    })
                    .child(
                        row()
                            .child(button("ad-apply", "Apply & Save", BtnKind::Primary, t, Self::act(cx, move |s| {
                                match AppConfig::load_from_str(&s.settings.config_draft) {
                                    Ok(parsed) => {
                                        s.config = parsed;
                                        s.config.save();
                                        s.settings.config_draft = s.config.to_editor_text();
                                        s.settings.config_editing = false;
                                        s.settings.config_status = "Config updated".into();
                                    }
                                    Err(err) => {
                                        s.settings.config_status = format!("JSON error: {err}");
                                    }
                                }
                            })))
                            .child(button("ad-revert", "Revert", BtnKind::Secondary, t, Self::act(cx, move |s| {
                                s.settings.config_draft = s.config.to_editor_text();
                                s.settings.config_editing = false;
                                s.settings.config_status = "Reverted draft".into();
                            })))
                            .child(button("ad-reset", "Reset to Defaults", BtnKind::Destructive, t, Self::act(cx, move |s| {
                                s.config = AppConfig::default();
                                s.config.save();
                                s.settings.config_draft = s.config.to_editor_text();
                                s.settings.config_editing = false;
                                s.settings.config_status = "Reset to defaults".into();
                            }))),
                    ),
            )
    }

    pub fn render_macro_sheet(
        &self,
        t: Theme,
        size: Size<Pixels>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let ent = cx.entity();
        let e_run = ent.clone();
        let e_clr = ent.clone();
        let e_open = ent.clone();
        let e_save = ent.clone();
        let mut steps_list = col().gap(px(4.));
        if self.macros.steps.is_empty() {
            steps_list = steps_list.child(
                div()
                    .p(px(10.))
                    .text_size(px(12.))
                    .text_color(t.secondary)
                    .child("No macro steps recorded. Click Record Keys or pick a preset."),
            );
        } else {
            for (i, step) in self.macros.steps.iter().enumerate() {
                let active = self.macros.running && self.macros.pc == i;
                steps_list = steps_list.child(
                    row()
                        .px(px(10.))
                        .h(px(28.))
                        .rounded(px(6.))
                        .when(active, |d| d.bg(t.tint))
                        .child(
                            div()
                                .w(px(26.))
                                .text_size(px(11.))
                                .text_color(t.secondary)
                                .child(format!("{}.", i + 1)),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(t.label)
                                .child(step.display()),
                        ),
                );
            }
        }
        let panel = col()
            .w(px(520.).min(size.width - px(24.)))
            .max_h((size.height - px(24.)).max(px(180.)))
            .p(px(20.))
            .gap(px(12.))
            .rounded(px(14.))
            .bg(t.raised)
            .border_1()
            .border_color(t.separator)
            .shadow_lg()
            .text_color(t.label)
            .font_family(Theme::font())
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Macros (Ctrl+M)"),
                    )
                    .child(button("mac-x", "Close", BtnKind::Borderless, t, Self::act(cx, move |s| {
                        s.settings.macro_open = false;
                    }))),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(button(
                        "mac-rec",
                        if self.macros.recording {
                            "Stop Recording"
                        } else {
                            "Record Keys"
                        },
                        if self.macros.recording {
                            BtnKind::Destructive
                        } else {
                            BtnKind::Secondary
                        },
                        t,
                        Self::act(cx, move |s| {
                            s.macros.recording = !s.macros.recording;
                            s.settings.macro_status = if s.macros.recording {
                                "Recording dispatched viewer keys…".into()
                            } else {
                                "Recording stopped".into()
                            };
                        }),
                    ))
                    .child(button(
                        "mac-run",
                        if self.macros.running { "Stop Run" } else { "Run" },
                        if self.macros.running {
                            BtnKind::Destructive
                        } else {
                            BtnKind::Primary
                        },
                        t,
                        move |_, cx| {
                            e_run.update(cx, |s, cx| {
                                if s.macros.running {
                                    s.stop_macro_run(cx);
                                } else {
                                    s.start_macro_run(cx);
                                }
                            });
                        },
                    ))
                    .child(button("mac-open", "Open…", BtnKind::Secondary, t, move |_, cx| {
                        e_open.update(cx, |s, cx| s.open_macro_dialog(false, cx));
                    }))
                    .child(button("mac-save", "Save…", BtnKind::Secondary, t, move |_, cx| {
                        e_save.update(cx, |s, cx| s.open_macro_dialog(true, cx));
                    }))
                    .child(button("mac-clr", "Clear", BtnKind::Secondary, t, move |_, cx| {
                        e_clr.update(cx, |s, cx| {
                            s.macros.stop();
                            s.macros.steps.clear();
                            s.settings.macro_status = "Cleared macro steps".into();
                            cx.notify();
                        });
                    })),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(button(
                        "mac-dfld",
                        format!(
                            "{} ms{}",
                            self.settings.macro_delay_input,
                            if self.settings.macro_field == Some(0) { "▏" } else { "" }
                        ),
                        BtnKind::Secondary,
                        t,
                        Self::act(cx, move |s| {
                            s.settings.macro_field = Some(0);
                        }),
                    ))
                    .child(button("mac-dadd", "Add Delay", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        let ms = s.settings.macro_delay_input.parse::<u64>().unwrap_or(200);
                        s.macros.steps.push(MacroStep::DelayMs(ms));
                        s.settings.macro_field = None;
                        s.settings.macro_status = format!("Added {ms} ms delay");
                    })))
                    .child(button("mac-ls", "Loop Start", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        s.macros.steps.push(MacroStep::LoopStart);
                        s.settings.macro_status = "Added Loop start".into();
                    })))
                    .child(button(
                        "mac-lfld",
                        format!(
                            "x{}{}",
                            self.settings.macro_loop_input,
                            if self.settings.macro_field == Some(1) { "▏" } else { "" }
                        ),
                        BtnKind::Secondary,
                        t,
                        Self::act(cx, move |s| {
                            s.settings.macro_field = Some(1);
                        }),
                    ))
                    .child(button("mac-le", "Loop End", BtnKind::Secondary, t, Self::act(cx, move |s| {
                        let n = s.settings.macro_loop_input.parse::<usize>().unwrap_or(1);
                        s.macros.steps.push(MacroStep::LoopEnd(n));
                        s.settings.macro_field = None;
                        s.settings.macro_status = if n == 0 {
                            "Added Loop x0 (all files)".into()
                        } else {
                            format!("Added Loop x{n}")
                        };
                    }))),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(button(
                        "mac-p1",
                        "Rotate Right + Save + Next",
                        BtnKind::Secondary,
                        t,
                        Self::act(cx, move |s| {
                            s.macros.steps =
                                crate::macro_script::MacroRunnerState::preset_next_rotate_right();
                            s.settings.macro_status =
                                "Loaded preset: Rotate Right + Save + Next".into();
                        }),
                    ))
                    .child(button(
                        "mac-p2",
                        "Rotate Left + Save + Next",
                        BtnKind::Secondary,
                        t,
                        Self::act(cx, move |s| {
                            s.macros.steps =
                                crate::macro_script::MacroRunnerState::preset_next_rotate_left();
                            s.settings.macro_status =
                                "Loaded preset: Rotate Left + Save + Next".into();
                        }),
                    )),
            )
            .child(
                div()
                    .id("macro-steps")
                    .w_full()
                    .max_h(px(220.))
                    .overflow_y_scroll()
                    .rounded(px(8.))
                    .bg(t.grouped)
                    .border_1()
                    .border_color(t.separator)
                    .p(px(6.))
                    .child(steps_list),
            )
            .when(!self.settings.macro_status.is_empty(), |d| {
                d.child(
                    div()
                        .text_size(px(12.))
                        .text_color(t.accent_text)
                        .child(self.settings.macro_status.clone()),
                )
            });
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgba(0x00000080))
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                if s.handle_macro_key(e, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(panel)
    }

    pub fn render_help_about_sheet(
        &self,
        about: bool,
        t: Theme,
        size: Size<Pixels>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let body = if about {
            col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Picasa Rebirth 2.0 — Community Edition"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(t.secondary)
                        .child("Built with Rust and GPUI 0.3.0. An independent tribute to Picasa with Library, darkroom Viewer, Edit panel, Overlay mode, Settings and Macro automation."),
                )
        } else {
            let mut rows = Vec::new();
            for (name, combo) in builtin_shortcuts() {
                rows.push(
                    row()
                        .h(px(26.))
                        .px(px(10.))
                        .justify_between()
                        .child(div().text_size(px(12.)).child(name))
                        .child(key_cap(self.keymap.effective_chord(&combo), false, t))
                        .into_any_element(),
                );
            }
            col()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(t.secondary)
                        .child("Mouse: Wheel zooms (or steps images), Double-click toggles Fit/100%, Middle-drag zoom box, Right-drag crops, Right-click opens tools."),
                )
                .child(
                    div()
                        .id("help-keys")
                        .max_h(px(280.))
                        .overflow_y_scroll()
                        .child(section_group(Some("Shortcuts"), rows, t)),
                )
        };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgba(0x00000080))
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                if KeyCombo::from_gpui(&e.keystroke).key == "Escape" {
                    s.settings.help_open = false;
                    s.settings.about_open = false;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                col()
                    .w(px(480.).min(size.width - px(24.)))
                    .p(px(20.))
                    .gap(px(12.))
                    .rounded(px(14.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.separator)
                    .shadow_lg()
                    .text_color(t.label)
                    .font_family(Theme::font())
                    .child(
                        row()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(if about { "About Picasa Rebirth" } else { "Shortcuts & help (F1)" }),
                            )
                            .child(button("ha-close", "Done", BtnKind::Primary, t, Self::act(cx, move |s| {
                                s.settings.help_open = false;
                                s.settings.about_open = false;
                            }))),
                    )
                    .child(body),
            )
    }
}
