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
}
impl Command {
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
            v.menu = false
        }
        match cmd {
            Edit | File(_) => unreachable!(),
            Library => self.return_library(cx),
            Open => self.choose(false, cx),
            Step(d) => self.navigate(d, cx),
            Frame(d) => {
                if !v.loading {
                    v.frame(d)
                }
            }
            Slide(b) => {
                v.slideshow = b.unwrap_or(!v.slideshow);
                v.since = Some(Instant::now())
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
                v.menu = !v.menu;
                if v.menu {
                    self.overlay.popover = false
                }
            }
            Escape => {
                if self.config.exit_by_escape {
                    if self.can_leave() {
                        w.remove_window()
                    }
                } else if v.menu {
                    v.menu = false
                } else if self.overlay.popover {
                    self.overlay.popover = false
                } else if self.config.show_info_bar {
                    self.config.show_info_bar = false
                } else {
                    v.slideshow = false;
                    if w.is_fullscreen() || self.overlay.full {
                        self.overlay_action(crate::overlay::Op::Full, w, cx)
                    } else {
                        w.minimize_window()
                    }
                }
            }
        }
        cx.notify()
    }
}
