use crate::{app::Photos, keymap::KeyCombo};
use gpui::{point, Context, Window};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Overlay(crate::overlay::Op),
    File(crate::files::Action),
    Edit,
    Library,
    Step(isize),
    Frame(isize),
    Slide(Option<bool>),
    Animate,
    Rotate(bool),
    Mirror(bool),
    Fit,
    Zoom(f32),
    Stretch(bool),
    Pan(f32, f32),
    Reload,
    Fullscreen,
    Strip,
    AutoStrip,
    Toolbar,
    Info,
    Star,
    MoveWindow,
    More,
    Escape,
    Open,
    Settings(usize),
    Macros,
    ConfigEditor,
    RevealConfig,
    Help,
    About,
}
impl Command {
    pub fn label(self) -> &'static str {
        use Command::*;
        match self {
            Overlay(_) => "Overlay control",
            File(_) => "File action",
            Edit => "Edit panel",
            Library => "Library",
            Step(-1) => "Previous image",
            Step(_) => "Next image",
            Frame(-1) => "Previous frame",
            Frame(_) => "Next frame",
            Slide(_) => "Play / pause slideshow",
            Animate => "Play / pause animation",
            Rotate(false) => "Rotate left",
            Rotate(true) => "Rotate right",
            Mirror(true) => "Mirror horizontal",
            Mirror(false) => "Mirror vertical",
            Fit => "Fit / 100%",
            Zoom(d) if d > 0. => "Zoom in",
            Zoom(_) => "Zoom out",
            Stretch(_) => "Fit stretch",
            Pan(..) => "Pan",
            Reload => "Reload image",
            Fullscreen => "Fullscreen",
            Strip => "Toggle filmstrip",
            AutoStrip => "Auto-hide filmstrip",
            Toolbar => "Toggle toolbar",
            Info => "Info overlay",
            Star => "Toggle star",
            MoveWindow => "Move/zoom window",
            More => "Context menu",
            Escape => "Escape / back",
            Open => "Open image",
            Settings(2) => "Keyboard shortcuts",
            Settings(_) => "Settings",
            Macros => "Macros",
            ConfigEditor => "Config editor",
            RevealConfig => "Reveal config folder",
            Help => "Help",
            About => "About",
        }
    }

    pub fn from_key(k: &KeyCombo) -> Option<Self> {
        use Command::*;
        if let Some(o) = crate::overlay::Op::key(k) {
            return Some(Overlay(o));
        }
        if let Some(a) = crate::files::Action::key(k) {
            return Some(File(a));
        }
        let key = k.key.as_str();
        Some(match (key, k.ctrl, k.alt, k.shift) {
            ("Left" | "R", false, false, false) => Step(-1),
            ("Right" | "F", false, false, false) => Step(1),
            ("PageUp", ..) => Frame(-1),
            ("PageDown", ..) => Frame(1),
            ("Space", false, false, false) => Slide(None),
            ("F9", ..) => Slide(Some(true)),
            ("F10", ..) => Slide(Some(false)),
            ("G", false, false, true) => Animate,
            ("Left" | "Right", true, false, false) => Rotate(key == "Right"),
            ("Left" | "Right" | "Up" | "Down", false, false, true) => {
                Mirror(matches!(key, "Left" | "Right"))
            }
            ("Up" | "Down", true, false, false) => Stretch(key == "Up"),
            ("Num0", _, false, false) | ("E", false, false, false) => Fit,
            ("OemPlus" | "OemMinus" | "Up" | "Down", false, _, _)
                if !k.alt || key.starts_with("Oem") =>
            {
                Zoom(
                    (if matches!(key, "OemPlus" | "Up") {
                        0.1
                    } else {
                        -0.1
                    }) * if k.alt { 0.01 } else { 1. },
                )
            }
            ("W", false, false, false) => Pan(0., 50.),
            ("S", false, false, false) => Pan(0., -50.),
            ("A", false, false, false) => Pan(50., 0.),
            ("D", false, false, false) => Pan(-50., 0.),
            ("F3", ..) => MoveWindow,
            ("F5", ..) | ("Z", true, false, false) => Reload,
            ("F11", ..) => Fullscreen,
            ("Num1", true, ..) => Toolbar,
            ("Num2", true, ..) => Strip,
            ("Num3", true, ..) => AutoStrip,
            ("D", true, ..) => Info,
            ("Escape", ..) => Escape,
            ("O", true, false, false) => Open,
            ("Comma", true, false, false) => Settings(crate::ui::settings::TAB_GENERAL),
            ("K", true, false, false) => Settings(crate::ui::settings::TAB_SHORTCUTS),
            ("M", true, false, false) => Macros,
            ("T", true, false, false) | ("F2", false, false, true) => ConfigEditor,
            ("F2", true, false, false) => RevealConfig,
            ("F1", false, false, false) => Help,
            ("F1", true, false, false) => About,
            ("M", false, false, false) => More,
            _ => return None,
        })
    }
}
impl Photos {
    pub fn dispatch(&mut self, cmd: Command, w: &mut Window, cx: &mut Context<Self>) {
        use Command::*;
        if let Overlay(op) = cmd {
            self.overlay_action(op, w, cx);
            return;
        }
        if cmd == Fullscreen {
            self.overlay_action(crate::overlay::Op::Full, w, cx);
            return;
        }
        if let File(a) = cmd {
            self.file_action(a, cx);
            return;
        }
        if matches!(cmd, Library | Reload | Slide(Some(true))) && !self.can_leave() {
            return;
        }
        if matches!(cmd, Frame(_) | Animate | Slide(_)) {
            if self.edit.open {
                self.edit_done()
            }
            self.clear_edit();
            if matches!(cmd, Frame(_)) {
                self.viewer.playing = false;
            }
        }
        if cmd == Edit {
            if self.edit.open {
                self.edit_done()
            } else {
                self.edit_open(0)
            }
            cx.notify();
            return;
        }
        if cmd == Escape && !self.config.exit_by_escape && self.edit_escape() {
            cx.notify();
            return;
        }
        if matches!(cmd, Rotate(_) | Mirror(_)) {
            self.edit_transform(cmd);
            cx.notify();
            return;
        }
        let v = &mut self.viewer;
        v.last_action = Some(Instant::now());
        if !matches!(cmd, More | Escape) {
            v.close_menu();
            if !matches!(cmd, Slide(_)) {
                v.close_slideshow_popover();
            }
        }
        match cmd {
            Edit | File(_) => unreachable!(),
            Library => self.return_library(cx),
            Open => self.choose(false, cx),
            Step(d) => self.navigate(d, cx),
            Frame(d) => {
                if !v.loading {
                    v.frame(d, &self.config.viewer_color)
                }
            }
            Slide(b) => {
                let mode = self.config.slideshow_mode;
                let sec = self.config.slide_time_sec;
                let started = v.toggle_slideshow(b, mode, sec, Instant::now());
                if started {
                    v.close_slideshow_popover();
                    if mode == crate::config::SlideshowMode::ManualAdvance
                        && !self.screenshot
                        && !w.is_fullscreen()
                        && !self.overlay.full
                    {
                        self.viewer.slideshow_entered_fullscreen = true;
                        self.overlay_action(crate::overlay::Op::Full, w, cx);
                    }
                } else if self.viewer.slideshow_entered_fullscreen {
                    self.viewer.slideshow_entered_fullscreen = false;
                    if w.is_fullscreen() || self.overlay.full {
                        self.overlay_action(crate::overlay::Op::Full, w, cx);
                    }
                }
            }
            Animate => {
                v.playing = !v.playing;
                v.frame_time = Some(Instant::now())
            }
            Rotate(_) | Mirror(_) => unreachable!(),
            Fit => {
                v.set_fit(!v.fit, self.config.stretch, self.config.smooth_animations);
                v.hud = Some(Instant::now())
            }
            Stretch(b) => {
                self.config.stretch = b;
                v.set_fit(true, b, self.config.smooth_animations);
                self.config.save()
            }
            Zoom(d) => v.zoom_step(d, self.config.smooth_animations, v.viewport * 0.5),
            Pan(x, y) => {
                v.fit = false;
                v.target = v.zoom;
                v.goal = v.pan + point(x, y);
                v.snap()
            }
            Reload => self.load_current(0, cx),
            Fullscreen | Overlay(_) => unreachable!(),
            Strip | AutoStrip | Toolbar | Info | MoveWindow => {
                let pref = match cmd {
                    Strip => &mut self.config.show_thumbnails,
                    AutoStrip => &mut self.config.auto_hide_thumbnails,
                    Toolbar => &mut self.config.show_toolbar,
                    Info => &mut self.config.show_info_bar,
                    _ => &mut self.config.fit_window,
                };
                *pref = !*pref;
                self.config.save()
            }
            Star => {
                if let Some(p) = v.current().cloned() {
                    self.star(p, cx)
                }
            }
            More => {
                if v.menu {
                    v.close_menu();
                } else {
                    v.menu = true;
                    v.menu_index = Some(0);
                    v.submenu_open = None;
                    v.submenu_index = None;
                    v.close_slideshow_popover();
                    self.overlay.popover = false;
                }
            }
            Settings(tab) => self.open_settings(tab, cx),
            Macros => {
                self.viewer.menu = false;
                self.settings.macro_open = !self.settings.macro_open;
            }
            ConfigEditor => {
                self.settings.config_draft = self.config.to_editor_text();
                self.open_settings(crate::ui::settings::TAB_ADVANCED, cx);
            }
            RevealConfig => {
                let _ = crate::platform::show_in_folder(&crate::config::AppConfig::config_path());
            }
            Help => {
                self.viewer.menu = false;
                self.settings.help_open = true;
            }
            About => {
                self.viewer.menu = false;
                self.settings.about_open = true;
            }
            Escape => {
                if self.config.exit_by_escape {
                    if self.can_leave() {
                        w.remove_window()
                    }
                } else if v.submenu_open.is_some() {
                    v.submenu_open = None;
                    v.submenu_index = None;
                } else if v.menu {
                    v.close_menu();
                } else if v.slideshow_popover {
                    v.close_slideshow_popover();
                } else if self.overlay.popover {
                    self.overlay.popover = false
                } else if self.config.show_info_bar {
                    self.config.show_info_bar = false
                } else {
                    let was_slideshow = v.slideshow;
                    if was_slideshow {
                        v.toggle_slideshow(
                            Some(false),
                            self.config.slideshow_mode,
                            self.config.slide_time_sec,
                            Instant::now(),
                        );
                    }
                    let exit_fs = w.is_fullscreen() || self.overlay.full;
                    self.viewer.slideshow_entered_fullscreen = false;
                    if exit_fs {
                        self.overlay_action(crate::overlay::Op::Full, w, cx)
                    } else if !was_slideshow {
                        w.minimize_window()
                    }
                }
            }
        }
        cx.notify()
    }
}
