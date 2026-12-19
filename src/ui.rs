use crate::app::{BrushMode, DeletePrompt, OnePhotoViewerApp, PrintPreviewState};
use crate::config::{BackgroundMode, BorderStyle, ColorAdjustments, ThemeMode};
use crate::effects::{picasa_ease_exp, picasa_smoothstep};
use crate::image_ops::crop_image;
use crate::keymap::{KeyCombo, KeyMapEntry, KeyRemap};
use crate::macro_script::{MacroRunnerState, MacroStep};
use crate::platform;
use egui::{
    Align2, Area, Color32, ColorImage, Context, CornerRadius, CursorIcon, FontId, Frame, Id, Key,
    Order, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2,
    ViewportCommand, Window,
};
use image::RgbaImage;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const CROP_PRESETS: &[(&str, Option<f64>)] = &[
    ("Crop free", None),
    ("Crop 16:9", Some(16.0 / 9.0)),
    ("Crop 14:8.5 (Legal Landscape)", Some(14.0 / 8.5)),
    ("Crop 16:10", Some(16.0 / 10.0)),
    ("Crop 17:11 (Ledger)", Some(17.0 / 11.0)),
    ("Crop 3:2", Some(3.0 / 2.0)),
    ("Crop 17:10 (A4 Landscape)", Some(17.0 / 10.0)),
    ("Crop 4:3", Some(4.0 / 3.0)),
    ("Crop 11:8.5 (Letter Landscape)", Some(11.0 / 8.5)),
    ("Crop 1:1", Some(1.0)),
    ("Crop 8.5:11 (Letter Portrait)", Some(8.5 / 11.0)),
    ("Crop 3:4", Some(3.0 / 4.0)),
    ("Crop 10:17 (A4 Portrait)", Some(10.0 / 17.0)),
    ("Crop 2:3", Some(2.0 / 3.0)),
    ("Crop 11:17 (Tabloid)", Some(11.0 / 17.0)),
    ("Crop 10:16", Some(10.0 / 16.0)),
    ("Crop 8.5:14 (Legal Portrait)", Some(8.5 / 14.0)),
    ("Crop 9:16", Some(9.0 / 16.0)),
];

impl eframe::App for OnePhotoViewerApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.is_transparent_overlay() {
            return [0.0, 0.0, 0.0, 0.0];
        }
        match self.config.background {
            BackgroundMode::Black => [0.0, 0.0, 0.0, 1.0],
            BackgroundMode::White => [1.0, 1.0, 1.0, 1.0],
            BackgroundMode::Transparent => [0.0, 0.0, 0.0, 0.0],
            BackgroundMode::Custom(c) => [
                c[0] as f32 / 255.0,
                c[1] as f32 / 255.0,
                c[2] as f32 / 255.0,
                c[3] as f32 / 255.0,
            ],
        }
    }

    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if !self.startup_window_sync {
            self.sync_window_flags(ctx);
            self.startup_window_sync = true;
        }
        if self.pending_exit_native_fullscreen {
            self.pending_exit_native_fullscreen = false;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
        }
        if self.screenshot_path.is_none() {
            if self.click_through_dirty {
                platform::set_click_through_passthrough(frame, self.click_through);
                self.click_through_dirty = false;
            }
            if self.click_through {
                if platform::poll_passthrough_return() {
                    self.set_click_through(ctx, false);
                } else {
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            }
            if self.overlay_bounds_dirty || self.overlay_bounds_frames > 0 {
                platform::apply_overlay_fullscreen_bounds(frame, self.overlay_fullscreen);
                self.overlay_bounds_frames = self.overlay_bounds_frames.saturating_sub(1);
                self.overlay_bounds_dirty = self.overlay_bounds_frames > 0;
                if self.overlay_bounds_dirty {
                    ctx.request_repaint();
                }
            }
            let focused = ctx.input(|i| i.focused);
            let focus_lost = self.prev_focused && !focused;
            self.prev_focused = focused;

            let native_fs = self.native_fullscreen_active();
            let periodic = self.config.always_on_top
                && !native_fs
                && self.last_topmost_sync.elapsed() >= Duration::from_millis(650);
            if self.topmost_promote_frames > 0 || focus_lost || periodic {
                let reorder = (self.topmost_promote_frames > 0 || focus_lost || periodic)
                    && self.config.always_on_top
                    && !native_fs;
                platform::apply_always_on_top_over_fullscreen(
                    frame,
                    self.config.always_on_top,
                    native_fs,
                    self.is_transparent_overlay(),
                    self.config.overlay_opacity,
                    reorder,
                );
                if self.topmost_promote_frames > 0 {
                    self.topmost_promote_frames -= 1;
                    ctx.request_repaint_after(Duration::from_millis(30));
                }
                if self.config.always_on_top && !native_fs {
                    self.last_topmost_sync = Instant::now();
                    ctx.request_repaint_after(Duration::from_millis(650));
                }
            }
        }
        self.apply_egui_theme(ctx);
        self.handle_screenshot_lifecycle(ctx);
        self.handle_dropped_files(ctx);
        self.poll_async_workers(ctx);
        self.handle_timers(ctx);
        if self.tick_animations() {
            ctx.request_repaint();
        }

        let screen_rect = ctx.screen_rect();
        if (screen_rect.size() - self.last_viewport_size).length() > 1.0 {
            self.last_viewport_size = screen_rect.size();
            if self.fit_mode {
                self.update_fit_zoom();
            }
        }

        // Save window size/pos on change if remembered
        ctx.input(|i| {
            if let Some(outer) = i.viewport().outer_rect {
                if self.config.remember_size && !self.fullscreen {
                    self.config.window_size = [outer.width(), outer.height()];
                }
                if self.config.remember_position && !self.fullscreen {
                    self.config.window_pos = Some([outer.min.x, outer.min.y]);
                }
            }
        });

        let has_modal = self.has_modal_open();
        let top_bar_h = if self.show_top_bar_always() { 24.0 } else { 0.0 };
        let thumb_h = if self.should_show_thumbnails(ctx) {
            self.config.thumbnail_size + 24.0
        } else {
            0.0
        };
        let toolbar_h = if self.config.show_toolbar { 32.0 } else { 0.0 };

        let bw_pad = if self.config.border_style != BorderStyle::SystemDefault
            && !self.fullscreen
            && !self.is_transparent_overlay()
        {
            self.config.border_width.clamp(1.0, 6.0)
        } else {
            1.0
        };
        let vp_rect = Rect::from_min_max(
            Pos2::new(screen_rect.min.x + bw_pad, screen_rect.min.y + top_bar_h + toolbar_h),
            Pos2::new(screen_rect.max.x - bw_pad, screen_rect.max.y - thumb_h - bw_pad),
        );

        self.ensure_texture(ctx);
        if !has_modal {
            self.handle_keyboard(ctx, vp_rect);
        }
        self.step_macro_runner(ctx, vp_rect);

        // Main image viewport
        let bg_color = self.canvas_fill_color();
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(bg_color))
            .show(ctx, |ui| {
                self.draw_main_viewport(ui, ctx, vp_rect);
            });

        let top_bar_visible = self.should_show_top_bar(ctx);

        // Outer border when frameless: distinct per BorderStyle even in Transparent overlay mode
        let draw_border = self.config.border_style != BorderStyle::SystemDefault
            && !self.fullscreen
            && (self.config.border_style != BorderStyle::AutoHide || top_bar_visible);
        if draw_border {
            let base_bw = self.config.border_width.clamp(1.0, 6.0);
            let bw = match self.config.border_style {
                BorderStyle::SolidWindow => (base_bw + 1.5).clamp(2.5, 8.0),
                BorderStyle::Minimal | BorderStyle::AutoHide => base_bw,
                BorderStyle::SystemDefault => 0.0,
            };
            let op = self.config.bar_opacity.clamp(0.30, 1.0);
            let ba = ((self.config.border_color[3] as f32) * (0.72 + 0.28 * op))
                .round()
                .clamp(120.0, 255.0) as u8;
            // If migrated legacy border_color was ultra-dark #272727, lift it slightly for visibility
            let (br, bg_c, bb) = if self.config.border_color[0] == 0x27
                && self.config.border_color[1] == 0x27
                && self.config.border_color[2] == 0x27
            {
                (0x4a, 0x50, 0x5c)
            } else {
                (
                    self.config.border_color[0],
                    self.config.border_color[1],
                    self.config.border_color[2],
                )
            };
            let bc = Color32::from_rgba_unmultiplied(br, bg_c, bb, ba);
            let spec_alpha = match self.config.border_style {
                BorderStyle::SolidWindow => (130.0 * op).round() as u8,
                _ => (78.0 * op).round() as u8,
            };
            let spec = Color32::from_rgba_unmultiplied(255, 255, 255, spec_alpha);
            let rad = if self.config.corner_radius > 0 {
                CornerRadius::same(self.config.corner_radius)
            } else {
                CornerRadius::ZERO
            };
            let p = ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::new("win_border")));
            p.rect_stroke(screen_rect.shrink(bw * 0.2), rad, Stroke::new(bw, bc), StrokeKind::Inside);
            p.rect_stroke(screen_rect.shrink(bw * 0.55), rad, Stroke::new(1.0_f32, spec), StrokeKind::Inside);
        }

        // Top bar (23px, auto-hides in AutoHide or Fullscreen unless hovered)
        if top_bar_visible {
            self.draw_top_bar(ctx, screen_rect);
        }

        // Toolbar (Ctrl+1)
        if self.config.show_toolbar {
            self.draw_toolbar(ctx, screen_rect, top_bar_h);
        }

        // Bottom Thumbnails strip (Ctrl+2 / Ctrl+3)
        if thumb_h > 0.0 {
            self.draw_thumbnails_strip(ctx, screen_rect, thumb_h);
        }

        // Info overlay (Ctrl+D)
        if self.config.show_info_bar {
            self.draw_info_overlay(ctx, vp_rect);
        }

        // Context Menu
        if self.show_context_menu {
            self.draw_context_menu(ctx);
        }

        // Toast notification (Apple TV floating pill)
        if let Some((msg, at)) = &self.toast {
            if at.elapsed() < Duration::from_secs(3) {
                let rad = CornerRadius::same(16);
                let fill = if self.config.dark_menu {
                    Color32::from_rgba_unmultiplied(24, 27, 35, 232)
                } else {
                    Color32::from_rgba_unmultiplied(246, 247, 251, 238)
                };
                let fg = if self.config.dark_menu {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(20, 24, 30)
                };
                Area::new(Id::new("toast_area"))
                    .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -(thumb_h + 20.0)))
                    .order(Order::Tooltip)
                    .show(ctx, |ui| {
                        Frame::popup(ui.style())
                            .fill(fill)
                            .corner_radius(rad)
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 58)))
                            .inner_margin(egui::Margin::symmetric(14, 7))
                            .show(ui, |ui| {
                                ui.colored_label(fg, msg);
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(200));
            } else {
                self.toast = None;
            }
        }

        // Secondary windows & modals
        self.draw_modals(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        platform::clear_macos_topmost_window();
    }
}

impl OnePhotoViewerApp {
    fn apply_egui_theme(&self, ctx: &Context) {
        let mut visuals = if self.config.dark_menu {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let rad = self.config.corner_radius.max(8);
        visuals.window_corner_radius = CornerRadius::same(rad.saturating_add(4));
        visuals.menu_corner_radius = CornerRadius::same(rad.saturating_add(4));
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(rad);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(rad);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(rad);
        visuals.widgets.active.corner_radius = CornerRadius::same(rad);

        if self.config.dark_menu {
            visuals.window_fill = Color32::from_rgb(0x16, 0x19, 0x20);
            visuals.extreme_bg_color = Color32::from_rgb(0x0E, 0x10, 0x15);
            visuals.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(0x28, 0x2C, 0x38, 220);
            visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(0x36, 0x3D, 0x4E, 245);
            visuals.widgets.hovered.bg_stroke =
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 115));
            visuals.widgets.active.bg_fill = Color32::from_rgb(21, 188, 202);
            visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(21, 188, 202, 72);
            visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(21, 188, 202));
            visuals.window_stroke =
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42));
        } else {
            visuals.window_fill = Color32::from_rgb(0xF5, 0xF6, 0xFA);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(0xE4, 0xEA, 0xF5);
            visuals.widgets.hovered.bg_stroke =
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(10, 132, 255, 140));
            visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(10, 132, 255, 48);
            visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(10, 132, 255));
        }
        if self.is_transparent_overlay() {
            visuals.panel_fill = Color32::TRANSPARENT;
        }
        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.button_padding = Vec2::new(10.0, 4.0);
        style.spacing.item_spacing = Vec2::new(7.0, 5.0);
        ctx.set_style(style);
    }

    fn handle_screenshot_lifecycle(&mut self, ctx: &Context) {
        let Some(target) = self.screenshot_path.clone() else {
            return;
        };

        let mut captured: Option<ColorImage> = None;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Screenshot { image, .. } = ev {
                    captured = Some((**image).clone());
                }
            }
        });

        if let Some(img) = captured {
            if let Some(parent) = target.parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = fs::create_dir_all(parent);
                }
            }
            if let Some(rgba) = RgbaImage::from_raw(
                img.width() as u32,
                img.height() as u32,
                img.as_raw().to_vec(),
            ) {
                let _ = rgba.save(&target);
            }
            self.screenshot_path = None;
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }

        self.screenshot_frames += 1;
        if self.screenshot_frames >= 115 && !self.screenshot_requested {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint();
    }

    fn handle_dropped_files(&mut self, ctx: &Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if dropped.is_empty() {
            return;
        }
        if dropped.len() == 1 {
            self.open_path(&dropped[0]);
        } else {
            self.open_multiple(dropped);
        }
    }

    fn handle_timers(&mut self, ctx: &Context) {
        // GIF / WebP animation
        if let Some(loaded) = &mut self.loaded {
            if loaded.is_animated && loaded.frames.len() > 1 {
                let delay = loaded.frames[loaded.current_frame].delay_ms.max(20) as u64;
                if self.last_anim_tick.elapsed() >= Duration::from_millis(delay) {
                    self.last_anim_tick = Instant::now();
                    loaded.current_frame = (loaded.current_frame + 1) % loaded.frames.len();
                    self.base_rgba = Some(loaded.active_image().clone());
                    self.texture_dirty = true;
                }
                ctx.request_repaint_after(Duration::from_millis(20));
            }
        }

        // Slideshow
        if self.slideshow_active && self.files.len() > 1 {
            let interval = Duration::from_secs_f32(self.config.slide_time_sec.max(0.05));
            if self.last_slide_tick.elapsed() >= interval {
                self.last_slide_tick = Instant::now();
                if !self.step_dir(1, false) {
                    self.slideshow_active = false;
                }
            }
            if self.config.zoom_effect {
                self.fit_mode = false;
                self.zoom_scale *= 1.0008;
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
        }

        // Fullscreen cursor auto-hide (2000 ms)
        if self.fullscreen && self.last_activity.elapsed() > Duration::from_millis(2000) {
            ctx.set_cursor_icon(CursorIcon::None);
        }
    }

    fn show_top_bar_always(&self) -> bool {
        if self.fullscreen || self.is_transparent_overlay() {
            return false;
        }
        match self.config.border_style {
            BorderStyle::SystemDefault => false,
            BorderStyle::Minimal => true,
            BorderStyle::SolidWindow | BorderStyle::AutoHide => false,
        }
    }

    fn should_show_top_bar(&self, ctx: &Context) -> bool {
        if self.show_top_bar_always() {
            return true;
        }
        if self.config.border_style == BorderStyle::SolidWindow
            && !self.fullscreen
            && !self.is_transparent_overlay()
        {
            return false;
        }
        let trigger_h = if self.config.show_toolbar { 58.0 } else { 26.0 };
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
            return pos.y <= trigger_h;
        }
        false
    }

    fn should_show_thumbnails(&self, ctx: &Context) -> bool {
        if !self.config.show_thumbnails || self.files.is_empty() {
            return false;
        }
        if !self.config.auto_hide_thumbnails {
            return true;
        }
        let h = ctx.screen_rect().height();
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
            return pos.y >= h - (self.config.thumbnail_size + 30.0);
        }
        false
    }

    fn canvas_fill_color(&self) -> Color32 {
        if self.is_transparent_overlay() {
            return Color32::TRANSPARENT;
        }
        match self.config.background {
            BackgroundMode::Black => Color32::BLACK,
            BackgroundMode::White => Color32::WHITE,
            BackgroundMode::Transparent => Color32::TRANSPARENT,
            BackgroundMode::Custom(c) => Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]),
        }
    }

    fn bar_bg_color(&self) -> Color32 {
        let a = (self.config.bar_opacity.clamp(0.25, 1.0) * 255.0).round() as u8;
        if self.config.dark_mode {
            Color32::from_rgba_unmultiplied(0x22, 0x24, 0x2a, a)
        } else {
            Color32::from_rgba_unmultiplied(0xf2, 0xf2, 0xf5, a)
        }
    }

    fn fg_color(&self) -> Color32 {
        if self.config.dark_mode {
            Color32::from_rgb(0xe0, 0xe0, 0xe0)
        } else {
            Color32::BLACK
        }
    }

    fn has_modal_open(&self) -> bool {
        self.rename_open
            || self.show_config_window
            || self.keymap_editor_open && self.keymap_recording
            || self.delete_prompt != DeletePrompt::None
    }

    fn handle_keyboard(&mut self, ctx: &Context, vp_rect: Rect) {
        let mut combos = Vec::new();
        let mut mods_now = egui::Modifiers::NONE;
        let mut w_down = false;
        let mut a_down = false;
        let mut s_down = false;
        let mut d_down = false;
        let mut up_down = false;
        let mut down_down = false;

        ctx.input(|i| {
            mods_now = i.modifiers;
            let no_mods = !mods_now.ctrl && !mods_now.alt && !mods_now.shift && !mods_now.mac_cmd;
            if no_mods {
                w_down = i.key_down(Key::W);
                a_down = i.key_down(Key::A);
                s_down = i.key_down(Key::S);
                d_down = i.key_down(Key::D);
                up_down = i.key_down(Key::ArrowUp);
                down_down = i.key_down(Key::ArrowDown);
            }

            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = ev
                {
                    combos.push(KeyCombo::from_egui(*key, *modifiers));
                }
            }
        });

        let alt_released = self.prev_alt_down && !mods_now.alt;
        self.prev_alt_down = mods_now.alt;

        let ctrl = mods_now.ctrl || mods_now.mac_cmd || mods_now.command;
        self.brush_mode = if ctrl && mods_now.shift && !mods_now.alt {
            BrushMode::Eraser
        } else if ctrl && mods_now.alt && !mods_now.shift {
            BrushMode::ColorRemover
        } else {
            BrushMode::None
        };

        if alt_released {
            self.free_rotate_reset();
        }

        // Smooth keyboard pan (WASD, 50 px/tick) & smooth zoom (Up/Down)
        let mut moving = false;
        if w_down {
            self.fit_mode = false;
            self.zoom_anim.active = false;
            self.pan_offset.y += 50.0;
            moving = true;
        }
        if s_down {
            self.fit_mode = false;
            self.zoom_anim.active = false;
            self.pan_offset.y -= 50.0;
            moving = true;
        }
        if a_down {
            self.fit_mode = false;
            self.zoom_anim.active = false;
            self.pan_offset.x += 50.0;
            moving = true;
        }
        if d_down {
            self.fit_mode = false;
            self.zoom_anim.active = false;
            self.pan_offset.x -= 50.0;
            moving = true;
        }
        if up_down {
            self.zoom_by(0.1, None, vp_rect, false);
            moving = true;
        }
        if down_down {
            self.zoom_by(-0.1, None, vp_rect, false);
            moving = true;
        }
        if moving {
            ctx.request_repaint();
        }

        for c in combos {
            self.last_activity = Instant::now();
            self.execute_key_combo(&c, ctx, vp_rect);
        }
    }

    fn draw_main_viewport(&mut self, ui: &mut Ui, ctx: &Context, vp_rect: Rect) {
        let resp = ui.allocate_rect(vp_rect, Sense::click_and_drag());
        let painter = ui.painter_at(vp_rect);

        if resp.hovered() {
            if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                if (pos - Pos2::ZERO).length() > 0.0 {
                    self.last_activity = Instant::now();
                }
            }
        }

        if let (Some(tex), Some(img_rect)) = (&self.main_texture, self.image_screen_rect(vp_rect)) {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            // On macOS WindowServer NSWindow.setAlphaValue handles clean hardware translucency without premultiplied halo.
            let ov_alpha = if cfg!(target_os = "macos") {
                1.0
            } else {
                self.config.overlay_opacity.clamp(0.10, 1.0)
            };
            if let Some(slide) = &self.slide_anim {
                let raw_t = (slide.start_time.elapsed().as_secs_f64() / slide.duration_sec.max(1e-3)).clamp(0.0, 1.0);
                let p = picasa_ease_exp(raw_t) as f32;
                let fade = picasa_smoothstep(raw_t) as f32;
                let dir = slide.direction as f32;
                let slide_dist = (vp_rect.width() * 0.18).clamp(80.0, 260.0);

                // Outgoing photo glides out opposite direction with smoothstep fade & subtle pull-back
                let out_center = vp_rect.center() + slide.prev_pan - Vec2::new(dir * slide_dist * p, 0.0);
                let out_size = slide.prev_size * (1.0 - 0.04 * p);
                let out_rect = Rect::from_center_size(out_center, out_size);
                let out_alpha = ((1.0 - fade) * ov_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                painter.image(
                    slide.prev_texture.id(),
                    out_rect,
                    uv,
                    Color32::from_white_alpha(out_alpha),
                );

                // Incoming photo glides in & crossfades up to full overlay opacity
                let in_center = img_rect.center() + Vec2::new(dir * slide_dist * (1.0 - p), 0.0);
                let in_size = img_rect.size() * (0.96 + 0.04 * p);
                let in_rect = Rect::from_center_size(in_center, in_size);
                let in_alpha = (fade * ov_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                painter.image(tex.id(), in_rect, uv, Color32::from_white_alpha(in_alpha));
            } else {
                let img_alpha = (ov_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                painter.image(tex.id(), img_rect, uv, Color32::from_white_alpha(img_alpha));
            }

            // Apple TV floating zoom indicator pill (`ss/zoomtext`) while animating zoom
            if self.zoom_hud_until.is_some() && self.screenshot_path.is_none() {
                let pct = format!("{}%", (self.zoom_scale * 100.0).round() as i64);
                let hud_rect = Rect::from_min_size(
                    Pos2::new(vp_rect.max.x - 82.0, vp_rect.max.y - 38.0),
                    Vec2::new(68.0, 26.0),
                );
                painter.rect_filled(hud_rect, CornerRadius::same(13), Color32::from_rgba_unmultiplied(22, 25, 32, 215));
                painter.rect_stroke(
                    hud_rect,
                    CornerRadius::same(13),
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 58)),
                    StrokeKind::Inside,
                );
                painter.text(
                    hud_rect.center(),
                    Align2::CENTER_CENTER,
                    pct,
                    FontId::proportional(12.5),
                    Color32::WHITE,
                );
            }
        } else {
            self.draw_no_image_placeholder(ctx, &painter, vp_rect);
        }

        self.handle_viewport_pointer(ui, ctx, &resp, vp_rect);
        self.draw_selection_overlays(ui, ctx, &painter, vp_rect);
        self.draw_nav_arrows(ui, ctx, vp_rect);
    }

    fn draw_no_image_placeholder(&mut self, ctx: &Context, painter: &Painter, vp_rect: Rect) {
        let light_bg = self.config.background == BackgroundMode::White;
        let fg = if light_bg {
            Color32::from_rgb(24, 28, 36)
        } else {
            Color32::from_rgb(242, 245, 252)
        };
        let sub = fg.linear_multiply(0.68);
        let c = vp_rect.center();

        if vp_rect.width() < 260.0 {
            draw_picasa_rebirth_logo(painter, Pos2::new(c.x, c.y - 18.0), 22.0, 245);
            painter.text(
                Pos2::new(c.x, c.y + 18.0),
                Align2::CENTER_CENTER,
                "Picasa Rebirth",
                FontId::proportional(13.0),
                fg,
            );
            return;
        }

        // Apple TV spotlight card with ambient specular rim (always legible on Welcome/No-Image view)
        let card_rect = Rect::from_center_size(c, Vec2::new(470.0_f32.min(vp_rect.width() - 28.0), 196.0));
        let card_bg = if light_bg {
            Color32::from_rgba_unmultiplied(245, 247, 252, 232)
        } else {
            Color32::from_rgba_unmultiplied(20, 23, 31, 224)
        };
        painter.rect_filled(card_rect, CornerRadius::same(18), card_bg);
        painter.rect_stroke(
            card_rect,
            CornerRadius::same(18),
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 62)),
            StrokeKind::Inside,
        );

        let logo_center = Pos2::new(card_rect.min.x + 74.0, card_rect.min.y + 72.0);
        // Subtle Apple TV ambient cyan aura behind logo
        painter.circle_filled(logo_center, 46.0, Color32::from_rgba_unmultiplied(21, 188, 202, 22));
        draw_picasa_rebirth_logo(painter, logo_center, 36.0, 250);

        let text_x = card_rect.min.x + 132.0;
        painter.text(
            Pos2::new(text_x, card_rect.min.y + 48.0),
            Align2::LEFT_CENTER,
            "Picasa Rebirth",
            FontId::proportional(24.0),
            fg,
        );

        let badge_rect = Rect::from_min_size(Pos2::new(text_x, card_rect.min.y + 66.0), Vec2::new(132.0, 20.0));
        painter.rect_filled(
            badge_rect,
            CornerRadius::same(10),
            Color32::from_rgba_unmultiplied(21, 188, 202, 42),
        );
        painter.rect_stroke(
            badge_rect,
            CornerRadius::same(10),
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(21, 188, 202, 145)),
            StrokeKind::Inside,
        );
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            "COMMUNITY EDITION",
            FontId::proportional(10.0),
            Color32::from_rgb(21, 188, 202),
        );

        painter.text(
            Pos2::new(text_x, card_rect.min.y + 104.0),
            Align2::LEFT_CENTER,
            "Drop an image or folder · Right-click anywhere for tools",
            FontId::proportional(12.5),
            sub,
        );

        if !self.show_context_menu && !self.has_modal_open() {
            Area::new(Id::new("hero_actions"))
                .fixed_pos(Pos2::new(card_rect.min.x + 28.0, card_rect.max.y - 54.0))
                .order(Order::Middle)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if ui.button("Open Image (Ctrl+O)").clicked() {
                            self.open_file_dialog();
                        }
                        if ui.button("Shortcuts (F1)").clicked() {
                            self.show_help_window = true;
                        }
                        if ui.button("About / Notes").clicked() {
                            self.show_release_notes = true;
                        }
                        let ghost_lbl = if self.config.overlay_opacity < 0.99 {
                            format!("Ghost {}%", (self.config.overlay_opacity * 100.0).round() as i32)
                        } else {
                            "Ghost Overlay".to_string()
                        };
                        if ui.button(ghost_lbl).clicked() {
                            self.toggle_ghost_compare(ctx);
                        }
                    });
                });
        }
    }

    fn handle_viewport_pointer(&mut self, _ui: &mut Ui, ctx: &Context, resp: &egui::Response, vp_rect: Rect) {
        let mods = ctx.input(|i| i.modifiers);
        let ctrl = mods.ctrl || mods.mac_cmd || mods.command;
        let hover_pos = ctx.input(|i| i.pointer.hover_pos());
        let pointer_in_app = hover_pos
            .map(|p| ctx.screen_rect().contains(p))
            .unwrap_or(true);
        let allow_zoom = !self.has_modal_open() && !self.show_context_menu && (resp.hovered() || pointer_in_app);

        // Trackpad pinch-to-zoom (supports slow 120Hz ProMotion pinches cleanly)
        let pinch = ctx.input(|i| i.zoom_delta());
        if (pinch - 1.0).abs() > 1e-5 && allow_zoom {
            self.zoom_pinch(pinch as f64, hover_pos, vp_rect);
        }

        // Scroll wheel / two-finger trackpad scroll (distinguish Line vs Point for calm trackpad speed)
        let wheel_events: Vec<(egui::MouseWheelUnit, Vec2)> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::MouseWheel { unit, delta, .. } => Some((*unit, *delta)),
                    _ => None,
                })
                .collect()
        });
        if !wheel_events.is_empty() && resp.hovered() && !self.show_context_menu {
            let mut unit_step_sum = 0.0f64;
            let mut raw_y_sum = 0.0f32;
            for (unit, delta) in wheel_events {
                raw_y_sum += delta.y;
                match unit {
                    egui::MouseWheelUnit::Line => unit_step_sum += delta.y as f64 * 0.1,
                    egui::MouseWheelUnit::Page => unit_step_sum += delta.y as f64 * 0.15,
                    egui::MouseWheelUnit::Point => {
                        unit_step_sum += (delta.y as f64 / 240.0) * 0.1;
                    }
                }
            }
            if ctrl && mods.shift && !mods.alt {
                let delta = if raw_y_sum > 0.0 { 4i32 } else { -4i32 };
                self.config.eraser_size[0] =
                    (self.config.eraser_size[0] as i32 + delta).clamp(1, 1000) as u32;
                self.config.eraser_size[1] =
                    (self.config.eraser_size[1] as i32 + delta).clamp(1, 1000) as u32;
                self.config.save();
            } else if ctrl && mods.alt && !mods.shift {
                let delta = if raw_y_sum > 0.0 { 1i32 } else { -1i32 };
                self.config.remover_size[0] =
                    (self.config.remover_size[0] as i32 + delta).clamp(1, 100) as u32;
                self.config.remover_size[1] =
                    (self.config.remover_size[1] as i32 + delta).clamp(1, 100) as u32;
                self.config.save();
            } else if self.config.wheel_step && !ctrl {
                if raw_y_sum > 1.0 {
                    self.step_prev();
                } else if raw_y_sum < -1.0 {
                    self.step_next();
                }
            } else if (pinch - 1.0).abs() <= 1e-5 && unit_step_sum.abs() > 1e-5 {
                let d = unit_step_sum.clamp(-0.08, 0.08);
                self.zoom_by(d, hover_pos, vp_rect, mods.alt);
            }
        }

        // Double click left -> toggle 100% <-> Fit
        if resp.double_clicked_by(egui::PointerButton::Primary) {
            self.toggle_scale_switch();
        }

        // Left button: eyedropper / remover / eraser / pan / drag-window
        let pointer_pos = ctx.input(|i| i.pointer.interact_pos());
        let left_down = ctx.input(|i| i.pointer.primary_down());
        let left_clicked = resp.clicked_by(egui::PointerButton::Primary);

        if (left_clicked || (left_down && resp.dragged_by(egui::PointerButton::Primary)))
            && resp.hovered()
        {
            if let Some(pos) = pointer_pos {
                if ctrl && mods.alt && mods.shift {
                    if let Some((px, py)) = self.screen_to_image_px(pos, vp_rect) {
                        self.sample_pixel_as_background(px, py);
                    }
                } else if ctrl && mods.alt {
                    if let Some((px, py)) = self.screen_to_image_px(pos, vp_rect) {
                        self.apply_background_fill_brush(px, py, true);
                    }
                } else if ctrl && mods.shift {
                    if let Some((px, py)) = self.screen_to_image_px(pos, vp_rect) {
                        self.apply_background_fill_brush(px, py, false);
                    }
                } else if resp.dragged_by(egui::PointerButton::Primary) {
                    if self.config.fit_window ^ mods.shift {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    } else {
                        self.fit_mode = false;
                        self.zoom_anim.active = false;
                        let delta = ctx.input(|i| i.pointer.delta());
                        self.pan_offset += delta;
                    }
                }
            }
        }

        // Middle button: click = scaleSwitch, drag = zoom selection box
        if resp.drag_started_by(egui::PointerButton::Middle) {
            self.middle_press_pos = pointer_pos;
            self.zoom_box_cur = pointer_pos;
        }
        if ctx.input(|i| i.pointer.middle_down()) && self.middle_press_pos.is_some() {
            self.zoom_box_cur = pointer_pos;
        }
        if resp.drag_stopped_by(egui::PointerButton::Middle) {
            if let (Some(a), Some(b)) = (self.middle_press_pos.take(), self.zoom_box_cur.take()) {
                let r = Rect::from_two_pos(a, b);
                if r.width() > 20.0 && r.height() > 20.0 {
                    let ratio = (vp_rect.width() / r.width())
                        .min(vp_rect.height() / r.height()) as f64;
                    let old_center = r.center();
                    self.fit_mode = false;
                    let old_img_center = vp_rect.center() + self.pan_offset;
                    let target_pan = (old_img_center - old_center) * ratio as f32;
                    let target_scale = (self.zoom_scale * ratio).clamp(0.01, 100.0);
                    self.start_zoom_anim(target_scale, target_pan, 10.5);
                } else {
                    self.toggle_scale_switch();
                }
            }
        }
        if resp.clicked_by(egui::PointerButton::Middle) {
            self.toggle_scale_switch();
        }

        // Right button: click = Context Menu, drag (> 6px) = Crop selection
        let cur_pointer = ctx
            .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()));
        if resp.hovered() && ctx.input(|i| i.pointer.secondary_pressed()) {
            self.right_press_pos = cur_pointer;
            self.right_dragged = false;
        }
        if ctx.input(|i| i.pointer.secondary_down()) {
            if let (Some(start), Some(cur)) = (self.right_press_pos, cur_pointer) {
                if (cur - start).length() > 6.0 {
                    self.right_dragged = true;
                    if let (Some((x0, y0)), Some((x1, y1))) = (
                        self.screen_to_image_px(start, vp_rect),
                        self.screen_to_image_px(cur, vp_rect),
                    ) {
                        let mut dx = (x1 - x0) as f32;
                        let mut dy = (y1 - y0) as f32;
                        if let Some(ar) = self.crop_aspect {
                            if dy.abs() > 0.5 {
                                dx = dy.abs() * ar as f32 * dx.signum();
                            } else {
                                dy = dx.abs() / ar as f32 * dy.signum();
                            }
                        }
                        self.crop_img_rect =
                            Some([x0 as f32, y0 as f32, x0 as f32 + dx, y0 as f32 + dy]);
                    }
                }
            }
        }
        if ctx.input(|i| i.pointer.secondary_released()) && self.right_press_pos.is_some() {
            let was_drag = self.right_dragged;
            let pos = cur_pointer.or(self.right_press_pos);
            self.right_press_pos = None;
            self.right_dragged = false;
            if !was_drag {
                self.show_context_menu = true;
                if let Some(p) = pos {
                    self.context_menu_pos = p;
                }
            }
        }

        // Close context menu on primary/middle click in viewport
        if self.show_context_menu
            && (left_clicked
                || resp.drag_started_by(egui::PointerButton::Primary)
                || resp.clicked_by(egui::PointerButton::Middle))
        {
            self.show_context_menu = false;
        }
    }

    fn draw_selection_overlays(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        painter: &Painter,
        vp_rect: Rect,
    ) {
        // Middle-drag zoom box (#BF00FFA2)
        if let (Some(a), Some(b)) = (self.middle_press_pos, self.zoom_box_cur) {
            let r = Rect::from_two_pos(a, b);
            painter.rect_stroke(
                r,
                CornerRadius::ZERO,
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(0x00, 0xff, 0xa2, 0xbf)),
                StrokeKind::Middle,
            );
        }

        // Eraser / Color-Remover brush cursor (#88888888)
        if self.brush_mode != BrushMode::None {
            if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                if vp_rect.contains(pos) {
                    let [bw, bh] = match self.brush_mode {
                        BrushMode::Eraser => self.config.eraser_size,
                        BrushMode::ColorRemover => self.config.remover_size,
                        BrushMode::None => [1, 1],
                    };
                    let sw = (bw as f64 * self.zoom_scale).max(4.0) as f32;
                    let sh = (bh as f64 * self.zoom_scale).max(4.0) as f32;
                    let br = Rect::from_center_size(pos, Vec2::new(sw, sh));
                    painter.rect_stroke(
                        br,
                        CornerRadius::ZERO,
                        Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(0x88, 0x88, 0x88, 0xaa)),
                        StrokeKind::Middle,
                    );
                }
            }
        }

        // Crop selection box (#BF008BFF border, #02008BFF fill) + floating crop actions
        if let (Some(r), Some(img_rect), Some(img)) =
            (self.crop_img_rect, self.image_screen_rect(vp_rect), &self.base_rgba)
        {
            let iw = img.width() as f32;
            let ih = img.height() as f32;
            let x0 = r[0].min(r[2]).clamp(0.0, iw);
            let y0 = r[1].min(r[3]).clamp(0.0, ih);
            let x1 = r[0].max(r[2]).clamp(0.0, iw);
            let y1 = r[1].max(r[3]).clamp(0.0, ih);
            let sx0 = img_rect.min.x + (x0 / iw) * img_rect.width();
            let sy0 = img_rect.min.y + (y0 / ih) * img_rect.height();
            let sx1 = img_rect.min.x + (x1 / iw) * img_rect.width();
            let sy1 = img_rect.min.y + (y1 / ih) * img_rect.height();
            let srect = Rect::from_min_max(Pos2::new(sx0, sy0), Pos2::new(sx1, sy1));

            painter.rect_filled(
                srect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0x00, 0x8b, 0xff, 0x18),
            );
            painter.rect_stroke(
                srect,
                CornerRadius::ZERO,
                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(0x00, 0x8b, 0xff, 0xbf)),
                StrokeKind::Middle,
            );

            let pw = (x1 - x0).round() as u32;
            let ph = (y1 - y0).round() as u32;
            if pw > 2 && ph > 2 {
                // Dimensions badge + floating Crop toolbar
                let bar_pos = Pos2::new(
                    srect.min.x.clamp(vp_rect.min.x + 4.0, vp_rect.max.x - 240.0),
                    (srect.max.y + 6.0).min(vp_rect.max.y - 34.0),
                );
                Area::new(Id::new("crop_floating_bar"))
                    .fixed_pos(bar_pos)
                    .order(Order::Foreground)
                    .show(ctx, |ui| {
                        Frame::popup(ui.style())
                            .fill(Color32::from_rgba_unmultiplied(0x2c, 0x2c, 0x2c, 0xd8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(format!("{pw} x {ph}"));
                                    if ui.small_button("Crop").on_hover_text("Enter").clicked() {
                                        self.apply_crop();
                                    }
                                    if ui.small_button("Copy").on_hover_text("Ctrl+C").clicked() {
                                        self.copy_to_clipboard();
                                    }
                                    if ui.small_button("Del").on_hover_text("Delete").clicked() {
                                        self.apply_delete_selection();
                                    }
                                    if ui.small_button("Inpaint").on_hover_text("Insert").clicked() {
                                        self.apply_insert_selection();
                                    }
                                    if ui.small_button("X").on_hover_text("Hide crop tool").clicked() {
                                        self.crop_img_rect = None;
                                    }
                                });
                            });
                    });
            }
            let _ = ui;
        }
    }

    fn draw_nav_arrows(&mut self, _ui: &mut Ui, ctx: &Context, vp_rect: Rect) {
        if self.files.len() <= 1 {
            return;
        }
        let hover = ctx.input(|i| i.pointer.hover_pos());
        let show_left = !self.config.auto_hide_prev_next
            || hover.map(|p| p.x < vp_rect.min.x + 70.0 && vp_rect.contains(p)).unwrap_or(false);
        let show_right = !self.config.auto_hide_prev_next
            || hover.map(|p| p.x > vp_rect.max.x - 70.0 && vp_rect.contains(p)).unwrap_or(false);

        if show_left {
            Area::new(Id::new("nav_left"))
                .fixed_pos(Pos2::new(vp_rect.min.x + 12.0, vp_rect.center().y - 20.0))
                .order(Order::Middle)
                .show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                    let bg = if resp.hovered() {
                        Color32::from_rgba_unmultiplied(44, 50, 66, 235)
                    } else {
                        Color32::from_rgba_unmultiplied(24, 27, 36, 195)
                    };
                    let rim = if resp.hovered() {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 135)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 48)
                    };
                    ui.painter().circle_filled(r.center(), 18.0, bg);
                    ui.painter().circle_stroke(r.center(), 18.0, Stroke::new(1.1_f32, rim));
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, "<", FontId::proportional(16.0), Color32::WHITE);
                    if resp.on_hover_text("Previous image (Left)").clicked() {
                        self.step_prev();
                    }
                });
        }
        if show_right {
            Area::new(Id::new("nav_right"))
                .fixed_pos(Pos2::new(vp_rect.max.x - 50.0, vp_rect.center().y - 20.0))
                .order(Order::Middle)
                .show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                    let bg = if resp.hovered() {
                        Color32::from_rgba_unmultiplied(44, 50, 66, 235)
                    } else {
                        Color32::from_rgba_unmultiplied(24, 27, 36, 195)
                    };
                    let rim = if resp.hovered() {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 135)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 48)
                    };
                    ui.painter().circle_filled(r.center(), 18.0, bg);
                    ui.painter().circle_stroke(r.center(), 18.0, Stroke::new(1.1_f32, rim));
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, ">", FontId::proportional(16.0), Color32::WHITE);
                    if resp.on_hover_text("Next image (Right)").clicked() {
                        self.step_next();
                    }
                });
        }
    }

    fn draw_top_bar(&mut self, ctx: &Context, screen_rect: Rect) {
        let total_w = (screen_rect.width() - 2.0).max(80.0);
        let ultra_narrow = total_w < 170.0;
        let narrow = total_w < 270.0;
        let bar_h = if ultra_narrow { 20.0 } else { 24.0 };
        let bar_rect = Rect::from_min_max(
            Pos2::new(screen_rect.min.x + 1.0, screen_rect.min.y + 1.0),
            Pos2::new(screen_rect.max.x - 1.0, screen_rect.min.y + 1.0 + bar_h),
        );
        let bg = if self.is_transparent_overlay() {
            let a = (self.config.bar_opacity.clamp(0.45, 1.0) * 255.0).round() as u8;
            if self.config.dark_mode {
                Color32::from_rgba_unmultiplied(0x20, 0x22, 0x28, a)
            } else {
                Color32::from_rgba_unmultiplied(0xf4, 0xf4, 0xf7, a)
            }
        } else {
            self.bar_bg_color()
        };
        let fg = self.fg_color();
        let title = self.title_summary();
        let is_macos_style = cfg!(target_os = "macos");

        Area::new(Id::new("top_bar"))
            .fixed_pos(bar_rect.min)
            .order(Order::Middle)
            .show(ctx, |ui| {
                ui.set_clip_rect(bar_rect);
                Frame::NONE
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 24)))
                    .show(ui, |ui| {
                    ui.set_min_size(bar_rect.size());
                    ui.set_max_size(bar_rect.size());
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = if ultra_narrow { 2.0 } else { 4.0 };
                        ui.add_space(6.0);

                        if is_macos_style {
                            // Native macOS-style traffic light dots on left: Close, Minimize, Fullscreen
                            let lights_sz = if ultra_narrow { 9.0 } else { 11.0 };
                            let gap = if ultra_narrow { 4.0 } else { 6.0 };
                            let dots = [
                                (Color32::from_rgb(0xFF, 0x5F, 0x57), "Close (Alt+F4)", 0),
                                (Color32::from_rgb(0xFF, 0xBD, 0x2E), "Minimize", 1),
                                (Color32::from_rgb(0x28, 0xC8, 0x40), "Fullscreen (F11)", 2),
                            ];
                            for (i, (col, tip, action)) in dots.into_iter().enumerate() {
                                if i > 0 {
                                    ui.add_space(gap - 2.0);
                                }
                                let (dr, dresp) = ui.allocate_exact_size(
                                    Vec2::splat(lights_sz),
                                    Sense::click(),
                                );
                                let fill = if dresp.hovered() {
                                    col
                                } else {
                                    col.linear_multiply(0.92)
                                };
                                ui.painter().circle_filled(dr.center(), lights_sz * 0.5, fill);
                                ui.painter().circle_stroke(
                                    dr.center(),
                                    lights_sz * 0.5,
                                    Stroke::new(0.6_f32, Color32::from_black_alpha(65)),
                                );
                                if dresp.hovered() {
                                    let sym = match action {
                                        0 => "x",
                                        1 => "-",
                                        _ => "+",
                                    };
                                    ui.painter().text(
                                        dr.center(),
                                        Align2::CENTER_CENTER,
                                        sym,
                                        FontId::proportional(8.5),
                                        Color32::from_black_alpha(190),
                                    );
                                }
                                let dresp = dresp.on_hover_text(tip);
                                if dresp.clicked() {
                                    match action {
                                        0 => ctx.send_viewport_cmd(ViewportCommand::Close),
                                        1 => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                                        _ => self.toggle_fullscreen(ctx),
                                    }
                                }
                            }
                            ui.add_space(4.0);
                        }

                        if !ultra_narrow {
                            let (lr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            draw_picasa_rebirth_logo(ui.painter(), lr.center(), 7.0, 240);
                        }

                        let right_reserve = if is_macos_style {
                            let left_used = if ultra_narrow { 48.0 } else { 82.0 };
                            let right_used = if ultra_narrow { 90.0 } else { 142.0 };
                            left_used + right_used
                        } else if ultra_narrow {
                            122.0
                        } else if narrow {
                            168.0
                        } else {
                            272.0
                        };
                        let drag_w = (total_w - right_reserve).max(12.0);
                        let (title_rect, title_resp) =
                            ui.allocate_exact_size(Vec2::new(drag_w, bar_h - 2.0), Sense::click_and_drag());
                        if !narrow {
                            ui.painter().text(
                                Pos2::new(title_rect.min.x + 2.0, title_rect.center().y),
                                Align2::LEFT_CENTER,
                                &title,
                                FontId::proportional(11.5),
                                fg,
                            );
                        } else {
                            ui.painter().text(
                                title_rect.center(),
                                Align2::CENTER_CENTER,
                                "::",
                                FontId::proportional(11.0),
                                fg.linear_multiply(0.75),
                            );
                        }
                        let title_resp = title_resp.on_hover_text(&title);
                        if title_resp.drag_started_by(egui::PointerButton::Primary) {
                            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        }
                        if title_resp.double_clicked() {
                            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
                        }
                        if title_resp.secondary_clicked() {
                            self.show_context_menu = true;
                            if let Some(p) = ctx.input(|i| i.pointer.interact_pos()) {
                                self.context_menu_pos = p;
                            }
                        }

                        // Window control buttons (responsive down to 120px narrow strip)
                        let pass_lbl = if ultra_narrow {
                            if self.click_through { "P*" } else { "\\" }
                        } else if self.click_through {
                            "Pass*"
                        } else {
                            "Pass"
                        };
                        let pass_w = if ultra_narrow { 20.0 } else { 40.0 };
                        if ui
                            .add_sized([pass_w, 18.0], egui::Button::new(pass_lbl).frame(true))
                            .on_hover_text("Hand control to app behind (press \\ to toggle & return)")
                            .clicked()
                        {
                            self.toggle_click_through(ctx);
                        }
                        let ghost_lbl = if self.config.overlay_opacity < 0.99 {
                            format!("{}%", (self.config.overlay_opacity * 100.0).round() as i32)
                        } else if ultra_narrow {
                            "Gh".to_string()
                        } else {
                            "Ghost".to_string()
                        };
                        let ghost_w = if ultra_narrow { 30.0 } else if narrow { 36.0 } else { 42.0 };
                        if ui
                            .add_sized([ghost_w, 18.0], egui::Button::new(ghost_lbl).frame(true))
                            .on_hover_text("Toggle semi-translucent Ghost overlay for video compare (Alt+G / Alt+Up/Down)")
                            .clicked()
                        {
                            self.toggle_ghost_compare(ctx);
                        }
                        let pin_lbl = if ultra_narrow {
                            if self.config.always_on_top { "T*" } else { "T" }
                        } else if self.config.always_on_top {
                            "Top*"
                        } else {
                            "Top"
                        };
                        let pin_w = if ultra_narrow { 22.0 } else { 36.0 };
                        if ui
                            .add_sized([pin_w, 18.0], egui::Button::new(pin_lbl).frame(true))
                            .on_hover_text("Strict Always on top over fullscreen apps (F4)")
                            .clicked()
                        {
                            let next = !self.config.always_on_top;
                            self.set_always_on_top(ctx, next);
                        }

                        if !is_macos_style {
                            let full_lbl = if ultra_narrow {
                                if self.fullscreen { "W" } else { "F" }
                            } else if self.fullscreen {
                                "Win"
                            } else {
                                "Full"
                            };
                            let full_w = if ultra_narrow { 20.0 } else { 30.0 };
                            if ui
                                .add_sized([full_w, 18.0], egui::Button::new(full_lbl).frame(false))
                                .on_hover_text("Fullscreen (F11)")
                                .clicked()
                            {
                                self.toggle_fullscreen(ctx);
                            }
                            if !narrow {
                                if ui.add_sized([20.0, 18.0], egui::Button::new("_").frame(false)).on_hover_text("Minimize").clicked() {
                                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                                }
                                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                                let max_lbl = if is_max { "[]" } else { "[ ]" };
                                if ui.add_sized([22.0, 18.0], egui::Button::new(max_lbl).frame(false)).on_hover_text("Maximize").clicked() {
                                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
                                }
                            }
                            let close_w = if ultra_narrow { 18.0 } else { 22.0 };
                            if ui.add_sized([close_w, 18.0], egui::Button::new("X").frame(false)).on_hover_text("Close (Alt+F4)").clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                        }
                    });
                });
            });
    }

    fn draw_toolbar(&mut self, ctx: &Context, screen_rect: Rect, top_bar_h: f32) {
        let bar_rect = Rect::from_min_max(
            Pos2::new(screen_rect.min.x + 1.0, screen_rect.min.y + top_bar_h + 1.0),
            Pos2::new(screen_rect.max.x - 1.0, screen_rect.min.y + top_bar_h + 32.0),
        );
        let bg = self.bar_bg_color();
        let tb = self.config.toolbar.clone();
        let vp_rect = Rect::from_min_max(
            Pos2::new(screen_rect.min.x, screen_rect.min.y + top_bar_h + 32.0),
            screen_rect.max,
        );

        Area::new(Id::new("toolbar_area"))
            .fixed_pos(bar_rect.min)
            .order(Order::Middle)
            .show(ctx, |ui| {
                Frame::NONE.fill(bg).show(ui, |ui| {
                    ui.set_min_size(bar_rect.size());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        ui.add_space(4.0);
                        if tb.open && ui.small_button("Open").on_hover_text("Open (Ctrl+O)").clicked() {
                            self.open_file_dialog();
                        }
                        if tb.save && ui.small_button("Save").on_hover_text("Save (Ctrl+S)").clicked() {
                            self.save_current(false, false);
                        }
                        if tb.save_as && ui.small_button("SaveAs").on_hover_text("Save as (Ctrl+Alt+S)").clicked() {
                            self.save_current(true, false);
                        }
                        if tb.delete && ui.small_button("Del").on_hover_text("Delete (Del)").clicked() {
                            self.request_delete(false);
                        }
                        if tb.print && ui.small_button("Print").on_hover_text("Print preview (Ctrl+P)").clicked() {
                            self.print_preview.open = !self.print_preview.open;
                        }
                        if tb.reset && ui.small_button("Reset").on_hover_text("Reset (Ctrl+Z)").clicked() {
                            self.reset_all();
                        }
                        if tb.crop && ui.small_button("Crop").on_hover_text("Select crop area (Ctrl+A / Enter)").clicked() {
                            if self.crop_img_rect.is_some() {
                                self.apply_crop();
                            } else {
                                self.select_all(vp_rect);
                            }
                        }
                        if tb.copy && ui.small_button("Copy").on_hover_text("Copy (Ctrl+C)").clicked() {
                            self.copy_to_clipboard();
                        }
                        if tb.paste && ui.small_button("Paste").on_hover_text("Paste (Ctrl+V)").clicked() {
                            self.paste_from_clipboard();
                        }
                        if tb.rotate_left && ui.small_button("RotL").on_hover_text("Rotate Left (Ctrl+Left)").clicked() {
                            self.apply_rotate(false);
                        }
                        if tb.rotate_right && ui.small_button("RotR").on_hover_text("Rotate Right (Ctrl+Right)").clicked() {
                            self.apply_rotate(true);
                        }
                        if tb.resize && ui.small_button("Resize").on_hover_text("Resize (Ctrl+R)").clicked() {
                            self.show_resize_window = !self.show_resize_window;
                        }
                        if tb.color && ui.small_button("Color").on_hover_text("Color adjustment").clicked() {
                            self.show_color_window = !self.show_color_window;
                        }
                        if tb.info && ui.small_button("Info").on_hover_text("View image information (Ctrl+I)").clicked() {
                            self.show_metadata_window = !self.show_metadata_window;
                        }
                        if tb.maps && ui.small_button("Maps").on_hover_text("View on Google Maps (Shift+I)").clicked() {
                            if let Some((lat, lon)) = self.metadata.gps_lat_lon {
                                platform::open_url(&format!("https://www.google.com/maps/search/?api=1&query={lat},{lon}"));
                            } else {
                                self.notify("No GPS metadata");
                            }
                        }
                        if tb.always_on_top {
                            let pin_lbl = if self.config.always_on_top { "Unpin" } else { "Pin" };
                            if ui.small_button(pin_lbl).on_hover_text("Always on top (F4)").clicked() {
                                let next = !self.config.always_on_top;
                                self.set_always_on_top(ctx, next);
                            }
                        }
                        if tb.background && ui.small_button("BG").on_hover_text("Cycle background (F6/F7/F8)").clicked() {
                            let next = match self.config.background {
                                BackgroundMode::Black => BackgroundMode::White,
                                BackgroundMode::White => BackgroundMode::Transparent,
                                _ => BackgroundMode::Black,
                            };
                            self.set_background_mode(next);
                        }
                        if tb.slideshow {
                            let sl_lbl = if self.slideshow_active { "Stop" } else { "Slide" };
                            if ui.small_button(sl_lbl).on_hover_text("Slideshow (Space)").clicked() {
                                self.slideshow_active = !self.slideshow_active;
                                self.last_slide_tick = Instant::now();
                            }
                        }
                        if tb.menu && ui.small_button("Menu").on_hover_text("Menu (Right click)").clicked() {
                            self.show_context_menu = !self.show_context_menu;
                            self.context_menu_pos = Pos2::new(bar_rect.max.x - 240.0, bar_rect.max.y);
                        }
                    });
                });
            });
    }

    fn get_or_load_thumb(&mut self, _ctx: &Context, path: &PathBuf) -> Option<TextureHandle> {
        if let Some(entry) = self.thumb_cache.get(path) {
            return entry.clone();
        }
        self.request_thumbnail_async(path);
        None
    }

    fn draw_thumbnails_strip(&mut self, ctx: &Context, screen_rect: Rect, thumb_h: f32) {
        let strip_rect = Rect::from_min_max(
            Pos2::new(screen_rect.min.x + 1.0, screen_rect.max.y - thumb_h),
            Pos2::new(screen_rect.max.x - 1.0, screen_rect.max.y - 1.0),
        );
        let bg = self.bar_bg_color();
        let ts = self.config.thumbnail_size;
        let cur_idx = self.ring.current();
        let paths = self.files.clone();
        let animate_thumbs = self.config.thumbnail_animations;
        let active_p = if animate_thumbs {
            let t = (self.thumb_active_started.elapsed().as_secs_f64() / 0.24).clamp(0.0, 1.0);
            picasa_ease_exp(t) as f32
        } else {
            1.0
        };
        let need_scroll_sync = self.last_thumb_scroll_idx != Some(cur_idx);
        let time_s = ctx.input(|i| i.time) as f32;
        let mut clicked_idx = None;

        Area::new(Id::new("thumb_strip"))
            .fixed_pos(strip_rect.min)
            .order(Order::Middle)
            .show(ctx, |ui| {
                Frame::NONE
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 26)))
                    .show(ui, |ui| {
                    ui.set_min_size(strip_rect.size());
                    ui.set_max_size(strip_rect.size());
                    egui::ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.add_space(6.0);
                            for (idx, p) in paths.iter().enumerate() {
                                let is_cur = idx == cur_idx;
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(ts, ts + 10.0),
                                    Sense::click(),
                                );
                                let scale_boost = if is_cur {
                                    1.0 + 0.08 * active_p
                                } else if resp.hovered() && animate_thumbs {
                                    1.04
                                } else {
                                    1.0
                                };
                                let frame_rect = Rect::from_center_size(
                                    rect.center(),
                                    Vec2::new(ts * scale_boost, (ts + 2.0) * scale_boost),
                                );
                                let border = if is_cur {
                                    Stroke::new(2.5_f32, Color32::from_rgb(21, 188, 202))
                                } else if resp.hovered() {
                                    Stroke::new(1.5_f32, Color32::from_gray(165))
                                } else {
                                    Stroke::new(1.0_f32, Color32::from_gray(90))
                                };
                                ui.painter().rect_stroke(
                                    frame_rect,
                                    CornerRadius::same(4),
                                    border,
                                    StrokeKind::Inside,
                                );

                                if let Some(tex) = self.get_or_load_thumb(ctx, p) {
                                    let (fade_alpha, pop) = if animate_thumbs {
                                        let elapsed = self
                                            .thumb_reveal
                                            .get(p)
                                            .map(|t| t.elapsed().as_secs_f64())
                                            .unwrap_or(1.0);
                                        let rt = (elapsed / 0.22).clamp(0.0, 1.0);
                                        let a = (picasa_smoothstep(rt) * 255.0).round() as u8;
                                        let pop_s = 0.90 + 0.10 * picasa_ease_exp(rt) as f32;
                                        (a, pop_s)
                                    } else {
                                        (255u8, 1.0)
                                    };
                                    let img_size = tex.size_vec2();
                                    let scale = ((ts - 8.0) / img_size.x).min((ts - 8.0) / img_size.y);
                                    let draw_sz = img_size * scale * scale_boost * pop;
                                    let r = Rect::from_center_size(rect.center(), draw_sz);
                                    ui.painter().image(
                                        tex.id(),
                                        r,
                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                        Color32::from_white_alpha(fade_alpha),
                                    );
                                } else {
                                    // Shimmer loading slot while background thumbnail worker decodes
                                    let pulse = if animate_thumbs {
                                        ((time_s * 5.0 + idx as f32 * 0.55).sin() * 0.5 + 0.5) * 45.0
                                    } else {
                                        18.0
                                    };
                                    let card = frame_rect.shrink(5.0);
                                    ui.painter().rect_filled(
                                        card,
                                        CornerRadius::same(3),
                                        Color32::from_gray(52 + pulse as u8),
                                    );
                                }

                                if is_cur && need_scroll_sync {
                                    if animate_thumbs {
                                        ui.scroll_to_rect_animation(
                                            rect,
                                            Some(egui::Align::Center),
                                            egui::style::ScrollAnimation {
                                                points_per_second: 1800.0,
                                                duration: egui::Rangef::new(0.16, 0.30),
                                            },
                                        );
                                    } else {
                                        ui.scroll_to_rect(rect, Some(egui::Align::Center));
                                    }
                                }

                                if resp.clicked() {
                                    clicked_idx = Some(idx);
                                }
                            }
                        });
                    });
                });
            });

        self.last_thumb_scroll_idx = Some(cur_idx);
        if let Some(idx) = clicked_idx {
            self.select_index(idx);
        }
    }

    fn draw_info_overlay(&mut self, ctx: &Context, vp_rect: Rect) {
        let card_bg = if self.config.dark_mode {
            Color32::from_rgba_unmultiplied(24, 27, 35, 228)
        } else {
            Color32::from_rgba_unmultiplied(246, 247, 251, 234)
        };
        let mut hide_now = false;
        Area::new(Id::new("info_overlay"))
            .fixed_pos(Pos2::new(vp_rect.min.x + 14.0, vp_rect.min.y + 14.0))
            .order(Order::Middle)
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .fill(card_bg)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 58)))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if !self.metadata.file_name.is_empty() {
                                ui.strong(&self.metadata.file_name);
                                if self.metadata.width > 0 {
                                    ui.weak(format!("{}×{}", self.metadata.width, self.metadata.height));
                                }
                            } else {
                                ui.strong("Info");
                            }
                            ui.add(
                                egui::TextEdit::singleline(&mut self.info_edit_text)
                                    .hint_text("Caption / notes...")
                                    .desired_width(140.0),
                            );
                            if ui
                                .small_button("×")
                                .on_hover_text("Turn off Info overlay (Ctrl+D)")
                                .clicked()
                            {
                                hide_now = true;
                            }
                        });
                    });
            });
        if hide_now {
            self.config.show_info_bar = false;
            self.config.save();
        }
    }

    fn draw_context_menu(&mut self, ctx: &Context) {
        let mut close_menu = false;
        let vp_rect = ctx.screen_rect();
        let pos = Pos2::new(
            self.context_menu_pos.x.min((vp_rect.max.x - 260.0).max(8.0)),
            self.context_menu_pos.y.min((vp_rect.max.y - 450.0).max(8.0)),
        );

        let menu_bg = if self.config.dark_menu {
            Color32::from_rgba_unmultiplied(24, 27, 35, 244)
        } else {
            Color32::from_rgba_unmultiplied(248, 249, 252, 248)
        };
        let menu_border = if self.config.dark_menu {
            Color32::from_rgba_unmultiplied(255, 255, 255, 55)
        } else {
            Color32::from_rgb(0xB8, 0xBE, 0xCA)
        };

        let menu_resp = Area::new(Id::new("opv_context_menu"))
            .fixed_pos(pos)
            .order(Order::Middle)
            .show(ctx, |ui| {
                Frame::menu(ui.style())
                    .fill(menu_bg)
                    .corner_radius(CornerRadius::same(12))
                    .stroke(Stroke::new(1.1_f32, menu_border))
                    .inner_margin(egui::Margin::symmetric(6, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(256.0);
                        ui.horizontal(|ui| {
                            ui.add_space(4.0);
                            let (lr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            draw_picasa_rebirth_logo(ui.painter(), lr.center(), 7.5, 250);
                            ui.strong("Picasa Rebirth");
                            ui.weak("· Community");
                        });
                        ui.separator();
                    if menu_row(ui, "Copy to clipboard", "Ctrl+C") {
                        self.copy_to_clipboard();
                        close_menu = true;
                    }
                    if menu_row(ui, "Paste clipboard", "Ctrl+V") {
                        self.paste_from_clipboard();
                        close_menu = true;
                    }
                    ui.separator();
                    if menu_row(ui, "Open", "Ctrl+O") {
                        self.open_file_dialog();
                        close_menu = true;
                    }
                    if menu_row(ui, "Save", "Ctrl+S") {
                        self.save_current(false, false);
                        close_menu = true;
                    }
                    if menu_row(ui, "Save as", "Ctrl+Alt+S") {
                        self.save_current(true, false);
                        close_menu = true;
                    }
                    if self.crop_img_rect.is_some()
                        && menu_row(ui, "Save selection as (PNG)", "Ctrl+Shift+S")
                    {
                        self.save_current(true, true);
                        close_menu = true;
                    }
                    if menu_row(ui, "Open with", "Ctrl+E") {
                        if let Some(p) = self.current_file() {
                            platform::open_with_system(p);
                        }
                        close_menu = true;
                    }
                    if menu_row(ui, "Show in folder", "Ctrl+F") {
                        if let Some(p) = self.current_file() {
                            platform::show_in_folder(p);
                        }
                        close_menu = true;
                    }
                    if menu_row(ui, "Use as wallpaper", "Ctrl+B") {
                        if let Some(p) = self.current_file().cloned() {
                            let _ = platform::set_desktop_wallpaper(&p);
                        }
                        close_menu = true;
                    }
                    if menu_row(ui, "Delete", "Del / Shift+Del") {
                        self.request_delete(false);
                        close_menu = true;
                    }
                    ui.separator();

                    ui.menu_button("Crop selection (Enter)", |ui| {
                        if menu_row(ui, "Apply crop", "Enter") {
                            self.apply_crop();
                            close_menu = true;
                        }
                        if menu_row(ui, "Select window area", "Ctrl+A") {
                            self.select_all(vp_rect);
                            close_menu = true;
                        }
                        if self.crop_img_rect.is_some() && menu_row(ui, "Clear selection", "Esc") {
                            self.crop_img_rect = None;
                            close_menu = true;
                        }
                        ui.separator();
                        for (label, aspect) in CROP_PRESETS {
                            if ui.button(*label).clicked() {
                                self.crop_aspect = *aspect;
                                self.select_all(vp_rect);
                                close_menu = true;
                            }
                        }
                    });

                    ui.menu_button("Rotate image", |ui| {
                        if menu_row(ui, "Left", "Ctrl+Left") {
                            self.apply_rotate(false);
                            close_menu = true;
                        }
                        if menu_row(ui, "Right", "Ctrl+Right") {
                            self.apply_rotate(true);
                            close_menu = true;
                        }
                        if menu_row(ui, "Mirror horizontal", "Shift+Right") {
                            self.apply_mirror(true);
                            close_menu = true;
                        }
                        if menu_row(ui, "Mirror vertical", "Shift+Down") {
                            self.apply_mirror(false);
                            close_menu = true;
                        }
                        ui.separator();
                        let mut ang = self.free_rotate_angle as f32;
                        if ui
                            .add(egui::Slider::new(&mut ang, -45.0..=45.0).text("deg (Alt+L/R)"))
                            .changed()
                        {
                            let delta = ang as f64 - self.free_rotate_angle;
                            self.free_rotate_step(delta);
                        }
                    });

                    if menu_row(ui, "Resize image", "Ctrl+R") {
                        self.show_resize_window = true;
                        close_menu = true;
                    }
                    if menu_row(ui, "Color adjustment", "") {
                        self.show_color_window = true;
                        close_menu = true;
                    }
                    ui.separator();

                    ui.menu_button("Slideshow", |ui| {
                        let lbl = if self.slideshow_active {
                            "Stop slideshow"
                        } else {
                            "Start slideshow"
                        };
                        if menu_row(ui, lbl, "Space") {
                            self.slideshow_active = !self.slideshow_active;
                            self.last_slide_tick = Instant::now();
                            close_menu = true;
                        }
                        ui.separator();
                        for sec in [0.1f32, 0.5, 1.0, 3.0, 5.0, 10.0, 20.0, 30.0] {
                            let checked = (self.config.slide_time_sec - sec).abs() < 0.01;
                            if ui.selectable_label(checked, format!("{sec}s")).clicked() {
                                self.config.slide_time_sec = sec;
                                self.config.save();
                                close_menu = true;
                            }
                        }
                        ui.separator();
                        if ui.checkbox(&mut self.config.zoom_effect, "Zoom effect").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.loop_images, "Infinite loop").changed() {
                            self.ring.infinite_loop = self.config.loop_images;
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.random_order, "Random").changed() {
                            self.ring.set_random(self.config.random_order);
                            self.config.save();
                        }
                    });

                    ui.separator();
                    ui.menu_button("Background & PNG transparency", |ui| {
                        if menu_row(ui, "Ghost video compare (45% + On Top)", "Alt+G") {
                            self.toggle_ghost_compare(ctx);
                            close_menu = true;
                        }
                        let mut pct = (self.config.overlay_opacity * 100.0).round() as i32;
                        if ui
                            .add(egui::Slider::new(&mut pct, 10..=100).text("Window opacity %"))
                            .changed()
                        {
                            self.set_overlay_opacity(ctx, pct as f32 / 100.0);
                        }
                        ui.horizontal(|ui| {
                            for preset in [25, 45, 65, 85, 100] {
                                if ui.small_button(format!("{preset}%")).clicked() {
                                    self.set_overlay_opacity(ctx, preset as f32 / 100.0);
                                }
                            }
                        });
                        ui.separator();
                        if menu_row(ui, "Auto-remove background (PNG)", "") {
                            self.auto_remove_background();
                            close_menu = true;
                        }
                        let mut tol = self.bg_tolerance as u32;
                        if ui
                            .add(egui::Slider::new(&mut tol, 0..=80).text("Color tolerance"))
                            .changed()
                        {
                            self.bg_tolerance = tol as u8;
                        }
                        if menu_row(ui, "Transparent background (window)", "F8") {
                            self.set_background_mode(BackgroundMode::Transparent);
                            close_menu = true;
                        }
                        if menu_row(ui, "Black background", "F6") {
                            self.set_background_mode(BackgroundMode::Black);
                            close_menu = true;
                        }
                        if menu_row(ui, "White background", "F7") {
                            self.set_background_mode(BackgroundMode::White);
                            close_menu = true;
                        }
                        ui.separator();
                        ui.weak("Brushes:");
                        ui.small("Ctrl+Alt+Click: Color-key -> transparent PNG");
                        ui.small("Ctrl+Shift+Drag: Eraser -> transparent PNG");
                        ui.small("Ctrl+Alt+Shift+Click: Pick fill color");
                        let mut esz = self.config.eraser_size[0];
                        if ui
                            .add(egui::Slider::new(&mut esz, 1..=256).text("Eraser px"))
                            .changed()
                        {
                            self.config.eraser_size = [esz, esz];
                            self.config.save();
                        }
                        let mut rsz = self.config.remover_size[0];
                        if ui
                            .add(egui::Slider::new(&mut rsz, 1..=32).text("Key sample px"))
                            .changed()
                        {
                            self.config.remover_size = [rsz, rsz];
                            self.config.save();
                        }
                    });
                    if menu_row(ui, "Black background", "F6") {
                        self.set_background_mode(BackgroundMode::Black);
                        close_menu = true;
                    }
                    if menu_row(ui, "White background", "F7") {
                        self.set_background_mode(BackgroundMode::White);
                        close_menu = true;
                    }
                    if menu_row(ui, "Transparent background", "F8") {
                        self.set_background_mode(BackgroundMode::Transparent);
                        close_menu = true;
                    }
                    ui.separator();

                    ui.menu_button("Border style (F12)", |ui| {
                        for st in [
                            BorderStyle::SolidWindow,
                            BorderStyle::Minimal,
                            BorderStyle::AutoHide,
                            BorderStyle::SystemDefault,
                        ] {
                            if ui.selectable_label(self.config.border_style == st, st.label()).clicked() {
                                self.config.border_style = st;
                                let dec = !self.fullscreen && st == BorderStyle::SystemDefault;
                                ctx.send_viewport_cmd(ViewportCommand::Decorations(dec));
                                self.topmost_promote_frames = 3;
                                self.notify(format!("Border style: {}", st.label()));
                                self.config.save();
                                close_menu = true;
                            }
                        }
                        ui.separator();
                        let mut rounded = self.config.corner_radius > 0;
                        if ui.checkbox(&mut rounded, "Rounded corners").changed() {
                            self.config.corner_radius = if rounded { 8 } else { 0 };
                            self.config.save();
                        }
                        if ui
                            .add(egui::Slider::new(&mut self.config.border_width, 1.0..=6.0).step_by(0.5).text("Border width px"))
                            .changed()
                        {
                            self.config.save();
                        }
                        let mut bar_pct = (self.config.bar_opacity * 100.0).round() as i32;
                        if ui
                            .add(egui::Slider::new(&mut bar_pct, 30..=100).text("UI & border opacity %"))
                            .changed()
                        {
                            self.config.bar_opacity = bar_pct as f32 / 100.0;
                            self.config.save();
                        }
                    });

                    ui.menu_button("Information displayed", |ui| {
                        if menu_row(ui, "View image information", "Ctrl+I") {
                            self.show_metadata_window = true;
                            close_menu = true;
                        }
                        ui.separator();
                        if ui.checkbox(&mut self.config.show_app_name, "Short app name").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_scale, "Zoom level").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_filename, "Filename").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_date, "Date taken").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_time, "Time taken").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_dimensions, "Pixel dimensions").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_filesize, "File size").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_info_bar, "Image description (Ctrl+D)").changed() {
                            self.config.save();
                        }
                    });

                    ui.menu_button("More settings", |ui| {
                        if ui.button("Configure toolbar").clicked() {
                            self.show_toolbar_config = true;
                            close_menu = true;
                        }
                        if ui.checkbox(&mut self.config.show_toolbar, "Show toolbar (Ctrl+1)").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.show_thumbnails, "Show thumbnails (Ctrl+2)").changed() {
                            self.config.save();
                        }
                        if ui
                            .checkbox(&mut self.config.auto_hide_thumbnails, "Auto hide thumbnails (Ctrl+3)")
                            .changed()
                        {
                            self.config.save();
                        }
                        if ui
                            .checkbox(
                                &mut self.config.thumbnail_animations,
                                "Animate thumbnail loading & filmstrip",
                            )
                            .changed()
                        {
                            self.config.save();
                        }
                        ui.menu_button("Window color theme", |ui| {
                            let tm = self.config.theme_mode();
                            if ui.selectable_label(tm == ThemeMode::Dark, "Dark mode (Ctrl+F6)").clicked() {
                                self.set_theme_mode(ThemeMode::Dark);
                                close_menu = true;
                            }
                            if ui.selectable_label(tm == ThemeMode::Light, "Light mode (Ctrl+F7)").clicked() {
                                self.set_theme_mode(ThemeMode::Light);
                                close_menu = true;
                            }
                            if ui.selectable_label(tm == ThemeMode::Mixed, "Mixed mode").clicked() {
                                self.set_theme_mode(ThemeMode::Mixed);
                                close_menu = true;
                            }
                        });
                        ui.menu_button("Max step/s", |ui| {
                            for hz in [20u32, 10, 5, 2, 1] {
                                if ui.selectable_label(self.config.max_step_hz == hz, format!("{hz}Hz")).clicked() {
                                    self.config.max_step_hz = hz;
                                    self.config.save();
                                }
                            }
                        });
                        if ui.button("Viewer color correction").clicked() {
                            self.show_viewer_color_window = true;
                            close_menu = true;
                        }
                        ui.add(egui::Slider::new(&mut self.config.jpeg_quality, 10..=100).text("JPEG quality"));
                        if menu_row(ui, "Edit keyboard shortcuts", "Ctrl+K") {
                            self.keymap_editor_open = true;
                            close_menu = true;
                        }
                        if menu_row(ui, "Batch script / Macro", "Ctrl+M") {
                            self.show_macro_window = true;
                            close_menu = true;
                        }
                        if menu_row(ui, "Make GIF animation", "Ctrl+G") {
                            self.gif_maker.open = true;
                            close_menu = true;
                        }
                        if menu_row(ui, "Noise removal", "Ctrl+N") {
                            self.apply_noise_removal();
                            close_menu = true;
                        }
                        if menu_row(ui, "Show config file", "Shift+F2") {
                            self.config_editor_text =
                                serde_json::to_string_pretty(&self.config).unwrap_or_default();
                            self.show_config_window = true;
                            close_menu = true;
                        }
                        if menu_row(ui, "Open config folder", "Ctrl+F2") {
                            platform::show_in_folder(&crate::config::AppConfig::config_path());
                            close_menu = true;
                        }
                        if menu_row(ui, "Release notes", "Ctrl+F1") {
                            self.show_release_notes = true;
                            close_menu = true;
                        }
                        ui.separator();
                        if ui.checkbox(&mut self.config.natural_sort, "Sort images naturally").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.fit_window, "Move/zoom entire window (F3)").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.always_on_top, "Always on top (F4)").changed() {
                            let next = self.config.always_on_top;
                            self.set_always_on_top(ctx, next);
                        }
                        if ui.checkbox(&mut self.config.remember_size, "Remember size").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.remember_position, "Remember position").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.remember_fullscreen, "Remember full screen").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.remember_bg, "Remember background").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.wheel_step, "Switch images with mouse wheel").changed() {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.stretch, "Open small images outstretched").changed() {
                            self.update_fit_zoom();
                            self.config.save();
                        }
                        if ui
                            .checkbox(&mut self.config.smooth_animations, "Smooth Picasa zoom & slide transitions")
                            .changed()
                        {
                            self.config.save();
                        }
                        if ui.checkbox(&mut self.config.exit_by_escape, "Exit by Esc").changed() {
                            self.config.save();
                        }
                    });

                    ui.separator();
                    let top_lbl = if self.config.always_on_top {
                        "[x] Always on top"
                    } else {
                        "Always on top"
                    };
                    if menu_row(ui, top_lbl, "F4") {
                        let next = !self.config.always_on_top;
                        self.set_always_on_top(ctx, next);
                        close_menu = true;
                    }
                    let fs_lbl = if self.fullscreen {
                        "[x] Fullscreen"
                    } else {
                        "Fullscreen"
                    };
                    if menu_row(ui, fs_lbl, "F11") {
                        self.toggle_fullscreen(ctx);
                        close_menu = true;
                    }
                    let pass_lbl = if self.click_through {
                        "[x] Hand over control to app behind"
                    } else {
                        "Hand over control to app behind"
                    };
                    if menu_row(ui, pass_lbl, "\\") {
                        self.toggle_click_through(ctx);
                        close_menu = true;
                    }
                    let info_lbl = if self.config.show_info_bar {
                        "[x] Info overlay"
                    } else {
                        "Info overlay"
                    };
                    if menu_row(ui, info_lbl, "Ctrl+D") {
                        self.config.show_info_bar = !self.config.show_info_bar;
                        self.config.save();
                        close_menu = true;
                    }
                    let thumb_lbl = if self.config.show_thumbnails {
                        "[x] Thumbnail strip"
                    } else {
                        "Thumbnail strip"
                    };
                    if menu_row(ui, thumb_lbl, "Ctrl+2") {
                        self.config.show_thumbnails = !self.config.show_thumbnails;
                        self.config.save();
                        close_menu = true;
                    }
                    if menu_row(ui, "Print", "Ctrl+P") {
                        self.print_preview.open = true;
                        close_menu = true;
                    }
                    if menu_row(ui, "Help", "F1") {
                        self.show_help_window = true;
                        close_menu = true;
                    }
                    if menu_row(ui, "Exit", "Alt+F4") {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                        close_menu = true;
                    }
                });
            });
        ctx.move_to_top(menu_resp.response.layer_id);

        if close_menu {
            self.show_context_menu = false;
        }
    }

    fn draw_modals(&mut self, ctx: &Context) {
        self.draw_color_windows(ctx);
        self.draw_resize_modal(ctx);
        self.draw_metadata_modal(ctx);
        self.draw_keymap_modal(ctx);
        self.draw_macro_modal(ctx);
        self.draw_gif_modal(ctx);
        self.draw_print_modal(ctx);
        self.draw_rename_and_delete_modals(ctx);
        self.draw_help_and_config_modals(ctx);
    }

    fn draw_color_windows(&mut self, ctx: &Context) {
        if self.show_color_window {
            let mut open = self.show_color_window;
            let mut changed = false;
            let mut reset_req = false;
            let mut redo_req = false;
            Window::new("Color Adjustment")
                .open(&mut open)
                .collapsible(false)
                .show(ctx, |ui| {
                    changed |= draw_color_sliders(ui, &mut self.image_color, true);
                    ui.horizontal(|ui| {
                        if ui.button("Reset (Ctrl+Q)").clicked() {
                            reset_req = true;
                        }
                        if ui.button("Redo (Ctrl+W)").clicked() {
                            redo_req = true;
                        }
                    });
                });
            self.show_color_window = open;
            if reset_req {
                self.reset_image_effects();
            } else if redo_req {
                self.redo_image_effects();
            } else if changed {
                self.texture_dirty = true;
                self.dirty = true;
            }
        }

        if self.show_viewer_color_window {
            let mut open = self.show_viewer_color_window;
            let mut changed = false;
            Window::new("Viewer Color Correction")
                .open(&mut open)
                .collapsible(false)
                .show(ctx, |ui| {
                    changed |= draw_color_sliders(ui, &mut self.config.viewer_color, false);
                    if ui.button("Reset").clicked() {
                        self.config.viewer_color = ColorAdjustments::default();
                        changed = true;
                    }
                });
            self.show_viewer_color_window = open;
            if changed {
                self.texture_dirty = true;
                self.config.save();
            }
        }
    }

    fn draw_resize_modal(&mut self, ctx: &Context) {
        if !self.show_resize_window {
            return;
        }
        let mut open = self.show_resize_window;
        let orig_w = self.base_rgba.as_ref().map(|i| i.width()).unwrap_or(1) as f32;
        let orig_h = self.base_rgba.as_ref().map(|i| i.height()).unwrap_or(1) as f32;
        let mut do_apply = false;
        let mut close_clicked = false;

        Window::new("Resize Image")
            .open(&mut open)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label(format!("Current: {} x {} px", orig_w as u32, orig_h as u32));
                ui.checkbox(&mut self.resize_lock_aspect, "Lock aspect ratio");
                ui.horizontal(|ui| {
                    ui.label("W:");
                    if ui.text_edit_singleline(&mut self.resize_w_str).changed() && self.resize_lock_aspect {
                        if let Ok(w) = self.resize_w_str.trim().parse::<f32>() {
                            let h = (w * (orig_h / orig_w)).round().max(1.0);
                            self.resize_h_str = format!("{}", h as u32);
                            self.resize_pct = (w / orig_w) * 100.0;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("H:");
                    if ui.text_edit_singleline(&mut self.resize_h_str).changed() && self.resize_lock_aspect {
                        if let Ok(h) = self.resize_h_str.trim().parse::<f32>() {
                            let w = (h * (orig_w / orig_h)).round().max(1.0);
                            self.resize_w_str = format!("{}", w as u32);
                            self.resize_pct = (h / orig_h) * 100.0;
                        }
                    }
                });
                if ui
                    .add(egui::Slider::new(&mut self.resize_pct, 10.0..=200.0).text("%"))
                    .changed()
                {
                    let nw = (orig_w * self.resize_pct / 100.0).round().max(1.0) as u32;
                    let nh = (orig_h * self.resize_pct / 100.0).round().max(1.0) as u32;
                    self.resize_w_str = nw.to_string();
                    self.resize_h_str = nh.to_string();
                }
                ui.horizontal(|ui| {
                    if ui.button("Ok (Ctrl+R)").clicked() {
                        do_apply = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_clicked = true;
                    }
                });
            });

        self.show_resize_window = open && !close_clicked;
        if do_apply {
            self.apply_resize();
        }
    }

    fn draw_metadata_modal(&mut self, ctx: &Context) {
        if !self.show_metadata_window {
            return;
        }
        let mut open = self.show_metadata_window;
        Window::new("Image Information (EXIF)")
            .open(&mut open)
            .default_size([460.0, 420.0])
            .show(ctx, |ui| {
                if let Some((lat, lon)) = self.metadata.gps_lat_lon {
                    if ui.button("View on Google Maps (Shift+I)").clicked() {
                        platform::open_url(&format!(
                            "https://www.google.com/maps/search/?api=1&query={lat},{lon}"
                        ));
                    }
                }
                if ui.button("Copy text").clicked() {
                    let txt: String = self
                        .metadata
                        .entries
                        .iter()
                        .map(|(k, v)| format!("{k}: {v}\n"))
                        .collect();
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(txt);
                    }
                }
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Grid::new("exif_grid").striped(true).show(ui, |ui| {
                        for (k, v) in &self.metadata.entries {
                            ui.strong(k);
                            ui.label(v);
                            ui.end_row();
                        }
                    });
                });
            });
        self.show_metadata_window = open;
    }

    fn draw_keymap_modal(&mut self, ctx: &Context) {
        if !self.keymap_editor_open {
            return;
        }
        let mut open = self.keymap_editor_open;
        Window::new("Edit Keyboard Shortcuts (Ctrl+K)")
            .open(&mut open)
            .default_size([480.0, 360.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Preset: Disable Space").clicked() {
                        self.key_remap.entries = KeyRemap::preset_disable_space();
                        self.key_remap.rebuild_index();
                    }
                    if ui.button("Preset: Exit by Escape").clicked() {
                        self.key_remap.entries = KeyRemap::preset_exit_by_escape();
                        self.key_remap.rebuild_index();
                    }
                    if ui.button("Preset: Simplify Ctrl").clicked() {
                        self.key_remap.entries = KeyRemap::preset_simplify_ctrl();
                        self.key_remap.rebuild_index();
                    }
                });
                ui.horizontal(|ui| {
                    let rec_lbl = if self.keymap_recording {
                        if self.keymap_pending_from.is_none() {
                            "Press ORIGINAL key..."
                        } else {
                            "Press NEW key..."
                        }
                    } else {
                        "Record Remap"
                    };
                    if ui.button(rec_lbl).clicked() {
                        self.keymap_recording = !self.keymap_recording;
                        self.keymap_pending_from = None;
                    }
                    if ui.button("Delete Selected").clicked() {
                        if let Some(idx) = self.keymap_selected {
                            if idx < self.key_remap.entries.len() {
                                self.key_remap.entries.remove(idx);
                                self.key_remap.rebuild_index();
                                self.keymap_selected = None;
                            }
                        }
                    }
                    if ui.button("Clear All").clicked() {
                        self.key_remap.entries.clear();
                        self.key_remap.rebuild_index();
                    }
                    if ui.button("Save...").clicked() {
                        let _modal_guard = platform::ModalElevationGuard::pause();
                        if let Some(p) = rfd::FileDialog::new()
                            .set_directory(crate::config::AppConfig::keymap_dir())
                            .set_file_name("keymap.json")
                            .save_file()
                        {
                            if self.key_remap.save_file(&p).is_ok() {
                                self.config.active_keymap_path = Some(p.to_string_lossy().to_string());
                                self.config.save();
                            }
                        }
                    }
                    if ui.button("Open...").clicked() {
                        let _modal_guard = platform::ModalElevationGuard::pause();
                        if let Some(p) = rfd::FileDialog::new()
                            .set_directory(crate::config::AppConfig::keymap_dir())
                            .pick_file()
                        {
                            if let Some(km) = KeyRemap::load_file(&p) {
                                self.key_remap = km;
                                self.config.active_keymap_path = Some(p.to_string_lossy().to_string());
                                self.config.save();
                            }
                        }
                    }
                });

                if self.keymap_recording {
                    let captured = ctx.input(|i| {
                        i.events.iter().find_map(|ev| match ev {
                            egui::Event::Key {
                                key,
                                pressed: true,
                                repeat: false,
                                modifiers,
                                ..
                            } => Some(KeyCombo::from_egui(*key, *modifiers)),
                            _ => None,
                        })
                    });
                    if let Some(c) = captured {
                        if let Some(from) = self.keymap_pending_from.take() {
                            self.key_remap.entries.push(KeyMapEntry {
                                from,
                                to: c,
                                tag: String::new(),
                            });
                            self.key_remap.rebuild_index();
                            self.keymap_recording = false;
                        } else {
                            self.keymap_pending_from = Some(c);
                        }
                    }
                }

                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, e) in self.key_remap.entries.iter().enumerate() {
                        let sel = self.keymap_selected == Some(i);
                        let line = format!("{}  ->  {}", e.from.display(), e.to.display());
                        if ui.selectable_label(sel, line).clicked() {
                            self.keymap_selected = Some(i);
                        }
                    }
                });
            });
        self.keymap_editor_open = open;
    }

    fn draw_macro_modal(&mut self, ctx: &Context) {
        if !self.show_macro_window {
            return;
        }
        let mut open = self.show_macro_window;
        Window::new("Batch Script / Macro (Ctrl+M)")
            .open(&mut open)
            .default_size([460.0, 360.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let rec = if self.macro_state.recording {
                        "Stop Recording"
                    } else {
                        "Record Keys"
                    };
                    if ui.button(rec).clicked() {
                        self.macro_state.recording = !self.macro_state.recording;
                    }
                    if ui.button("Add Delay").clicked() {
                        self.macro_state.steps.push(MacroStep::DelayMs(self.macro_delay_input));
                    }
                    ui.add(egui::DragValue::new(&mut self.macro_delay_input).suffix("ms"));
                    if ui.button("Loop Start").clicked() {
                        self.macro_state.steps.push(MacroStep::LoopStart);
                    }
                    if ui.button("Loop End").clicked() {
                        self.macro_state.steps.push(MacroStep::LoopEnd(self.macro_loop_input));
                    }
                    ui.add(egui::DragValue::new(&mut self.macro_loop_input).prefix("x"));
                });
                ui.horizontal(|ui| {
                    if ui.button("Preset: Rotate Right + Save + Next").clicked() {
                        self.macro_state.steps = MacroRunnerState::preset_next_rotate_right();
                    }
                    if ui.button("Preset: Rotate Left + Save + Next").clicked() {
                        self.macro_state.steps = MacroRunnerState::preset_next_rotate_left();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button(if self.macro_state.running { "Stop Run" } else { "Run" }).clicked() {
                        if self.macro_state.running {
                            self.macro_state.stop();
                        } else {
                            self.macro_state.start_run();
                        }
                    }
                    if ui.button("Clear").clicked() {
                        self.macro_state.steps.clear();
                    }
                    if ui.button("Save...").clicked() {
                        let _modal_guard = platform::ModalElevationGuard::pause();
                        if let Some(p) = rfd::FileDialog::new()
                            .set_directory(crate::config::AppConfig::macro_dir())
                            .set_file_name("script.json")
                            .save_file()
                        {
                            let _ = self.macro_state.save_file(&p);
                        }
                    }
                    if ui.button("Open...").clicked() {
                        let _modal_guard = platform::ModalElevationGuard::pause();
                        if let Some(p) = rfd::FileDialog::new()
                            .set_directory(crate::config::AppConfig::macro_dir())
                            .pick_file()
                        {
                            let _ = self.macro_state.load_file(&p);
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, s) in self.macro_state.steps.iter().enumerate() {
                        ui.label(format!("{}: {}", i + 1, s.display()));
                    }
                });
            });
        self.show_macro_window = open;
    }

    fn draw_gif_modal(&mut self, ctx: &Context) {
        if !self.gif_maker.open {
            return;
        }
        let mut open = self.gif_maker.open;
        let mut run = false;
        let mut close_clicked = false;
        Window::new("Make GIF Animation (Ctrl+G)")
            .open(&mut open)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label(format!("Loaded images: {}", self.files.len()));
                ui.add(egui::Slider::new(&mut self.gif_maker.delay_ms, 20..=5000).text("Frame delay (ms)"));
                ui.add(egui::DragValue::new(&mut self.gif_maker.max_width).prefix("Max width: "));
                ui.add(egui::DragValue::new(&mut self.gif_maker.max_height).prefix("Max height: "));
                ui.checkbox(&mut self.gif_maker.infinite_loop, "Infinite loop");
                if !self.gif_maker.status.is_empty() {
                    ui.label(&self.gif_maker.status);
                }
                ui.horizontal(|ui| {
                    if ui.button("Create GIF...").clicked() {
                        run = true;
                    }
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
            });
        self.gif_maker.open = open && !close_clicked;
        if run {
            self.make_gif_now();
        }
    }

    fn draw_print_modal(&mut self, ctx: &Context) {
        if !self.print_preview.open {
            return;
        }
        let mut open = self.print_preview.open;
        Window::new("Print Preview (Ctrl+P)")
            .open(&mut open)
            .default_size([520.0, 460.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Paper")
                        .selected_text(&self.print_preview.paper)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.print_preview.paper, "A4".to_string(), "A4");
                            ui.selectable_value(&mut self.print_preview.paper, "Letter".to_string(), "Letter");
                        });
                    ui.checkbox(&mut self.print_preview.landscape, "Landscape");
                    ui.checkbox(&mut self.print_preview.center_h, "Center H");
                    ui.checkbox(&mut self.print_preview.center_v, "Center V");
                    if ui.button(format!("Rotate ({}°)", self.print_preview.rot_deg)).clicked() {
                        self.print_preview.rot_deg = (self.print_preview.rot_deg + 90) % 360;
                    }
                });
                ui.add(egui::Slider::new(&mut self.print_preview.margin_mm, 0.0..=50.0).text("Margin (mm)"));
                ui.add(egui::Slider::new(&mut self.print_preview.scale_pct, 10.0..=200.0).text("Scale (%)"));

                let base_aspect: f32 = if self.print_preview.paper == "Letter" {
                    215.9 / 279.4
                } else {
                    210.0 / 297.0
                };
                let page_aspect: f32 = if self.print_preview.landscape {
                    1.0 / base_aspect
                } else {
                    base_aspect
                };
                let (avail, _) = ui.allocate_exact_size(Vec2::new(260.0, 260.0 / page_aspect.max(0.7)), Sense::hover());
                ui.painter().rect_filled(avail, CornerRadius::ZERO, Color32::WHITE);
                ui.painter().rect_stroke(avail, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::GRAY), StrokeKind::Inside);

                if let Some(tex) = &self.main_texture {
                    let margin_px = (self.print_preview.margin_mm / 210.0) * avail.width();
                    let inner = avail.shrink(margin_px.min(avail.width() * 0.4));
                    let sz = tex.size_vec2();
                    let fit = (inner.width() / sz.x).min(inner.height() / sz.y) * (self.print_preview.scale_pct / 100.0);
                    let draw_sz = sz * fit;
                    let top_left = Pos2::new(
                        if self.print_preview.center_h {
                            inner.center().x - draw_sz.x * 0.5
                        } else {
                            inner.min.x
                        },
                        if self.print_preview.center_v {
                            inner.center().y - draw_sz.y * 0.5
                        } else {
                            inner.min.y
                        },
                    );
                    let r = Rect::from_min_size(top_left, draw_sz).intersect(avail);
                    ui.painter().image(
                        tex.id(),
                        r,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }

                ui.horizontal(|ui| {
                    if ui.button("Print (OS Printer)").clicked() {
                        if let Some(p) = self.current_file() {
                            match platform::print_image_file(p) {
                                Ok(()) => self.notify("Sent to printer"),
                                Err(e) => self.notify(e),
                            }
                        }
                    }
                    if ui.button("Save Print Layout PNG...").clicked() {
                        let _modal_guard = platform::ModalElevationGuard::pause();
                        if let (Some(img), Some(out)) = (
                            self.rendered_output_image(),
                            rfd::FileDialog::new()
                                .add_filter("PNG", &["png"])
                                .set_file_name("print_layout.png")
                                .save_file(),
                        ) {
                            let _ = crop_image(
                                &img,
                                crate::image_ops::PixelRect {
                                    x: 0,
                                    y: 0,
                                    w: img.width(),
                                    h: img.height(),
                                },
                            )
                            .save(out);
                        }
                    }
                    if ui.button("Default").clicked() {
                        self.print_preview = PrintPreviewState {
                            open: true,
                            ..Default::default()
                        };
                    }
                });
            });
        self.print_preview.open = open;
    }

    fn draw_rename_and_delete_modals(&mut self, ctx: &Context) {
        if self.rename_open {
            let mut open = self.rename_open;
            let mut apply = false;
            let mut close_clicked = false;
            Window::new("Rename File (F2)")
                .open(&mut open)
                .collapsible(false)
                .show(ctx, |ui| {
                    let resp = ui.text_edit_singleline(&mut self.rename_text);
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        apply = true;
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Ok").clicked() {
                            apply = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close_clicked = true;
                        }
                    });
                });
            self.rename_open = open && !close_clicked;
            if apply {
                self.apply_rename();
            }
        }

        if self.delete_prompt != DeletePrompt::None {
            let perm = self.delete_prompt == DeletePrompt::Permanent;
            let msg = if perm {
                "Are you sure you want to remove image permanently?"
            } else {
                "Are you sure you want to move image to the Trash?"
            };
            Window::new("Delete File")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label(msg);
                    let flag = if perm {
                        &mut self.config.never_ask_perm_delete
                    } else {
                        &mut self.config.never_ask_trash
                    };
                    ui.checkbox(flag, "Never show this question again");
                    ui.horizontal(|ui| {
                        if ui.button("Yes").clicked() {
                            self.config.save();
                            self.execute_delete(perm);
                        }
                        if ui.button("No").clicked() {
                            self.delete_prompt = DeletePrompt::None;
                        }
                    });
                });
        }
    }

    fn draw_help_and_config_modals(&mut self, ctx: &Context) {
        if self.show_help_window {
            let mut open = self.show_help_window;
            Window::new("Help (F1)")
                .open(&mut open)
                .default_size([520.0, 440.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.heading("Mouse Controls");
                        ui.label("- Wheel Scroll: Zoom (or switch image if enabled)");
                        ui.label("- Middle Drag: Select zoom area | Middle Click: 100% / Fit");
                        ui.label("- Left Drag: Pan image (or move window with F3 / Shift)");
                        ui.label("- Left Double Click: Toggle 100% / Fit");
                        ui.label("- Right Drag: Select crop area | Right Click: Menu");
                        ui.separator();
                        ui.heading("Background Removal & Transparent Mode");
                        ui.label("- F8 / Ctrl+F8: Transparent window background");
                        ui.label("- F6 / F7: Black / White background (Ctrl+F6/F7: Dark/Light theme)");
                        ui.label("- Ctrl+Alt + Click/Drag: Color-key background remover (Ctrl+Alt+Wheel: box size)");
                        ui.label("- Ctrl+Shift + Click/Drag: Brush eraser (Ctrl+Shift+Wheel: brush size)");
                        ui.label("- Ctrl+Alt+Shift + Click: Sample pixel as window background");
                        ui.label("- Insert (with crop box): Smart edge-interpolated object removal");
                        ui.label("- Delete (with crop box): Clear selection to background/transparent");
                        ui.separator();
                        ui.heading("Keyboard Shortcuts");
                        ui.label("- Left / Right (or R / F): Previous / Next image");
                        ui.label("- W / A / S / D: Smooth pan | Up / Down / + / -: Smooth zoom");
                        ui.label("- Ctrl+Left / Ctrl+Right: Rotate -90 / +90 deg");
                        ui.label("- Shift+Left / Shift+Up: Mirror H / V | Alt+Left/Right: Free rotate 0.5 deg");
                        ui.label("- Enter: Crop | Ctrl+A: Select window | Ctrl+R: Resize | Ctrl+N: Denoise");
                        ui.label("- Ctrl+O/S/C/X/V: Open / Save / Copy / Cut / Paste");
                        ui.label("- F11: Fullscreen | F12: Cycle border style | Space / F9 / F10: Slideshow");
                        ui.label("- F2: Rename | F3: Window-drag mode | F4: Always on top | Esc: Minimize/Exit");
                        ui.label("- \\ (Backslash): Hand screen control to app behind (press \\ again anywhere to return)");
                    });
                });
            self.show_help_window = open;
        }

        if self.show_release_notes {
            let mut open = self.show_release_notes;
            Window::new("About Picasa Rebirth (Ctrl+F1)")
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (lr, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        draw_picasa_rebirth_logo(ui.painter(), lr.center(), 17.0, 255);
                        ui.vertical(|ui| {
                            ui.heading("Picasa Rebirth · Community Edition (v1.21.0)");
                            ui.weak("Community-maintained tribute to classic desktop photo viewing");
                        });
                    });
                    ui.separator();
                    ui.label("Cross-platform Rust + egui/eframe edition for macOS, Windows, and Linux.");
                    ui.label("- Apple TV-inspired typography, translucent glass cards, focus rings,");
                    ui.label("  transparent overlay mode, strict always-on-top over fullscreen video,");
                    ui.label("  animated thumbnail filmstrip, crop, resize, EXIF metadata, GIF maker, and macros.");
                });
            self.show_release_notes = open;
        }

        if self.show_config_window {
            let mut open = self.show_config_window;
            Window::new("Configuration Editor (Ctrl+T / Shift+F2)")
                .open(&mut open)
                .default_size([520.0, 420.0])
                .show(ctx, |ui| {
                    ui.label(format!("File: {}", crate::config::AppConfig::config_path().display()));
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.config_editor_text)
                                .code_editor()
                                .desired_width(f32::INFINITY),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Apply & Save").clicked() {
                            match serde_json::from_str::<crate::config::AppConfig>(&self.config_editor_text) {
                                Ok(cfg) => {
                                    self.config = cfg;
                                    self.config.save();
                                    self.texture_dirty = true;
                                    self.notify("Config updated");
                                }
                                Err(e) => self.notify(format!("JSON error: {e}")),
                            }
                        }
                        if ui.button("Reset to Defaults").clicked() {
                            self.config = crate::config::AppConfig::default();
                            self.config.save();
                            self.config_editor_text =
                                serde_json::to_string_pretty(&self.config).unwrap_or_default();
                            self.texture_dirty = true;
                        }
                    });
                });
            self.show_config_window = open;
        }

        if self.show_toolbar_config {
            let mut open = self.show_toolbar_config;
            Window::new("Configure Toolbar")
                .open(&mut open)
                .show(ctx, |ui| {
                    let tb = &mut self.config.toolbar;
                    let mut ch = false;
                    ch |= ui.checkbox(&mut tb.open, "Open").changed();
                    ch |= ui.checkbox(&mut tb.save, "Save").changed();
                    ch |= ui.checkbox(&mut tb.save_as, "Save as").changed();
                    ch |= ui.checkbox(&mut tb.delete, "Delete").changed();
                    ch |= ui.checkbox(&mut tb.print, "Print").changed();
                    ch |= ui.checkbox(&mut tb.reset, "Reset").changed();
                    ch |= ui.checkbox(&mut tb.crop, "Crop").changed();
                    ch |= ui.checkbox(&mut tb.copy, "Copy").changed();
                    ch |= ui.checkbox(&mut tb.paste, "Paste").changed();
                    ch |= ui.checkbox(&mut tb.rotate_left, "Rotate Left").changed();
                    ch |= ui.checkbox(&mut tb.rotate_right, "Rotate Right").changed();
                    ch |= ui.checkbox(&mut tb.resize, "Resize").changed();
                    ch |= ui.checkbox(&mut tb.color, "Color").changed();
                    ch |= ui.checkbox(&mut tb.info, "Info").changed();
                    ch |= ui.checkbox(&mut tb.maps, "Google Maps").changed();
                    ch |= ui.checkbox(&mut tb.always_on_top, "Always on top").changed();
                    ch |= ui.checkbox(&mut tb.background, "Background").changed();
                    ch |= ui.checkbox(&mut tb.slideshow, "Slideshow").changed();
                    ch |= ui.checkbox(&mut tb.menu, "Menu").changed();
                    if ch {
                        self.config.save();
                    }
                });
            self.show_toolbar_config = open;
        }
    }
}

fn menu_row(ui: &mut Ui, label: &str, shortcut: &str) -> bool {
    let width = ui.available_width().max(220.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::click());
    if resp.hovered() {
        let rim = Color32::from_rgba_unmultiplied(255, 255, 255, 110);
        let fill = Color32::from_rgba_unmultiplied(21, 188, 202, 54);
        ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            CornerRadius::same(7),
            Stroke::new(1.1_f32, rim),
            StrokeKind::Inside,
        );
    }
    let text_color = ui.visuals().text_color();
    ui.painter().text(
        Pos2::new(rect.min.x + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        text_color,
    );
    if !shortcut.is_empty() {
        ui.painter().text(
            Pos2::new(rect.max.x - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shortcut,
            FontId::proportional(11.5),
            ui.visuals().weak_text_color(),
        );
    }
    resp.clicked()
}

fn draw_color_sliders(ui: &mut Ui, c: &mut ColorAdjustments, with_opacity: bool) -> bool {
    let mut ch = false;
    ch |= ui.add(egui::Slider::new(&mut c.brightness, -0.5..=0.5).step_by(0.01).text("Brightness (Br)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.contrast, -1.0..=1.0).step_by(0.02).text("Contrast (Co)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.hue, -180.0..=180.0).step_by(2.0).text("Hue (Hu)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.saturation, 0.0..=2.0).step_by(0.02).text("Saturation (Sa)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.gamma, 0.0..=2.0).step_by(0.02).text("Gamma (Ga)")).changed();
    ui.separator();
    ch |= ui.add(egui::Slider::new(&mut c.temperature, -0.6..=0.6).step_by(0.005).text("Temperature (Te)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.tint, -0.4..=0.4).step_by(0.005).text("Tint (Ti)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.red, -1.0..=1.0).step_by(0.02).text("Red (R)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.green, -1.0..=1.0).step_by(0.02).text("Green (G)")).changed();
    ch |= ui.add(egui::Slider::new(&mut c.blue, -1.0..=1.0).step_by(0.02).text("Blue (B)")).changed();
    if with_opacity {
        ch |= ui.add(egui::Slider::new(&mut c.opacity, -1.0..=1.0).step_by(0.02).text("Alpha (A)")).changed();
    }
    ui.separator();
    ch |= ui.checkbox(&mut c.negative, "Negative image").changed();
    ch
}

/// Renders the Picasa Rebirth 5-petal aperture emblem:
/// mirrored horizontally to the right and shaded with exact RGB-inverted opposite colors.
fn draw_picasa_rebirth_logo(painter: &Painter, center: Pos2, radius: f32, alpha: u8) {
    // Classic Picasa petal colors inverted (255 - C):
    // Red (234,67,53) -> Cyan (21,188,202)
    // Yellow (251,188,5) -> Royal Blue (4,67,250)
    // Green (52,168,83) -> Magenta (203,87,172)
    // Purple (142,36,170) -> Lime (113,219,85)
    // Blue (66,133,244) -> Orange (189,122,11)
    let colors = [
        Color32::from_rgba_unmultiplied(21, 188, 202, alpha),
        Color32::from_rgba_unmultiplied(4, 67, 250, alpha),
        Color32::from_rgba_unmultiplied(203, 87, 172, alpha),
        Color32::from_rgba_unmultiplied(113, 219, 85, alpha),
        Color32::from_rgba_unmultiplied(189, 122, 11, alpha),
    ];
    let r_in = radius * 0.34;
    let gap = (radius * 0.08).max(0.8);
    let step = std::f32::consts::TAU / 5.0;
    let base_angle = -std::f32::consts::FRAC_PI_2;

    for i in 0..5 {
        let a0 = base_angle + i as f32 * step;
        let a1 = base_angle + (i as f32 + 1.0) * step;
        // Inner pentagon edge endpoints, flipped horizontally to the right (x -> -x)
        let p0 = Pos2::new(-r_in * a0.cos(), r_in * a0.sin());
        let p1 = Pos2::new(-r_in * a1.cos(), r_in * a1.sin());
        let edge_dir = Vec2::new(p1.x - p0.x, p1.y - p0.y).normalized();
        let rad_out = Vec2::new(-a0.cos(), a0.sin()).normalized();
        let normal_out = Vec2::new(
            -((a0 + a1) * 0.5).cos(),
            ((a0 + a1) * 0.5).sin(),
        )
        .normalized();
        let shift = normal_out * gap;
        let q0 = p0 + edge_dir * (gap * 0.45) + shift;
        let q1 = p0 + edge_dir * (radius * 0.74) + shift;
        let q2 = Pos2::new(
            -(radius * (a0 + step * 0.62).cos()),
            radius * (a0 + step * 0.62).sin(),
        ) + shift;
        let q3 = p0 + rad_out * (radius - r_in) + shift;

        let poly = vec![
            center + q0.to_vec2(),
            center + q1.to_vec2(),
            center + q2.to_vec2(),
            center + q3.to_vec2(),
        ];
        painter.add(egui::Shape::convex_polygon(
            poly,
            colors[i],
            Stroke::new((radius * 0.025).clamp(0.4, 1.2), Color32::from_rgba_unmultiplied(16, 18, 22, alpha)),
        ));
    }
}
