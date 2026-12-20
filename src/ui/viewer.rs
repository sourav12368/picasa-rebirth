use super::{
    controls::place_menu,
    library::{caption, icon},
    theme::Theme,
};
use crate::{
    app::{CloseMenu, Open as OpenAction, OpenSettings, Photos},
    commands::Command::{self, *},
    keymap::KeyCombo,
    overlay::{self, BackgroundModeTag, Op},
    viewer::{Pos, Surface},
};
use gpui::{prelude::*, *};
use std::time::{Duration, Instant};

fn pos(p: Point<Pixels>) -> Pos {
    point(p.x.into(), p.y.into())
}
fn row() -> Div {
    div().flex().items_center()
}
fn glass() -> Div {
    row()
        .bg(rgba(0x1c1c1ec7))
        .rounded_full()
        .border_1()
        .border_color(rgba(0xffffff24))
        .gap(px(2.))
}
fn draw(s: &Surface, z: f32, pan: Pos) -> impl IntoElement {
    let surface = s.clone();
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let size = surface.size * z;
            let c = bounds.center();
            let origin = point(c.x + px(pan.x - size.x / 2.), c.y + px(pan.y - size.y / 2.));
            let rect = Bounds::new(origin, gpui::size(px(size.x), px(size.y)));
            let _ = w.paint_image(bounds, rect, Corners::default(), surface.texture, 0, false);
        },
    )
    .absolute()
    .size_full()
}
fn action(name: &'static str, cmd: Command, cx: &Context<Photos>) -> Stateful<Div> {
    row()
        .id(name)
        .size(px(36.))
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(|h| h.bg(rgba(0xffffff25)))
        .on_click(cx.listener(move |s, _, w, cx| s.dispatch(cmd, w, cx)))
        .child(icon(
            name,
            18.,
            if name == "star-fill" {
                Theme::star()
            } else {
                rgb(0xffffff)
            },
        ))
}
fn overlay_chip(
    id: &'static str,
    label: String,
    active: bool,
    op: Op,
    cx: &Context<Photos>,
) -> Stateful<Div> {
    row()
        .id(id)
        .h(px(28.))
        .px(px(8.))
        .rounded_full()
        .cursor_pointer()
        .text_size(px(12.))
        .when(active, |d| {
            d.bg(rgba(0x64b5f633)).text_color(rgb(0x90caf9))
        })
        .when(!active, |d| {
            d.text_color(rgb(0xffffff)).hover(|h| h.bg(rgba(0xffffff25)))
        })
        .child(label)
        .on_click(cx.listener(move |s, _, w, cx| s.overlay_action(op, w, cx)))
}
#[derive(Clone, Copy)]
enum ViewerMenuAction {
    Cmd(Command),
    Minimize,
    ZoomWindow,
}

impl Photos {
    fn filmstrip_height(&self, win_h: f32) -> f32 {
        let edge = self.config.thumbnail_size.clamp(32., 256.);
        if !self.edit.open
            && self.config.show_thumbnails
            && !self.config.auto_hide_thumbnails
            && win_h > edge + 150.
        {
            edge + 24.
        } else {
            0.
        }
    }

    fn viewer_menu_items(&self, width: f32) -> Vec<(String, ViewerMenuAction)> {
        use ViewerMenuAction::*;
        let mut items: Vec<(String, ViewerMenuAction)> = [
            ("Edit".into(), Cmd(Edit)),
            ("Library".into(), Cmd(Library)),
            ("Open…".into(), Cmd(Command::Open)),
            ("Save    Ctrl+S".into(), Cmd(File(crate::files::Action::Save))),
            ("Save as…".into(), Cmd(File(crate::files::Action::SaveAs))),
            ("Files and tools…".into(), Cmd(File(crate::files::Action::Menu))),
            ("Previous".into(), Cmd(Step(-1))),
            ("Next".into(), Cmd(Step(1))),
            ("Slideshow".into(), Cmd(Slide(None))),
            ("Rotate left".into(), Cmd(Rotate(false))),
            ("Rotate right".into(), Cmd(Rotate(true))),
            ("Zoom out".into(), Cmd(Zoom(-0.1))),
            ("Zoom in".into(), Cmd(Zoom(0.1))),
            ("Fit / 100%".into(), Cmd(Fit)),
            ("Star".into(), Cmd(Star)),
            ("Info".into(), Cmd(Info)),
            (
                if self.config.show_thumbnails {
                    "[x] Show filmstrip    Ctrl+2"
                } else {
                    "Show filmstrip    Ctrl+2"
                }
                .into(),
                Cmd(Strip),
            ),
            (
                if self.config.always_on_top {
                    "[x] Always on top    F4"
                } else {
                    "Always on top    F4"
                }
                .into(),
                Cmd(Overlay(Op::Pin)),
            ),
            (
                if self.config.overlay_opacity < 0.99 {
                    "[x] Ghost overlay    Alt+G"
                } else {
                    "Ghost overlay 58%    Alt+G"
                }
                .into(),
                Cmd(Overlay(Op::Ghost)),
            ),
            ("Opacity slider…".into(), Cmd(Overlay(Op::Popover))),
            (
                if self.overlay.passthrough {
                    "[x] Hand over control    \\"
                } else {
                    "Hand over control    \\"
                }
                .into(),
                Cmd(Overlay(Op::Pass)),
            ),
            ("Black background    F6".into(), Cmd(Overlay(Op::Background(BackgroundModeTag::Black)))),
            ("White background    F7".into(), Cmd(Overlay(Op::Background(BackgroundModeTag::White)))),
            ("Transparent bg    F8".into(), Cmd(Overlay(Op::Background(BackgroundModeTag::Transparent)))),
            ("Dark theme    Ctrl+F6".into(), Cmd(Overlay(Op::Theme(crate::config::ThemeMode::Dark)))),
            ("Light theme    Ctrl+F7".into(), Cmd(Overlay(Op::Theme(crate::config::ThemeMode::Light)))),
            ("Mixed theme".into(), Cmd(Overlay(Op::Theme(crate::config::ThemeMode::Mixed)))),
            ("Cycle border    F12".into(), Cmd(Overlay(Op::Border))),
            ("Rounded corners".into(), Cmd(Overlay(Op::CornerRadius))),
            ("Move/zoom window    F3".into(), Cmd(MoveWindow)),
            ("Fullscreen    F11".into(), Cmd(Fullscreen)),
            ("Settings…    Ctrl+,".into(), Cmd(Settings(crate::ui::settings::TAB_GENERAL))),
            ("Shortcuts…    Ctrl+K".into(), Cmd(Settings(crate::ui::settings::TAB_SHORTCUTS))),
            ("Macros…    Ctrl+M".into(), Cmd(Macros)),
            ("Config editor…    Ctrl+T".into(), Cmd(ConfigEditor)),
            ("Help    F1".into(), Cmd(Command::Help)),
            ("About    Ctrl+F1".into(), Cmd(About)),
            ("Exit    Alt+F4".into(), Cmd(Overlay(Op::Close))),
        ]
        .into();
        if width < 180. {
            items.push(("Minimize".into(), Minimize));
            items.push(("Zoom".into(), ZoomWindow));
        }
        items
    }

    fn run_viewer_menu_action(
        &mut self,
        act: ViewerMenuAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.viewer.menu = false;
        self.viewer.menu_index = None;
        match act {
            ViewerMenuAction::Cmd(cmd) => self.dispatch(cmd, w, cx),
            ViewerMenuAction::Minimize => w.minimize_window(),
            ViewerMenuAction::ZoomWindow => w.zoom_window(),
        }
    }

    fn viewer_tick(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        let area = w.viewport_size();
        let win_w = f32::from(area.width);
        let win_h = f32::from(area.height);
        let strip_h = self.filmstrip_height(win_h);
        let viewport = point(
            (win_w - self.edit.panel_width(win_w)).max(1.),
            (win_h - strip_h).max(1.),
        );
        let v = &mut self.viewer;
        let dt = v
            .tick
            .replace(now)
            .map_or(0.016, |t| (now - t).as_secs_f32().min(0.05));
        if viewport != v.viewport {
            v.viewport = viewport;
            if v.fit {
                v.set_fit(true, self.config.stretch, false)
            }
        }
        let mut moving = v.advance_zoom(dt, self.config.smooth_animations && !self.screenshot);
        if let Some((_, t, ..)) = &v.previous {
            if t.elapsed().as_millis() >= 320 {
                v.retired.push(v.previous.take().unwrap().0)
            } else {
                moving = true
            }
        }
        if self.screenshot || !self.config.smooth_animations {
            v.strip_offset = v.strip_goal;
        } else if (v.strip_offset - v.strip_goal).abs() > 0.01 {
            v.strip_offset += (v.strip_goal - v.strip_offset) * (dt * 24.).min(1.);
            moving = true
        } else {
            v.strip_offset = v.strip_goal
        }
        if v.playing && !v.loading {
            if let Some(img) = &v.image {
                let delay = img.frames[img.current_frame].delay_ms.max(20);
                if v.frame_time
                    .is_some_and(|t| t.elapsed().as_millis() >= delay as u128)
                {
                    v.frame(1, &self.config.viewer_color)
                }
                moving = true;
            }
        }
        if v.slideshow && self.config.zoom_effect && !v.loading && v.surface.is_some() {
            v.fit = false;
            v.zoom *= 1.0008_f32.powf(dt * 60.);
            v.target = v.zoom;
            moving = true
        }
        if v.slideshow
            && !v.loading
            && v.since
                .is_some_and(|t| t.elapsed().as_secs_f32() >= self.config.slide_time_sec.max(0.05))
        {
            self.navigate(1, cx);
            return;
        }
        let idle = v.last_action.map_or(0., |t| t.elapsed().as_secs_f32());
        if moving {
            w.request_animation_frame()
        } else if !v.wake_pending && !self.screenshot && (v.slideshow || idle < 2.8) {
            v.wake_pending = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                this.update(cx, |s, cx| {
                    s.viewer.wake_pending = false;
                    if s.viewer.active {
                        cx.notify()
                    }
                })
                .ok();
            })
            .detach()
        }
    }
    pub(super) fn viewer_screen(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.library.release(w);
        self.viewer_tick(w, cx);
        let t = Theme::new(true);
        let win_size = w.viewport_size();
        let win_w = f32::from(win_size.width);
        let win_h = f32::from(win_size.height);
        let v = &self.viewer;
        let (width, height) = (v.viewport.x, v.viewport.y);
        let mut base = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .track_focus(&self.focus)
            .font_family(Theme::font())
            .text_size(px(14.))
            .text_color(rgb(0xffffff))
            .bg(overlay::clear_color(&self.config))
            .on_action(cx.listener(|s, _: &CloseMenu, w, cx| s.dispatch(Escape, w, cx)))
            .on_action(cx.listener(|s, _: &OpenAction, w, cx| s.dispatch(Command::Open, w, cx)))
            .on_action(cx.listener(|s, _: &OpenSettings, w, cx| {
                s.dispatch(Settings(crate::ui::settings::TAB_GENERAL), w, cx)
            }))
            .on_drop(cx.listener(|s, e: &ExternalPaths, _, cx| s.import(e.paths().to_vec(), cx)))
            .on_modifiers_changed(cx.listener(|s, e: &ModifiersChangedEvent, _, _| {
                if !e.modifiers.alt && s.edit.free_base.take().is_some() {
                    s.edit.angle = 0.
                }
            }))
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                if s.viewer.menu {
                    let items = s.viewer_menu_items(f32::from(w.viewport_size().width));
                    let len = items.len();
                    if len > 0 {
                        match e.keystroke.key.as_str() {
                            "down" => {
                                let next = s.viewer.menu_index.map_or(0, |i| (i + 1) % len);
                                s.viewer.menu_index = Some(next);
                                cx.stop_propagation();
                                cx.notify();
                                return;
                            }
                            "up" => {
                                let prev = s
                                    .viewer
                                    .menu_index
                                    .map_or(len - 1, |i| (i + len - 1) % len);
                                s.viewer.menu_index = Some(prev);
                                cx.stop_propagation();
                                cx.notify();
                                return;
                            }
                            "home" => {
                                s.viewer.menu_index = Some(0);
                                cx.stop_propagation();
                                cx.notify();
                                return;
                            }
                            "end" => {
                                s.viewer.menu_index = Some(len - 1);
                                cx.stop_propagation();
                                cx.notify();
                                return;
                            }
                            "enter" | "space" => {
                                let idx = s.viewer.menu_index.unwrap_or(0).min(len - 1);
                                let act = items[idx].1;
                                s.run_viewer_menu_action(act, w, cx);
                                cx.stop_propagation();
                                return;
                            }
                            "escape" => {
                                s.viewer.menu = false;
                                s.viewer.menu_index = None;
                                cx.stop_propagation();
                                cx.notify();
                                return;
                            }
                            _ => {}
                        }
                    }
                }
                let raw = KeyCombo::from_gpui(&e.keystroke);
                let key = s.keymap.remap(&raw);
                if s.edit_key(&key, e) {
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if let Some(cmd) = Command::from_key(&key) {
                    if !e.is_held || matches!(cmd, Pan(..) | Zoom(..) | Step(..)) {
                        if let Step(_) = cmd {
                            if e.is_held
                                && s.viewer.last_step.is_some_and(|t| {
                                    t.elapsed().as_secs_f32()
                                        < 1. / s.config.max_step_hz.max(1) as f32
                                })
                            {
                                return;
                            }
                            s.viewer.last_step = Some(Instant::now());
                        }
                        if s.macros.recording && !matches!(cmd, Macros) {
                            s.macros.steps.push(crate::macro_script::MacroStep::Key(key.clone()));
                        }
                        s.dispatch(cmd, w, cx);
                        cx.stop_propagation()
                    }
                }
            }))
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, w, cx| {
                let p = pos(e.position);
                if s.overlay.opacity_drag {
                    if e.dragging() {
                        let (x, tw) = s.overlay.slider_bounds.get();
                        if tw > 0. {
                            let ratio = ((p.x - x) / tw).clamp(0., 1.);
                            s.overlay_action(Op::OpacitySet(0.10 + ratio * 0.90), w, cx);
                        }
                    } else {
                        s.overlay.opacity_drag = false;
                        cx.notify();
                    }
                    return;
                }
                if s.edit_move(p, e, cx) {
                    return;
                }
                let v = &mut s.viewer;
                v.last_action = Some(Instant::now());
                let win_h = f32::from(w.viewport_size().height);
                v.hover = p.y > win_h - s.config.thumbnail_size - 30.;
                s.overlay.top_hover = p.y <= if s.config.show_toolbar { 58. } else { 26. };
                v.edge = if p.x < 70. {
                    -1
                } else if p.x > v.viewport.x - 70. {
                    1
                } else {
                    0
                };
                if e.dragging() {
                    if let Some((start, pan)) = v.drag {
                        v.fit = false;
                        v.goal = pan + p - start;
                        v.target = v.zoom;
                        v.snap()
                    }
                    if let Some((start, _)) = v.zoom_box {
                        v.zoom_box = Some((start, p))
                    }
                } else {
                    v.drag = None;
                    v.zoom_box = None
                }
                cx.notify()
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    if s.overlay.opacity_drag {
                        s.overlay.opacity_drag = false;
                        cx.notify();
                    }
                }),
            );
        let mut photo = div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(width))
            .h(px(height))
            .overflow_hidden()
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                let (delta, step) = match e.delta {
                    ScrollDelta::Lines(p) => (p.y * 0.1, p.y * 20.),
                    ScrollDelta::Pixels(p) => (f32::from(p.y) / 2400., p.y.into()),
                };
                if s.brush_scroll(step, e.modifiers) {
                    cx.notify();
                    return;
                }
                if s.config.wheel_step && !e.modifiers.control {
                    if step.abs() > 1. {
                        s.navigate(if step > 0. { -1 } else { 1 }, cx)
                    }
                } else {
                    let d = delta.clamp(-0.08, 0.08) * if e.modifiers.alt { 0.01 } else { 1. };
                    s.viewer
                        .zoom_step(d, s.config.smooth_animations, pos(e.position));
                    s.viewer.last_action = Some(Instant::now());
                    cx.notify()
                }
            }))
            .on_pinch(cx.listener(|s, e: &PinchEvent, _, cx| {
                s.viewer
                    .zoom_around((1. + e.delta).clamp(0.9, 1.12), pos(e.position));
                s.viewer.last_action = Some(Instant::now());
                cx.notify()
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, w, cx| {
                    if s.edit_press(pos(e.position), e.modifiers) {
                        cx.notify();
                        return;
                    }
                    if s.viewer.menu || s.overlay.popover {
                        s.viewer.menu = false;
                        s.overlay.popover = false;
                        cx.notify();
                        return;
                    }
                    if e.click_count == 2 {
                        s.dispatch(Fit, w, cx)
                    } else if s.config.fit_window ^ e.modifiers.shift {
                        w.start_window_move()
                    } else {
                        s.viewer.drag = Some((pos(e.position), s.viewer.pan))
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.viewer.drag = None;
                    s.overlay.opacity_drag = false;
                    s.edit_end();
                    cx.notify()
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|s, e: &MouseDownEvent, _, _| s.edit.right = Some(pos(e.position))),
            )
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|s, e: &MouseUpEvent, _, cx| {
                    if let Some(a) = s.edit.right.take() {
                        let b = pos(e.position);
                        if (a.x - b.x).hypot(a.y - b.y) > 6. {
                            s.set_selection(a, b);
                            cx.notify()
                        } else {
                            s.viewer.menu = true;
                            s.viewer.menu_pos = Some(a);
                            s.viewer.menu_index = Some(0);
                            s.overlay.popover = false;
                            cx.notify()
                        }
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    s.viewer.zoom_box = Some((pos(e.position), pos(e.position)));
                    cx.notify()
                }),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|s, e: &MouseUpEvent, w, cx| {
                    let v = &mut s.viewer;
                    if let Some((a, _)) = v.zoom_box.take() {
                        let b = pos(e.position);
                        let d = b - a;
                        if d.x.abs() > 20. && d.y.abs() > 20. {
                            let factor = (v.viewport.x / d.x.abs()).min(v.viewport.y / d.y.abs());
                            v.zoom_around(factor, (a + b) * 0.5);
                            v.goal = v.goal + (v.viewport - a - b) * 0.5;
                            v.omega = 10.5;
                            cx.notify()
                        } else {
                            s.dispatch(Fit, w, cx)
                        }
                    }
                }),
            );
        let mut offset = 0.;
        let mut scale = 1.;
        let mut alpha = 1.;
        if let Some((surface, start, zoom, pan, direction)) = &v.previous {
            let t = (start.elapsed().as_secs_f64() / 0.32).min(1.);
            let progress = crate::effects::picasa_ease_exp(t) as f32;
            let dist = (width * 0.18).clamp(80., 260.) * direction;
            alpha = crate::effects::picasa_smoothstep(t) as f32;
            offset = dist * (1. - progress);
            scale = 0.96 + 0.04 * progress;
            photo = photo.child(div().absolute().size_full().opacity(1. - alpha).child(draw(
                surface,
                *zoom * (1. - 0.04 * progress),
                *pan - point(dist * progress, 0.),
            )));
        }
        if let Some(surface) = &v.surface {
            let img_alpha = alpha * overlay::image_alpha(&self.config);
            photo = photo.child(div().absolute().size_full().opacity(img_alpha).child(draw(
                surface,
                v.zoom * scale,
                v.pan + point(offset, 0.),
            )))
        }
        if let Some((a, b)) = v.zoom_box {
            photo = photo.child(
                div()
                    .absolute()
                    .left(px(a.x.min(b.x)))
                    .top(px(a.y.min(b.y)))
                    .w(px((a.x - b.x).abs()))
                    .h(px((a.y - b.y).abs()))
                    .border(px(1.5))
                    .border_color(rgba(0xbf00ffa2)),
            )
        }
        base = base.child(self.edit_overlay(photo, cx));
        if v.loading || v.error.is_some() || v.hud.is_some_and(|t| t.elapsed().as_millis() < 900) {
            let msg = v.error.clone().unwrap_or_else(|| {
                if v.loading {
                    "Loading…".into()
                } else {
                    format!("{:.0}%", v.zoom * 100.)
                }
            });
            base = base.child(
                row()
                    .absolute()
                    .top(px(height * 0.48))
                    .w_full()
                    .justify_center()
                    .px_4()
                    .child(
                        glass()
                            .max_w(px((width - 32.).max(80.)))
                            .px_3()
                            .py_1()
                            .overflow_hidden()
                            .child(msg),
                    ),
            )
        }
        let idle = v.last_action.map_or(0., |t| t.elapsed().as_secs_f32());
        let is_full = self.overlay.full || w.is_fullscreen();
        let shown = self.edit.open
            || self.screenshot
            || idle < 2.5
            || v.menu
            || v.hover
            || self.overlay.popover
            || self.overlay.opacity_drag
            || v.error.is_some();
        let top_shown = overlay::bar_shown(&self.config, is_full, self.overlay.top_hover, shown);
        let pct = (self.config.overlay_opacity.clamp(0.10, 1.0) * 100.).round() as u32;
        let name = v
            .current()
            .and_then(|p| p.file_name())
            .unwrap_or_default()
            .to_string_lossy();
        let title = format!(
            "{}{}    {} / {}",
            name,
            if v.dirty { " *" } else { "" },
            v.ring.current() + 1,
            v.files.len()
        );
        if top_shown {
            let mut bar = row()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .h(px(48.))
                .px(px(10.))
                .gap_2()
                .when(cfg!(target_os = "macos"), |d| d.pl(px(78.)))
                .child(
                    glass()
                        .id("library")
                        .cursor_pointer()
                        .px(px(10.))
                        .h(px(32.))
                        .child(icon("caret-left", 16., rgb(0xffffff)))
                        .when(width >= 260., |d| d.child("Library"))
                        .on_click(cx.listener(|s, _, w, cx| s.dispatch(Library, w, cx))),
                )
                .child(
                    row()
                        .flex_1()
                        .h_full()
                        .window_control_area(WindowControlArea::Drag)
                        .on_mouse_down(MouseButton::Left, |_, w, _| {
                            if !cfg!(windows) {
                                w.start_window_move()
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|s, e: &MouseDownEvent, _, cx| {
                                s.viewer.menu = true;
                                s.viewer.menu_pos = Some(pos(e.position));
                                s.viewer.menu_index = Some(0);
                                s.overlay.popover = false;
                                cx.stop_propagation();
                                cx.notify();
                            }),
                        )
                        .when(width > 580., |d| {
                            d.child(glass().px_3().py_1().overflow_hidden().child(title))
                        }),
                );
            if width >= 300. && !self.edit.open {
                let mut group = glass().h(px(36.)).px(px(4.));
                group = group
                    .child(overlay_chip(
                        "ov-pin",
                        if self.config.always_on_top {
                            "Pinned".into()
                        } else {
                            "Pin".into()
                        },
                        self.config.always_on_top,
                        Op::Pin,
                        cx,
                    ))
                    .child(overlay_chip(
                        "ov-ghost",
                        "Ghost".into(),
                        self.config.overlay_opacity < 0.99,
                        Op::Ghost,
                        cx,
                    ))
                    .child(overlay_chip(
                        "ov-pass",
                        "Pass".into(),
                        self.overlay.passthrough,
                        Op::Pass,
                        cx,
                    ))
                    .child(overlay_chip(
                        "ov-opacity",
                        format!("{pct}%"),
                        self.overlay.popover,
                        Op::Popover,
                        cx,
                    ));
                bar = bar.child(group);
            }
            if !self.edit.open && !cfg!(target_os = "macos") && !is_full && !self.overlay.system {
                let mut caps = glass();
                if width >= 180. {
                    caps = caps
                        .child(caption("minus", WindowControlArea::Min, t))
                        .child(caption(
                            if w.is_maximized() {
                                "copy-simple"
                            } else {
                                "square"
                            },
                            WindowControlArea::Max,
                            t,
                        ));
                }
                caps = caps.child(caption("x", WindowControlArea::Close, t));
                bar = bar.child(caps);
            }
            base = base.child(bar);
        }
        if shown && !self.edit.open && (!self.config.auto_hide_prev_next || v.edge != 0) {
            for dir in [-1, 1] {
                if !self.config.auto_hide_prev_next || v.edge == dir {
                    base = base.child(
                        glass()
                            .absolute()
                            .top(px(win_h * 0.5 - 19.))
                            .when(dir < 0, |d| d.left(px(12.)))
                            .when(dir > 0, |d| d.right(px(12.)))
                            .child(action(
                                if dir < 0 { "caret-left" } else { "caret-right" },
                                Step(dir as isize),
                                cx,
                            )),
                    )
                }
            }
        }
        if self.overlay.popover && !self.edit.open {
            let ratio = ((self.config.overlay_opacity - 0.10) / 0.90).clamp(0., 1.);
            let track_w = 196.0_f32;
            let slider_bounds = self.overlay.slider_bounds.clone();
            let track = div()
                .relative()
                .id("ov-slider")
                .w(px(track_w))
                .h(px(24.))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, e: &MouseDownEvent, w, cx| {
                        s.overlay.opacity_drag = true;
                        let (x, tw) = s.overlay.slider_bounds.get();
                        if tw > 0. {
                            let t = ((f32::from(e.position.x) - x) / tw).clamp(0., 1.);
                            s.overlay_action(Op::OpacitySet(0.10 + t * 0.90), w, cx);
                        }
                        cx.stop_propagation();
                    }),
                )
                .child(
                    canvas(
                        move |bounds, _, _| {
                            slider_bounds.set((
                                f32::from(bounds.origin.x),
                                f32::from(bounds.size.width),
                            ));
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(10.))
                        .left_0()
                        .w_full()
                        .h(px(4.))
                        .rounded_full()
                        .bg(rgba(0xffffff29)),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(10.))
                        .left_0()
                        .w(px(track_w * ratio))
                        .h(px(4.))
                        .rounded_full()
                        .bg(Theme::accent()),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(4.))
                        .left(px((track_w * ratio - 8.).clamp(0., track_w - 16.)))
                        .size(px(16.))
                        .rounded_full()
                        .bg(rgb(0xffffff))
                        .shadow_sm(),
                );
            let mut presets = row().gap(px(4.));
            for p in [25u32, 45, 65, 85, 100] {
                presets = presets.child(overlay_chip(
                    match p {
                        25 => "ov-25",
                        45 => "ov-45",
                        65 => "ov-65",
                        85 => "ov-85",
                        _ => "ov-100",
                    },
                    format!("{p}"),
                    pct == p,
                    Op::OpacitySet(p as f32 / 100.),
                    cx,
                ));
            }
            base = base.child(
                div()
                    .absolute()
                    .top(px(52.))
                    .right(px(10.))
                    .w(px(222.))
                    .p(px(12.))
                    .rounded(px(10.))
                    .bg(rgba(0x1c1c1ef5))
                    .border_1()
                    .border_color(rgba(0xffffff24))
                    .shadow_lg()
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        row()
                            .justify_between()
                            .text_size(px(12.))
                            .child("Opacity")
                            .child(format!("{pct}%")),
                    )
                    .child(track)
                    .child(presets),
            );
        }
        if self.config.show_info_bar {
            if let Some(surface) = &v.surface {
                base = base.child(
                    glass()
                        .absolute()
                        .top(px(58.))
                        .left(px(14.))
                        .px_3()
                        .py_1()
                        .child(format!(
                            "{} × {}    {:.0}%",
                            surface.size.x,
                            surface.size.y,
                            v.zoom * 100.
                        )),
                )
            }
        }
        let edge = self.config.thumbnail_size.clamp(32., 256.);
        let strip = !self.edit.open
            && self.config.show_thumbnails
            && (!self.config.auto_hide_thumbnails || shown)
            && win_h > edge + 150.;
        let bottom = 16. + if strip { edge + 24. } else { 0. };
        if shown && !self.edit.open {
            let mut pill = glass().h(px(44.)).px(px(8.)).shadow_lg();
            if width >= 146. {
                pill = pill.child(action("caret-left", Step(-1), cx)).child(action(
                    "caret-right",
                    Step(1),
                    cx,
                ))
            }
            if width >= 548. {
                let starred = v.current().is_some_and(|p| self.config.stars.contains(p));
                let strip_on = self.config.show_thumbnails;
                pill = pill
                    .child(action(
                        if v.slideshow { "pause" } else { "play" },
                        Slide(None),
                        cx,
                    ))
                    .child(action("arrow-counter-clockwise", Rotate(false), cx))
                    .child(action("arrow-clockwise", Rotate(true), cx))
                    .child(action("magnifying-glass-minus", Zoom(-0.1), cx))
                    .child(
                        row()
                            .id("fit")
                            .w(px(48.))
                            .justify_center()
                            .cursor_pointer()
                            .child(if v.fit {
                                "Fit".to_string()
                            } else {
                                format!("{:.0}%", v.zoom * 100.)
                            })
                            .on_click(cx.listener(|s, _, w, cx| s.dispatch(Fit, w, cx))),
                    )
                    .child(action("magnifying-glass-plus", Zoom(0.1), cx))
                    .child(action(if starred { "star-fill" } else { "star" }, Star, cx))
                    .child(action("info", Info, cx))
                    .child(
                        row()
                            .id("toggle-strip")
                            .size(px(36.))
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .when(strip_on, |d| d.bg(rgba(0x64b5f633)))
                            .when(!strip_on, |d| d.hover(|h| h.bg(rgba(0xffffff25))))
                            .on_click(cx.listener(|s, _, w, cx| s.dispatch(Strip, w, cx)))
                            .child(icon(
                                if strip_on { "images-fill" } else { "images" },
                                18.,
                                if strip_on {
                                    rgb(0x90caf9)
                                } else {
                                    rgb(0xffffff)
                                },
                            )),
                    )
                    .child(action("sliders-horizontal", Edit, cx));
            }
            pill = pill.child(
                row()
                    .id("dots-three")
                    .size(px(36.))
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|h| h.bg(rgba(0xffffff25)))
                    .on_click(cx.listener(|s, e: &gpui::ClickEvent, _, cx| {
                        if s.viewer.menu {
                            s.viewer.menu = false;
                            s.viewer.menu_index = None;
                        } else {
                            s.viewer.menu = true;
                            s.viewer.menu_pos = Some(pos(e.position()));
                            s.viewer.menu_index = Some(0);
                            s.overlay.popover = false;
                        }
                        cx.notify();
                    }))
                    .child(icon("dots-three", 18., rgb(0xffffff))),
            );
            base = base.child(
                row()
                    .absolute()
                    .bottom(px(bottom))
                    .w_full()
                    .justify_center()
                    .child(pill),
            )
        }
        if v.menu {
            let items = self.viewer_menu_items(win_w);
            let menu_w = (win_w - 16.).clamp(120., 250.);
            let menu_max_h = (win_h - 16.).max(60.);
            let est_h = (items.len() as f32 * 28. + 12.).min(menu_max_h);
            let pointer = v
                .menu_pos
                .unwrap_or_else(|| point((win_w - menu_w) * 0.5, (win_h - bottom - 46. - est_h).max(8.)));
            let origin = place_menu(pointer, point(menu_w, est_h), point(win_w, win_h), 8.);
            let mut menu = div()
                .id("viewer-menu")
                .w(px(menu_w))
                .max_h(px(menu_max_h))
                .overflow_y_scroll()
                .bg(t.raised)
                .border_1()
                .border_color(t.separator)
                .shadow_lg()
                .rounded(px(12.))
                .p(px(6.))
                .flex()
                .flex_col()
                .gap(px(1.))
                .occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                    s.viewer.menu = false;
                    s.viewer.menu_index = None;
                    cx.notify();
                }));
            for (i, (label, act)) in items.into_iter().enumerate() {
                let selected = v.menu_index == Some(i);
                menu = menu.child(
                    row()
                        .id(("viewer-menu-item", i))
                        .w_full()
                        .cursor_pointer()
                        .rounded(px(6.))
                        .text_size(px(13.))
                        .when(selected, |d| d.bg(t.tint))
                        .when(!selected, |d| d.hover(move |h| h.bg(t.hover)))
                        .px(px(10.))
                        .h(px(28.))
                        .child(label)
                        .on_click(cx.listener(move |s, _, w, cx| {
                            s.run_viewer_menu_action(act, w, cx);
                        })),
                )
            }
            base = base.child(
                deferred(
                    anchored()
                        .position(point(px(origin.x), px(origin.y)))
                        .anchor(Anchor::TopLeft)
                        .snap_to_window_with_margin(px(8.))
                        .child(menu),
                )
                .priority(2),
            )
        }
        if strip {
            let mut film = row()
                .absolute()
                .bottom_0()
                .w_full()
                .h(px(edge + 24.))
                .overflow_hidden()
                .bg(rgba(0x1c1c1ec7))
                .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                    let d = e.delta.pixel_delta(px(32.));
                    s.viewer.strip_goal = (s.viewer.strip_goal
                        - f32::from(d.x + d.y) / (s.config.thumbnail_size + 6.))
                        .clamp(0., s.viewer.files.len().saturating_sub(1) as f32);
                    cx.notify()
                }));
            let center = v.strip_offset;
            let current = v.ring.current();
            let range = (width / (edge + 6.) * 0.5).ceil() as usize + 1;
            for i in (center as usize).saturating_sub(range)
                ..(center as usize + range + 1).min(self.viewer.files.len())
            {
                let p = self.viewer.files[i].clone();
                let next = self.library.by_path.len();
                self.library.by_path.entry(p.clone()).or_insert(next);
                let thumb = self.thumbnail(&p, t, cx);
                film = film.child(
                    div()
                        .absolute()
                        .id(("frame", i))
                        .top(px(12.))
                        .left(px((width - edge) * 0.5 + (i as f32 - center) * (edge + 6.)))
                        .size(px(edge))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .when(i == current, |d| d.border_2().border_color(t.label))
                        .when(i != current, |d| d.opacity(0.75).hover(|h| h.opacity(1.)))
                        .child(thumb)
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if !s.can_leave() {
                                return;
                            }
                            let d = i as isize - s.viewer.ring.current() as isize;
                            s.viewer.ring.set_current(i);
                            s.load_current(d, cx)
                        })),
                )
            }
            base = base.child(film)
        }
        if self.edit.open {
            base = base.child(self.edit_panel(w, cx));
            if !cfg!(target_os = "macos") && !is_full && !self.overlay.system {
                let mut caps = row().absolute().top_0().right_0().h(px(32.)).bg(rgba(0x1c1c1ef5));
                if width >= 180. {
                    caps = caps
                        .child(caption("minus", WindowControlArea::Min, t))
                        .child(caption(
                            if w.is_maximized() {
                                "copy-simple"
                            } else {
                                "square"
                            },
                            WindowControlArea::Max,
                            t,
                        ));
                }
                caps = caps.child(caption("x", WindowControlArea::Close, t));
                base = base.child(caps);
            }
        }
        base
    }
}
