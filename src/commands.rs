use crate::{app::Photos, keymap::KeyCombo, viewer::Surface};
use gpui::{point, Context, Window};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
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
            ("F5", ..) => Reload,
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
        let v = &mut self.viewer;
        v.last_action = Some(Instant::now());
        if !matches!(cmd, More | Escape) {
            v.menu = false
        }
        match cmd {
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
            Rotate(_) | Mirror(_) => {
                if !v.loading {
                    if let Some(data) = &mut v.image {
                        let src = data.active_image_mut();
                        *src = match cmd {
                            Rotate(true) => crate::image_ops::rotate_90_cw(src),
                            Rotate(false) => crate::image_ops::rotate_90_ccw(src),
                            Mirror(true) => image::imageops::flip_horizontal(src),
                            _ => image::imageops::flip_vertical(src),
                        };
                        let surface = Surface::make(src);
                        v.replace(surface);
                        v.dirty = true;
                        v.set_fit(true, self.config.stretch, false)
                    }
                }
            }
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
            Fullscreen => w.toggle_fullscreen(),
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
            More => v.menu = !v.menu,
            Escape => {
                if self.config.exit_by_escape {
                    w.remove_window()
                } else if v.menu {
                    v.menu = false
                } else if self.config.show_info_bar {
                    self.config.show_info_bar = false
                } else {
                    v.slideshow = false;
                    if w.is_fullscreen() {
                        w.toggle_fullscreen()
                    } else {
                        w.minimize_window()
                    }
                }
            }
        }
        cx.notify()
    }
}
