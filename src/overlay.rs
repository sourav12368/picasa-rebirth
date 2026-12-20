use crate::{
    app::Photos,
    config::{AppConfig, BackgroundMode, BorderStyle, ThemeMode},
    image_ops::image_has_transparency,
    keymap::KeyCombo,
    platform,
};
use gpui::{rgba, Context, Rgba, Window, WindowBounds};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Pin,
    Ghost,
    Pass,
    OpacityDelta(f32),
    OpacitySet(f32),
    Background(BackgroundModeTag),
    BgAndTheme(BackgroundModeTag, ThemeMode),
    Theme(ThemeMode),
    Border,
    CornerRadius,
    Full,
    Popover,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackgroundModeTag {
    Black,
    White,
    Transparent,
}

impl BackgroundModeTag {
    pub fn into_mode(self) -> BackgroundMode {
        match self {
            Self::Black => BackgroundMode::Black,
            Self::White => BackgroundMode::White,
            Self::Transparent => BackgroundMode::Transparent,
        }
    }
}

impl Op {
    pub fn key(k: &KeyCombo) -> Option<Self> {
        use BackgroundModeTag::*;
        use Op::*;
        Some(match (k.key.as_str(), k.ctrl, k.alt, k.shift) {
            ("F4", false, false, false) => Pin,
            ("F4", false, true, false) => Close,
            ("G", false, true, false) => Ghost,
            ("Backslash", false, false, false) => Pass,
            ("Up", false, true, false) => OpacityDelta(0.05),
            ("Down", false, true, false) => OpacityDelta(-0.05),
            ("F6", false, false, false) => Background(Black),
            ("F6", true, false, false) => BgAndTheme(Black, ThemeMode::Dark),
            ("F7", false, false, false) => Background(White),
            ("F7", true, false, false) => BgAndTheme(White, ThemeMode::Light),
            ("F8", false, false, false) => Background(Transparent),
            ("F12", false, false, false) => Border,
            ("F11", false, false, false) => Full,
            _ => return None,
        })
    }
}

pub struct Overlay {
    pub full: bool,
    pub overlay_full: bool,
    pub system: bool,
    pub passthrough: bool,
    pub popover: bool,
    pub promote: u8,
    pub bounds_dirty: bool,
    pub last_promote: Option<Instant>,
    pub poll_pending: bool,
    pub top_hover: bool,
    pub saved_normal: Option<([f32; 2], [f32; 2])>,
    pub last_state: Option<(bool, bool, bool, u8)>,
    pub opacity_drag: bool,
    pub slider_bounds: std::cell::Cell<(f32, f32)>,
}

impl Overlay {
    pub fn new(config: &AppConfig) -> Self {
        let full = native_start(config);
        let system = config.border_style == BorderStyle::SystemDefault && !full;
        Self {
            full,
            overlay_full: false,
            system,
            passthrough: false,
            popover: false,
            promote: if config.always_on_top { 4 } else { 0 },
            bounds_dirty: false,
            last_promote: None,
            poll_pending: false,
            top_hover: false,
            saved_normal: None,
            last_state: None,
            opacity_drag: false,
            slider_bounds: std::cell::Cell::new((0., 0.)),
        }
    }

    pub fn native_fullscreen_active(&self) -> bool {
        self.full && !self.overlay_full
    }
}

pub fn is_transparent(config: &AppConfig) -> bool {
    config.background.is_transparent() || config.overlay_opacity < 0.99
}

pub fn native_start(config: &AppConfig) -> bool {
    config.remember_fullscreen
        && config.was_fullscreen
        && !config.always_on_top
        && !is_transparent(config)
}

/// Apply opacity once: to NSWindow on macOS, to the rendered image elsewhere.
pub fn image_alpha(config: &AppConfig) -> f32 {
    if cfg!(target_os = "macos") {
        1.0
    } else {
        config.overlay_opacity.clamp(0.10, 1.0)
    }
}

pub fn clear_color(config: &AppConfig) -> Rgba {
    if is_transparent(config) {
        rgba(0x00000000)
    } else {
        rgba(u32::from_be_bytes(config.background.to_rgba()))
    }
}

pub fn border_visible(config: &AppConfig, full: bool, bar_shown: bool) -> bool {
    if full {
        return false;
    }
    match config.border_style {
        BorderStyle::SystemDefault => false,
        BorderStyle::AutoHide => bar_shown,
        BorderStyle::SolidWindow | BorderStyle::Minimal => true,
    }
}

pub fn border_width_for(config: &AppConfig) -> f32 {
    match config.border_style {
        BorderStyle::SolidWindow => (config.border_width + 1.5).clamp(2.5, 8.0),
        _ => config.border_width.clamp(1.0, 6.0),
    }
}

pub fn border_color_for(config: &AppConfig) -> Rgba {
    let mut c = config.border_color;
    // Lift legacy near-black border (#272727) so it remains legible on dark glass.
    if c[0] == 0x27 && c[1] == 0x27 && c[2] == 0x27 {
        c = [0x4a, 0x50, 0x5c, 0xff];
    }
    let scale = 0.72 + 0.28 * config.bar_opacity.clamp(0.30, 1.0);
    c[3] = ((c[3] as f32) * scale).round().clamp(120., 255.) as u8;
    rgba(u32::from_be_bytes(c))
}

pub fn bar_shown(config: &AppConfig, full: bool, top_hover: bool, chrome_idle_visible: bool) -> bool {
    if full {
        return top_hover;
    }
    match config.border_style {
        BorderStyle::SolidWindow | BorderStyle::SystemDefault => false,
        BorderStyle::AutoHide => top_hover,
        BorderStyle::Minimal => chrome_idle_visible || top_hover,
    }
}

impl Photos {
    pub fn apply_screenshot_overlay_env(&mut self) {
        if !self.screenshot {
            return;
        }
        if let Ok(v) = std::env::var("PICASA_OVERLAY_OPACITY") {
            if let Ok(pct) = v.parse::<f32>() {
                let alpha = (pct / 100.).clamp(0.10, 1.0);
                self.config.overlay_opacity = alpha;
                if alpha < 0.99 {
                    self.config.background = BackgroundMode::Transparent;
                }
            }
        }
        if let Ok(style) = std::env::var("PICASA_BORDER_STYLE") {
            self.config.border_style = match style.as_str() {
                "solid" => BorderStyle::SolidWindow,
                "minimal" => BorderStyle::Minimal,
                "autohide" => BorderStyle::AutoHide,
                "system" => BorderStyle::SystemDefault,
                _ => self.config.border_style,
            };
        }
        if let Ok(bg) = std::env::var("PICASA_BG") {
            self.config.background = match bg.as_str() {
                "white" => BackgroundMode::White,
                "transparent" => BackgroundMode::Transparent,
                "black" => BackgroundMode::Black,
                _ => self.config.background.clone(),
            };
        }
        if std::env::var_os("PICASA_OVERLAY_POPOVER").is_some() {
            self.overlay.popover = true;
        }
        if std::env::var_os("PICASA_OVERLAY_MENU").is_some() {
            self.viewer.menu = true;
        }
        if std::env::var_os("PICASA_OVERLAY_PIN").is_some() {
            self.config.always_on_top = true;
        }
    }

    fn exit_native_to_overlay(&mut self, w: &mut Window) {
        if self.overlay.native_fullscreen_active() {
            if w.is_fullscreen() {
                w.toggle_fullscreen();
            }
            self.overlay.overlay_full = true;
            self.overlay.bounds_dirty = true;
        }
    }

    pub fn overlay_action(&mut self, op: Op, w: &mut Window, cx: &mut Context<Self>) {
        match op {
            Op::Pin => {
                let next = !self.config.always_on_top;
                self.config.always_on_top = next;
                if next {
                    self.exit_native_to_overlay(w);
                }
                self.overlay.promote = 4;
                self.config.save();
                if platform::is_wayland() {
                    self.toast(
                        "Always on top is not supported by Wayland compositors",
                        cx,
                    );
                } else {
                    self.toast(
                        if next {
                            "Always on top enabled (F4)"
                        } else {
                            "Always on top disabled"
                        },
                        cx,
                    );
                }
            }
            Op::Ghost => {
                if self.config.overlay_opacity < 0.95 {
                    self.set_opacity(1.0, w);
                    self.toast("Solid overlay (100% opacity)", cx);
                } else {
                    self.set_opacity(0.58, w);
                    if !self.config.always_on_top {
                        self.config.always_on_top = true;
                        self.exit_native_to_overlay(w);
                        self.config.save();
                    }
                    self.toast("Ghost overlay (58% opacity + Always on top)", cx);
                }
            }
            Op::OpacityDelta(d) => {
                let next = self.config.overlay_opacity + d;
                self.set_opacity(next, w);
                self.toast(
                    format!("Overlay opacity: {:.0}%", self.config.overlay_opacity * 100.),
                    cx,
                );
            }
            Op::OpacitySet(val) => {
                self.set_opacity(val, w);
            }
            Op::Background(tag) => {
                self.set_background(tag.into_mode(), w, cx);
            }
            Op::BgAndTheme(tag, mode) => {
                self.config.apply_theme_mode(mode);
                self.set_background(tag.into_mode(), w, cx);
            }
            Op::Theme(mode) => {
                self.config.apply_theme_mode(mode);
                self.config.save();
                cx.notify();
            }
            Op::Border => {
                let prev_sys = self.config.border_style == BorderStyle::SystemDefault;
                self.config.border_style = self.config.border_style.next();
                let next_sys = self.config.border_style == BorderStyle::SystemDefault;
                self.overlay.promote = 3;
                self.config.save();
                let note = if prev_sys != next_sys {
                    format!(
                        "Border style: {} (reopen to switch OS frame)",
                        self.config.border_style.label()
                    )
                } else {
                    format!("Border style: {}", self.config.border_style.label())
                };
                self.toast(note, cx);
            }
            Op::CornerRadius => {
                self.config.corner_radius = if self.config.corner_radius == 0 { 8 } else { 0 };
                self.config.save();
                self.toast(
                    format!("Corner radius: {} px", self.config.corner_radius),
                    cx,
                );
            }
            Op::Full => {
                self.toggle_fullscreen(w, cx);
            }
            Op::Pass => {
                self.toggle_passthrough(w, cx);
            }
            Op::Popover => {
                self.overlay.popover = !self.overlay.popover;
                self.viewer.menu = false;
                self.menu = None;
            }
            Op::Close => {
                if self.can_leave() {
                    w.remove_window();
                }
            }
        }
        cx.notify();
    }

    fn set_opacity(&mut self, value: f32, w: &mut Window) {
        let clamped = value.clamp(0.10, 1.0);
        self.config.overlay_opacity = clamped;
        if clamped < 0.99 {
            self.config.background = BackgroundMode::Transparent;
            self.exit_native_to_overlay(w);
        }
        self.overlay.promote = 4;
        self.config.save();
    }

    fn set_background(&mut self, bg: BackgroundMode, w: &mut Window, cx: &mut Context<Self>) {
        self.config.background = bg;
        self.overlay.promote = 4;
        if self.config.background == BackgroundMode::Transparent {
            self.exit_native_to_overlay(w);
            if self.config.overlay_opacity >= 0.99 {
                let has_alpha = self
                    .viewer
                    .image
                    .as_ref()
                    .is_some_and(|d| image_has_transparency(d.active_image()));
                if !has_alpha {
                    self.toast(
                        "Transparent margins active — click Ghost or Alt+Down for semi-translucent overlay",
                        cx,
                    );
                }
            }
        }
        self.config.save();
    }

    pub fn toggle_fullscreen(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let entering = !self.overlay.full && !w.is_fullscreen();
        self.overlay.full = entering;
        self.config.was_fullscreen = entering;
        if entering {
            let use_overlay = is_transparent(&self.config) || self.config.always_on_top;
            if use_overlay && !platform::is_wayland() {
                if self.overlay.saved_normal.is_none() {
                    if let WindowBounds::Windowed(b) = w.window_bounds() {
                        self.overlay.saved_normal = Some((
                            [f32::from(b.origin.x), f32::from(b.origin.y)],
                            [f32::from(b.size.width), f32::from(b.size.height)],
                        ));
                    }
                }
                self.overlay.overlay_full = true;
                self.overlay.bounds_dirty = true;
                if w.is_fullscreen() {
                    w.toggle_fullscreen();
                }
            } else {
                self.overlay.overlay_full = false;
                if !w.is_fullscreen() {
                    w.toggle_fullscreen();
                }
                if use_overlay && platform::is_wayland() {
                    self.toast(
                        "Overlay fullscreen unavailable on Wayland; using native fullscreen",
                        cx,
                    );
                }
            }
        } else {
            if self.overlay.overlay_full {
                self.overlay.overlay_full = false;
                self.overlay.bounds_dirty = false;
                if !self.screenshot {
                    platform::apply_overlay_fullscreen_bounds(w, false);
                }
                self.overlay.saved_normal = None;
            }
            if w.is_fullscreen() {
                w.toggle_fullscreen();
            }
        }
        self.overlay.promote = 4;
        self.config.save();
    }

    fn toggle_passthrough(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.screenshot {
            self.toast("Click-through is disabled in screenshot mode", cx);
            return;
        }
        let enable = !self.overlay.passthrough;
        if enable {
            if let Err(reason) = platform::passthrough_supported() {
                self.toast(reason, cx);
                return;
            }
            self.viewer.menu = false;
            self.menu = None;
            self.overlay.popover = false;
            if !self.config.always_on_top {
                self.config.always_on_top = true;
                self.exit_native_to_overlay(w);
                self.config.save();
            }
            self.toast(
                "Screen control handed to app behind — press \\ anytime to take back control",
                cx,
            );
            platform::apply_always_on_top_over_fullscreen(
                w,
                true,
                self.overlay.native_fullscreen_active(),
                is_transparent(&self.config),
                self.config.overlay_opacity.clamp(0.10, 1.0),
                true,
            );
            match platform::set_click_through_passthrough(w, true) {
                Ok(()) => {
                    self.overlay.passthrough = true;
                }
                Err(msg) => {
                    self.overlay.passthrough = false;
                    self.toast(msg, cx);
                }
            }
        } else {
            let _ = platform::set_click_through_passthrough(w, false);
            self.overlay.passthrough = false;
            self.overlay.promote = 4;
            self.toast(
                "Screen control returned to Picasa Rebirth (press \\ to hand over)",
                cx,
            );
        }
    }

    pub fn sync_overlay(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.screenshot {
            return;
        }
        if self.overlay.passthrough && platform::poll_passthrough_return() {
            let _ = platform::set_click_through_passthrough(w, false);
            self.overlay.passthrough = false;
            self.overlay.promote = 4;
            self.toast(
                "Screen control returned to Picasa Rebirth (press \\ to hand over)",
                cx,
            );
            cx.notify();
        }
        if self.overlay.bounds_dirty {
            self.overlay.bounds_dirty = false;
            platform::apply_overlay_fullscreen_bounds(w, self.overlay.overlay_full);
        }
        let native_full = self.overlay.native_fullscreen_active() || w.is_fullscreen();
        let transparent = is_transparent(&self.config);
        let alpha_pct = (self.config.overlay_opacity.clamp(0.10, 1.0) * 100.).round() as u8;
        let state = (self.config.always_on_top, native_full, transparent, alpha_pct);
        let changed = self.overlay.last_state != Some(state);
        let timer_due = self.config.always_on_top
            && !native_full
            && self
                .overlay
                .last_promote
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(650));
        let reorder = changed || self.overlay.promote > 0 || timer_due;
        if reorder {
            platform::apply_always_on_top_over_fullscreen(
                w,
                self.config.always_on_top,
                native_full,
                transparent,
                self.config.overlay_opacity.clamp(0.10, 1.0),
                true,
            );
            self.overlay.last_state = Some(state);
            self.overlay.last_promote = Some(Instant::now());
            if self.overlay.promote > 0 {
                self.overlay.promote -= 1;
            }
        }
        if !self.overlay.poll_pending && (self.overlay.passthrough || self.config.always_on_top) {
            self.overlay.poll_pending = true;
            let delay = if self.overlay.passthrough { 120 } else { 650 };
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(delay))
                    .await;
                this.update(cx, |s, cx| {
                    s.overlay.poll_pending = false;
                    if s.overlay.passthrough || s.config.always_on_top {
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    pub fn remember_window(&mut self, w: &Window, _cx: &mut Context<Self>) {
        if self.screenshot || self.overlay.full || w.is_fullscreen() || w.is_maximized() {
            return;
        }
        if let WindowBounds::Windowed(b) = w.window_bounds() {
            let new_size = [
                f32::from(b.size.width).max(120.),
                f32::from(b.size.height).max(120.),
            ];
            let new_pos = [f32::from(b.origin.x), f32::from(b.origin.y)];
            if self.config.window_size != new_size || self.config.window_pos != Some(new_pos) {
                self.config.window_size = new_size;
                self.config.window_pos = Some(new_pos);
                self.config.save();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_predicates_and_border_math() {
        let mut cfg = AppConfig::default();
        assert!(!is_transparent(&cfg));
        assert!(!native_start(&cfg));
        cfg.remember_fullscreen = true;
        cfg.was_fullscreen = true;
        assert!(native_start(&cfg));
        cfg.always_on_top = true;
        assert!(!native_start(&cfg));
        cfg.always_on_top = false;
        cfg.overlay_opacity = 0.58;
        assert!(is_transparent(&cfg));
        assert!(!native_start(&cfg));
        assert!((image_alpha(&cfg) - if cfg!(target_os = "macos") { 1.0 } else { 0.58 }).abs() < 1e-4);

        cfg.border_style = BorderStyle::SolidWindow;
        cfg.border_width = 2.0;
        assert_eq!(border_width_for(&cfg), 3.5);
        assert!(border_visible(&cfg, false, false));
        assert!(!border_visible(&cfg, true, true));
        cfg.border_style = BorderStyle::AutoHide;
        assert!(!border_visible(&cfg, false, false));
        assert!(border_visible(&cfg, false, true));
        cfg.border_style = BorderStyle::SystemDefault;
        assert!(!border_visible(&cfg, false, true));
    }

    #[test]
    fn legacy_border_color_is_lifted() {
        let mut cfg = AppConfig::default();
        cfg.border_color = [0x27, 0x27, 0x27, 0xff];
        cfg.bar_opacity = 1.0;
        let lifted = border_color_for(&cfg);
        assert!(lifted.r > 0.25 && lifted.g > 0.25 && lifted.b > 0.30);
    }

    #[test]
    fn overlay_key_mappings() {
        let k = |key: &str, ctrl, alt, shift| KeyCombo {
            ctrl,
            alt,
            shift,
            key: key.into(),
        };
        assert_eq!(Op::key(&k("F4", false, false, false)), Some(Op::Pin));
        assert_eq!(Op::key(&k("F4", false, true, false)), Some(Op::Close));
        assert_eq!(Op::key(&k("G", false, true, false)), Some(Op::Ghost));
        assert_eq!(Op::key(&k("Backslash", false, false, false)), Some(Op::Pass));
        assert_eq!(Op::key(&k("Up", false, true, false)), Some(Op::OpacityDelta(0.05)));
        assert_eq!(Op::key(&k("Down", false, true, false)), Some(Op::OpacityDelta(-0.05)));
        assert_eq!(Op::key(&k("F11", false, false, false)), Some(Op::Full));
        assert_eq!(Op::key(&k("F12", false, false, false)), Some(Op::Border));
        assert_eq!(
            Op::key(&k("F6", true, false, false)),
            Some(Op::BgAndTheme(BackgroundModeTag::Black, ThemeMode::Dark))
        );
        assert_eq!(
            Op::key(&k("F7", true, false, false)),
            Some(Op::BgAndTheme(BackgroundModeTag::White, ThemeMode::Light))
        );
        assert_eq!(
            Op::key(&k("F8", false, false, false)),
            Some(Op::Background(BackgroundModeTag::Transparent))
        );
    }
}
