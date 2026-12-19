use crate::config::{AppConfig, BackgroundMode, BorderStyle, ColorAdjustments, ThemeMode};
use crate::effects::{apply_color_shader1, apply_noise_removal_shader2, combine_adjustments};
use crate::image_ops::{
    collect_images_in_folder, crop_image, delete_selection, image_has_transparency,
    insert_selection_inpaint, is_supported_image, load_image_from_path, make_gif_from_files,
    make_transparent_key, mirror_horizontal, mirror_vertical, natural_cmp, paint_transparent,
    remove_background_from_edges, resize_image, rotate_90_ccw, rotate_90_cw,
    rotate_and_crop_same_size, save_image_to_path, LoadedImageData, PixelRect, RingIndex,
};
use crate::keymap::{KeyCombo, KeyRemap};
use crate::macro_script::{MacroRunnerState, MacroStep};
use crate::metadata::{format_file_size, read_metadata, ImageMetadata};
use crate::platform;
use egui::{ColorImage, Context, Pos2, Rect, TextureHandle, TextureOptions, Vec2};
use image::RgbaImage;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushMode {
    None,
    Eraser,       // Ctrl+Shift
    ColorRemover, // Ctrl+Alt
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletePrompt {
    None,
    Trash,
    Permanent,
}

#[derive(Debug, Clone)]
pub struct PrintPreviewState {
    pub open: bool,
    pub paper: String,
    pub landscape: bool,
    pub center_h: bool,
    pub center_v: bool,
    pub margin_mm: f32,
    pub scale_pct: f32,
    pub rot_deg: i32,
}

impl Default for PrintPreviewState {
    fn default() -> Self {
        Self {
            open: false,
            paper: "A4".to_string(),
            landscape: false,
            center_h: true,
            center_v: true,
            margin_mm: 10.0,
            scale_pct: 100.0,
            rot_deg: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ZoomAnimationState {
    pub active: bool,
    pub last_tick: Instant,
    pub omega: f64,
    pub vel_ln: f64,
    pub start_scale: f64,
    pub target_scale: f64,
    pub start_pan: Vec2,
    pub target_pan: Vec2,
}

impl ZoomAnimationState {
    pub fn idle() -> Self {
        Self {
            active: false,
            last_tick: Instant::now(),
            omega: 16.0,
            vel_ln: 0.0,
            start_scale: 1.0,
            target_scale: 1.0,
            start_pan: Vec2::ZERO,
            target_pan: Vec2::ZERO,
        }
    }
}

pub struct SlideTransitionState {
    pub prev_texture: TextureHandle,
    pub prev_size: Vec2,
    pub prev_pan: Vec2,
    pub start_time: Instant,
    pub duration_sec: f64,
    pub direction: i8,
}

#[derive(Debug, Clone)]
pub struct GifMakerState {
    pub open: bool,
    pub delay_ms: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub infinite_loop: bool,
    pub status: String,
}

impl Default for GifMakerState {
    fn default() -> Self {
        Self {
            open: false,
            delay_ms: 200,
            max_width: 1280,
            max_height: 720,
            infinite_loop: true,
            status: String::new(),
        }
    }
}

pub struct OnePhotoViewerApp {
    pub config: AppConfig,
    pub files: Vec<PathBuf>,
    pub ring: RingIndex,
    pub loaded: Option<LoadedImageData>,
    pub base_rgba: Option<RgbaImage>,
    pub free_rotate_base: Option<RgbaImage>,
    pub free_rotate_angle: f64,
    pub image_color: ColorAdjustments,
    pub redo_color: Option<ColorAdjustments>,
    pub dirty: bool,
    pub is_temp_image: bool,
    pub force_png_save: bool,
    pub bg_tolerance: u8,
    pub startup_window_sync: bool,
    pub topmost_promote_frames: u8,
    pub prev_focused: bool,
    pub last_topmost_sync: Instant,
    pub metadata: ImageMetadata,

    pub main_texture: Option<TextureHandle>,
    pub texture_dirty: bool,
    pub last_tex_nearest: bool,
    pub thumb_cache: HashMap<PathBuf, Option<TextureHandle>>,
    pub thumb_reveal: HashMap<PathBuf, Instant>,
    pub thumb_inflight: HashSet<PathBuf>,
    pub thumb_req_tx: mpsc::Sender<PathBuf>,
    pub thumb_res_rx: mpsc::Receiver<(PathBuf, Option<ColorImage>)>,
    pub thumb_scroll_x: f32,
    pub thumb_scroll_initialized: bool,
    pub thumb_active_started: Instant,
    pub last_thumb_scroll_idx: Option<usize>,
    pub preload_cache: HashMap<PathBuf, LoadedImageData>,
    pub preload_inflight: HashSet<PathBuf>,
    pub preload_req_tx: mpsc::Sender<PathBuf>,
    pub preload_res_rx: mpsc::Receiver<(PathBuf, Option<LoadedImageData>)>,

    // Viewport & navigation
    pub fit_mode: bool,
    pub zoom_scale: f64,
    pub pan_offset: Vec2,
    pub last_viewport_size: Vec2,
    pub fullscreen: bool,
    pub overlay_fullscreen: bool,
    pub overlay_bounds_dirty: bool,
    pub overlay_bounds_frames: u8,
    pub pending_exit_native_fullscreen: bool,
    pub click_through: bool,
    pub click_through_dirty: bool,
    pub saved_normal_outer: Option<(Pos2, Vec2)>,
    pub last_activity: Instant,
    pub last_step_time: Instant,
    pub slideshow_active: bool,
    pub last_slide_tick: Instant,
    pub last_anim_tick: Instant,
    pub zoom_anim: ZoomAnimationState,
    pub slide_anim: Option<SlideTransitionState>,
    pub zoom_hud_until: Option<Instant>,

    // Selection / Crop / Zoom box / Eraser
    pub crop_img_rect: Option<[f32; 4]>, // x0, y0, x1, y1 in image pixels
    pub crop_aspect: Option<f64>,
    pub right_press_pos: Option<Pos2>,
    pub right_dragged: bool,
    pub middle_press_pos: Option<Pos2>,
    pub zoom_box_cur: Option<Pos2>,
    pub brush_mode: BrushMode,
    pub prev_alt_down: bool,

    // Key remap & macro
    pub key_remap: KeyRemap,
    pub macro_state: MacroRunnerState,
    pub keymap_editor_open: bool,
    pub keymap_recording: bool,
    pub keymap_selected: Option<usize>,
    pub keymap_pending_from: Option<KeyCombo>,

    // Popups & panels
    pub show_context_menu: bool,
    pub context_menu_pos: Pos2,
    pub show_color_window: bool,
    pub show_viewer_color_window: bool,
    pub show_resize_window: bool,
    pub resize_w_str: String,
    pub resize_h_str: String,
    pub resize_pct: f32,
    pub resize_lock_aspect: bool,
    pub show_metadata_window: bool,
    pub show_help_window: bool,
    pub show_release_notes: bool,
    pub show_config_window: bool,
    pub config_editor_text: String,
    pub show_toolbar_config: bool,
    pub show_macro_window: bool,
    pub macro_delay_input: u64,
    pub macro_loop_input: usize,
    pub gif_maker: GifMakerState,
    pub print_preview: PrintPreviewState,
    pub rename_open: bool,
    pub rename_text: String,
    pub delete_prompt: DeletePrompt,
    pub info_edit_text: String,
    pub toast: Option<(String, Instant)>,

    // Screenshot automation
    pub screenshot_path: Option<PathBuf>,
    pub screenshot_frames: u32,
    pub screenshot_requested: bool,
}

impl OnePhotoViewerApp {
    pub fn new(
        mut config: AppConfig,
        initial_input: Option<PathBuf>,
        screenshot_path: Option<PathBuf>,
    ) -> Self {
        let key_remap = config
            .active_keymap_path
            .as_deref()
            .and_then(|p| KeyRemap::load_file(Path::new(p)))
            .unwrap_or_default();

        let fullscreen = config.remember_fullscreen && config.was_fullscreen;
        if !config.remember_bg {
            config.background = BackgroundMode::Black;
        }
        let overlay_fullscreen = fullscreen
            && (config.always_on_top
                || config.background == BackgroundMode::Transparent
                || config.overlay_opacity < 0.99);

        let mut ring = RingIndex::default();
        ring.infinite_loop = config.loop_images;
        ring.set_random(config.random_order);

        // Background full-image preloader worker (instant next/prev stepping)
        let (preload_req_tx, preload_req_rx) = mpsc::channel::<PathBuf>();
        let (preload_res_tx, preload_res_rx) = mpsc::channel::<(PathBuf, Option<LoadedImageData>)>();
        std::thread::spawn(move || {
            while let Ok(path) = preload_req_rx.recv() {
                let res = load_image_from_path(&path).ok();
                if preload_res_tx.send((path, res)).is_err() {
                    break;
                }
            }
        });

        // Multi-threaded background thumbnail decoder pool (keeps folder strips silky-smooth)
        let (thumb_req_tx, thumb_req_rx) = mpsc::channel::<PathBuf>();
        let (thumb_res_tx, thumb_res_rx) = mpsc::channel::<(PathBuf, Option<ColorImage>)>();
        let thumb_rx_shared = Arc::new(Mutex::new(thumb_req_rx));
        let thumb_workers = std::thread::available_parallelism()
            .map(|n| (n.get() / 4).clamp(2, 4))
            .unwrap_or(2);
        for _ in 0..thumb_workers {
            let rx = Arc::clone(&thumb_rx_shared);
            let tx = thumb_res_tx.clone();
            std::thread::spawn(move || loop {
                let next_path = {
                    let guard = rx.lock().ok();
                    guard.and_then(|g| g.recv().ok())
                };
                let Some(path) = next_path else {
                    break;
                };
                let ci = load_image_from_path(&path).ok().map(|data| {
                    let thumb = image::imageops::thumbnail(data.active_image(), 128, 128);
                    let (w, h) = thumb.dimensions();
                    ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &thumb)
                });
                if tx.send((path, ci)).is_err() {
                    break;
                }
            });
        }

        let mut app = Self {
            config: config.clone(),
            files: Vec::new(),
            ring,
            loaded: None,
            base_rgba: None,
            free_rotate_base: None,
            free_rotate_angle: 0.0,
            image_color: ColorAdjustments::default(),
            redo_color: None,
            dirty: false,
            is_temp_image: false,
            force_png_save: false,
            bg_tolerance: 18,
            startup_window_sync: false,
            topmost_promote_frames: 0,
            prev_focused: true,
            last_topmost_sync: Instant::now(),
            metadata: ImageMetadata::default(),
            main_texture: None,
            texture_dirty: false,
            last_tex_nearest: false,
            thumb_cache: HashMap::new(),
            thumb_reveal: HashMap::new(),
            thumb_inflight: HashSet::new(),
            thumb_req_tx,
            thumb_res_rx,
            thumb_scroll_x: 0.0,
            thumb_scroll_initialized: false,
            thumb_active_started: Instant::now(),
            last_thumb_scroll_idx: None,
            preload_cache: HashMap::new(),
            preload_inflight: HashSet::new(),
            preload_req_tx,
            preload_res_rx,
            fit_mode: true,
            zoom_scale: 1.0,
            pan_offset: Vec2::ZERO,
            last_viewport_size: Vec2::new(1280.0, 720.0),
            fullscreen,
            overlay_fullscreen,
            overlay_bounds_dirty: overlay_fullscreen,
            overlay_bounds_frames: if overlay_fullscreen { 2 } else { 0 },
            pending_exit_native_fullscreen: false,
            click_through: false,
            click_through_dirty: false,
            saved_normal_outer: None,
            last_activity: Instant::now(),
            last_step_time: Instant::now(),
            slideshow_active: config.slideshow_start,
            last_slide_tick: Instant::now(),
            last_anim_tick: Instant::now(),
            zoom_anim: ZoomAnimationState::idle(),
            slide_anim: None,
            zoom_hud_until: None,
            crop_img_rect: None,
            crop_aspect: None,
            right_press_pos: None,
            right_dragged: false,
            middle_press_pos: None,
            zoom_box_cur: None,
            brush_mode: BrushMode::None,
            prev_alt_down: false,
            key_remap,
            macro_state: MacroRunnerState::default(),
            keymap_editor_open: false,
            keymap_recording: false,
            keymap_selected: None,
            keymap_pending_from: None,
            show_context_menu: false,
            context_menu_pos: Pos2::ZERO,
            show_color_window: false,
            show_viewer_color_window: false,
            show_resize_window: false,
            resize_w_str: String::new(),
            resize_h_str: String::new(),
            resize_pct: 100.0,
            resize_lock_aspect: true,
            show_metadata_window: false,
            show_help_window: false,
            show_release_notes: false,
            show_config_window: false,
            config_editor_text: String::new(),
            show_toolbar_config: false,
            show_macro_window: false,
            macro_delay_input: 200,
            macro_loop_input: 1,
            gif_maker: GifMakerState::default(),
            print_preview: PrintPreviewState::default(),
            rename_open: false,
            rename_text: String::new(),
            delete_prompt: DeletePrompt::None,
            info_edit_text: String::new(),
            toast: None,
            screenshot_path,
            screenshot_frames: 0,
            screenshot_requested: false,
        };

        if let Some(p) = initial_input {
            app.open_path(&p);
        }
        app
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn current_file(&self) -> Option<&PathBuf> {
        self.files.get(self.ring.current())
    }

    pub fn open_path(&mut self, path: &Path) {
        if path.is_dir() {
            let list = collect_images_in_folder(
                path,
                self.config.subfolders_at_folder_open,
                self.config.natural_sort,
            );
            self.load_file_list(list, 0);
            self.config.last_directory = path.to_string_lossy().to_string();
        } else if path.is_file() {
            if let Some(parent) = path.parent() {
                self.config.last_directory = parent.to_string_lossy().to_string();
                let mut list = collect_images_in_folder(parent, false, self.config.natural_sort);
                if !list.iter().any(|p| p == path) {
                    list.insert(0, path.to_path_buf());
                }
                let idx = list.iter().position(|p| p == path).unwrap_or(0);
                self.load_file_list(list, idx);
            } else {
                self.load_file_list(vec![path.to_path_buf()], 0);
            }
        }
    }

    pub fn open_multiple(&mut self, mut paths: Vec<PathBuf>) {
        paths.retain(|p| p.is_file() && is_supported_image(p));
        if self.config.natural_sort {
            paths.sort_by(|a, b| {
                let sa = a.file_name().and_then(|s| s.to_str()).unwrap_or("");
                let sb = b.file_name().and_then(|s| s.to_str()).unwrap_or("");
                natural_cmp(sa, sb)
            });
        }
        if !paths.is_empty() {
            self.load_file_list(paths, 0);
        }
    }

    pub fn load_file_list(&mut self, list: Vec<PathBuf>, start_idx: usize) {
        self.files = list;
        self.thumb_cache.clear();
        self.thumb_reveal.clear();
        self.thumb_inflight.clear();
        self.thumb_scroll_x = 0.0;
        self.thumb_scroll_initialized = false;
        self.thumb_active_started = Instant::now();
        self.last_thumb_scroll_idx = None;
        self.preload_cache.clear();
        self.preload_inflight.clear();
        self.ring.init(self.files.len(), start_idx);
        self.load_current_image();
    }

    fn adjacent_preload_paths(&self) -> Vec<PathBuf> {
        let mut keep = Vec::new();
        for delta in [1isize, -1, 2, 3, -2] {
            if let Some(idx) = self.ring.peek(delta) {
                if let Some(p) = self.files.get(idx) {
                    if !keep.contains(p) {
                        keep.push(p.clone());
                    }
                }
            }
        }
        keep
    }

    pub fn enqueue_adjacent_preloads(&mut self) {
        if self.files.len() <= 1 || self.screenshot_path.is_some() {
            return;
        }
        let keep = self.adjacent_preload_paths();
        self.preload_cache.retain(|p, _| keep.contains(p));
        for p in keep.into_iter().take(4) {
            if !self.preload_cache.contains_key(&p) && self.preload_inflight.insert(p.clone()) {
                let _ = self.preload_req_tx.send(p);
            }
        }
    }

    pub fn poll_async_workers(&mut self, ctx: &Context) {
        while let Ok((path, data_opt)) = self.preload_res_rx.try_recv() {
            self.preload_inflight.remove(&path);
            if let Some(data) = data_opt {
                if self.adjacent_preload_paths().contains(&path) {
                    self.preload_cache.insert(path, data);
                }
            }
        }

        let mut uploaded = 0usize;
        while uploaded < 4 {
            match self.thumb_res_rx.try_recv() {
                Ok((path, ci_opt)) => {
                    self.thumb_inflight.remove(&path);
                    let tex = ci_opt.map(|ci| {
                        ctx.load_texture(
                            format!("thumb_{}", path.display()),
                            ci,
                            TextureOptions::LINEAR,
                        )
                    });
                    self.thumb_reveal.insert(path.clone(), Instant::now());
                    self.thumb_cache.insert(path, tex);
                    uploaded += 1;
                }
                Err(_) => break,
            }
        }
        if uploaded > 0 || !self.thumb_inflight.is_empty() {
            ctx.request_repaint();
        }
    }

    pub fn request_thumbnail_async(&mut self, path: &PathBuf) {
        if !self.thumb_cache.contains_key(path) && self.thumb_inflight.insert(path.clone()) {
            let _ = self.thumb_req_tx.send(path.clone());
        }
    }

    pub fn load_current_image(&mut self) {
        self.crop_img_rect = None;
        self.free_rotate_base = None;
        self.free_rotate_angle = 0.0;
        self.image_color = ColorAdjustments::default();
        self.dirty = false;
        self.is_temp_image = false;
        self.force_png_save = false;
        self.zoom_anim.active = false;

        let Some(path) = self.files.get(self.ring.current()).cloned() else {
            self.loaded = None;
            self.base_rgba = None;
            self.main_texture = None;
            self.metadata = ImageMetadata::default();
            return;
        };

        self.preload_inflight.remove(&path);
        let load_res = if let Some(cached) = self.preload_cache.remove(&path) {
            Ok(cached)
        } else {
            load_image_from_path(&path)
        };

        match load_res {
            Ok(data) => {
                let active = data.active_image().clone();
                let (w, h) = active.dimensions();
                self.metadata = read_metadata(&path, w, h);
                self.info_edit_text = format!("{} ({} x {})", self.metadata.file_name, w, h);
                self.resize_w_str = w.to_string();
                self.resize_h_str = h.to_string();
                self.resize_pct = 100.0;
                self.base_rgba = Some(active);
                self.loaded = Some(data);
                self.texture_dirty = true;
                self.fit_mode = true;
                self.pan_offset = Vec2::ZERO;
                self.update_fit_zoom();
                self.enqueue_adjacent_preloads();
            }
            Err(e) => {
                self.notify(e);
            }
        }
    }

    pub fn can_step_now(&mut self) -> bool {
        let min_dt = Duration::from_secs_f64(1.0 / self.config.max_step_hz.max(1) as f64);
        if self.last_step_time.elapsed() >= min_dt {
            self.last_step_time = Instant::now();
            true
        } else {
            false
        }
    }

    fn begin_slide_transition(&mut self, direction: i8) {
        self.thumb_active_started = Instant::now();
        if direction == 0
            || !self.config.smooth_animations
            || self.screenshot_path.is_some()
        {
            self.slide_anim = None;
            return;
        }
        let Some(prev_tex) = self.main_texture.take() else {
            return;
        };
        let Some(base) = &self.base_rgba else {
            return;
        };
        let prev_size = Vec2::new(
            (base.width() as f64 * self.zoom_scale) as f32,
            (base.height() as f64 * self.zoom_scale) as f32,
        );
        self.slide_anim = Some(SlideTransitionState {
            prev_texture: prev_tex,
            prev_size,
            prev_pan: self.pan_offset,
            start_time: Instant::now(),
            duration_sec: 0.32, // Picasa transition window (0x42c9d8/0x422e70)
            direction,
        });
    }

    pub fn step_dir(&mut self, delta: isize, use_throttle: bool) -> bool {
        if self.files.len() <= 1 || (use_throttle && !self.can_step_now()) {
            return false;
        }
        let dir = if delta >= 0 { 1 } else { -1 };
        if self.ring.step(delta).is_some() {
            self.begin_slide_transition(dir);
            self.load_current_image();
            true
        } else {
            false
        }
    }

    pub fn step_prev(&mut self) {
        self.step_dir(-1, true);
    }

    pub fn step_next(&mut self) {
        self.step_dir(1, true);
    }

    pub fn select_index(&mut self, idx: usize) {
        if idx < self.files.len() {
            let old = self.ring.current();
            let dir = if idx == old {
                0
            } else if idx > old {
                1
            } else {
                -1
            };
            self.ring.set_current(idx);
            self.begin_slide_transition(dir);
            self.load_current_image();
        }
    }

    pub fn compute_fit_zoom(&self) -> f64 {
        let Some(img) = &self.base_rgba else {
            return 1.0;
        };
        let (iw, ih) = (img.width() as f64, img.height() as f64);
        let vw = (self.last_viewport_size.x as f64 - 4.0).max(32.0);
        let vh = (self.last_viewport_size.y as f64 - 4.0).max(32.0);
        if iw <= 0.0 || ih <= 0.0 {
            return 1.0;
        }
        let s = (vw / iw).min(vh / ih);
        if self.config.stretch { s } else { s.min(1.0) }
    }

    pub fn update_fit_zoom(&mut self) {
        if !self.fit_mode {
            return;
        }
        self.zoom_anim.active = false;
        self.zoom_scale = self.compute_fit_zoom();
        self.pan_offset = Vec2::ZERO;
    }

    pub fn start_zoom_anim(&mut self, target_scale: f64, target_pan: Vec2, omega: f64) {
        self.zoom_hud_until = Some(Instant::now() + Duration::from_millis(900));
        if !self.config.smooth_animations || self.screenshot_path.is_some() {
            self.zoom_anim.active = false;
            self.zoom_anim.vel_ln = 0.0;
            self.zoom_scale = target_scale;
            self.pan_offset = target_pan;
            return;
        }
        let was_active = self.zoom_anim.active;
        if !was_active {
            self.zoom_anim.vel_ln = 0.0;
            self.zoom_anim.last_tick = Instant::now();
        }
        self.zoom_anim.active = true;
        self.zoom_anim.omega = omega.clamp(4.0, 40.0);
        self.zoom_anim.start_scale = self.zoom_scale.max(1e-5);
        self.zoom_anim.target_scale = target_scale.max(1e-5);
        self.zoom_anim.start_pan = self.pan_offset;
        self.zoom_anim.target_pan = target_pan;
    }

    pub fn zoom_pinch(&mut self, factor: f64, anchor_vp: Option<Pos2>, vp_rect: Rect) {
        let Some(img) = &self.base_rgba else {
            return;
        };
        if (factor - 1.0).abs() < 1e-4 {
            return;
        }
        let ref_scale = if self.zoom_anim.active {
            self.zoom_anim.target_scale
        } else {
            self.zoom_scale
        };
        let ref_pan = if self.zoom_anim.active {
            self.zoom_anim.target_pan
        } else {
            self.pan_offset
        };
        let clamped_factor = factor.clamp(0.90, 1.12);
        let new_scale = (ref_scale * clamped_factor).clamp(0.01, 100.0);
        let max_dim = (img.width().max(img.height()) as f64) * new_scale;
        if max_dim < 1e-5 || (max_dim > 15000.0 && clamped_factor > 1.0) {
            return;
        }
        self.fit_mode = false;
        let new_pan = if let Some(cursor) = anchor_vp {
            let center = vp_rect.center() + ref_pan;
            let rel = cursor - center;
            let ratio = (new_scale / ref_scale) as f32;
            let new_center = cursor - rel * ratio;
            new_center - vp_rect.center()
        } else {
            ref_pan
        };
        self.start_zoom_anim(new_scale, new_pan, 16.0);
    }

    pub fn tick_animations(&mut self) -> bool {
        let mut animating = false;

        if self.zoom_anim.active {
            let dt = self
                .zoom_anim
                .last_tick
                .elapsed()
                .as_secs_f64()
                .clamp(0.0005, 0.05);
            self.zoom_anim.last_tick = Instant::now();

            let x = self.zoom_scale.max(1e-5).ln();
            let target_x = self.zoom_anim.target_scale.max(1e-5).ln();
            let diff = x - target_x;
            let pan_rem = (self.pan_offset - self.zoom_anim.target_pan).length();
            let vel = self.zoom_anim.vel_ln;

            if diff.abs() < 2e-4 && vel.abs() < 2e-3 && pan_rem < 0.2 {
                self.zoom_scale = self.zoom_anim.target_scale;
                self.pan_offset = self.zoom_anim.target_pan;
                self.zoom_anim.vel_ln = 0.0;
                self.zoom_anim.active = false;
            } else {
                // Critically damped spring in log-scale: C1-continuous, zero kink, zero overshoot
                let (cur_s, new_vel) = step_zoom_spring(
                    self.zoom_scale,
                    self.zoom_anim.target_scale,
                    vel,
                    self.zoom_anim.omega,
                    dt,
                );

                let pan_t = if (self.zoom_anim.target_scale - self.zoom_anim.start_scale).abs()
                    > 1e-6
                {
                    ((cur_s - self.zoom_anim.start_scale)
                        / (self.zoom_anim.target_scale - self.zoom_anim.start_scale))
                        .clamp(0.0, 1.0)
                } else {
                    1.0
                };
                self.zoom_scale = cur_s;
                self.pan_offset = self.zoom_anim.start_pan
                    + (self.zoom_anim.target_pan - self.zoom_anim.start_pan) * (pan_t as f32);
                self.zoom_anim.vel_ln = new_vel;
                animating = true;
            }
        }

        if let Some(slide) = &self.slide_anim {
            if slide.start_time.elapsed().as_secs_f64() >= slide.duration_sec {
                self.slide_anim = None;
            } else {
                animating = true;
            }
        }

        if let Some(until) = self.zoom_hud_until {
            if Instant::now() < until {
                animating = true;
            } else {
                self.zoom_hud_until = None;
            }
        }

        if self.config.thumbnail_animations && self.config.show_thumbnails && !self.files.is_empty()
        {
            if !self.thumb_inflight.is_empty()
                || self.thumb_active_started.elapsed().as_secs_f64() < 0.28
                || self
                    .thumb_reveal
                    .values()
                    .any(|t| t.elapsed().as_secs_f64() < 0.26)
            {
                animating = true;
            }
        }

        animating
    }

    pub fn toggle_scale_switch(&mut self) {
        if self.base_rgba.is_none() {
            return;
        }
        if self.fit_mode {
            self.fit_mode = false;
            // Smooth spring zoom to 1:1 (omega = 9.5 rad/s ~ 0.55s settle)
            self.start_zoom_anim(1.0, Vec2::ZERO, 9.5);
        } else {
            self.fit_mode = true;
            let fit_s = self.compute_fit_zoom();
            self.start_zoom_anim(fit_s, Vec2::ZERO, 9.5);
        }
    }

    pub fn zoom_by(&mut self, delta: f64, anchor_vp: Option<Pos2>, vp_rect: Rect, alt: bool) {
        let Some(img) = &self.base_rgba else {
            return;
        };
        let d = if alt { delta / 100.0 } else { delta };
        let ref_scale = if self.zoom_anim.active {
            self.zoom_anim.target_scale
        } else {
            self.zoom_scale
        };
        let ref_pan = if self.zoom_anim.active {
            self.zoom_anim.target_pan
        } else {
            self.pan_offset
        };

        // Picasa Photo Viewer wheel factor (0x42fb9d: 1.15^(steps)) when smooth animations enabled,
        // or OPV linear step compatibility.
        let steps = d / 0.1;
        let factor = if self.config.smooth_animations {
            1.15_f64.powf(steps)
        } else if d >= 0.0 {
            1.0 + d
        } else {
            1.0 / (1.0 - d)
        };
        let new_scale = (ref_scale * factor).clamp(0.01, 100.0);
        let max_dim = (img.width().max(img.height()) as f64) * new_scale;
        if max_dim < 1e-5 || (max_dim > 15000.0 && d > 0.0) {
            return;
        }
        self.fit_mode = false;

        let new_pan = if let Some(cursor) = anchor_vp {
            let center = vp_rect.center() + ref_pan;
            let rel = cursor - center;
            let ratio = (new_scale / ref_scale) as f32;
            let new_center = cursor - rel * ratio;
            new_center - vp_rect.center()
        } else {
            ref_pan
        };

        self.start_zoom_anim(new_scale, new_pan, 16.0);
    }

    pub fn image_screen_rect(&self, vp_rect: Rect) -> Option<Rect> {
        let img = self.base_rgba.as_ref()?;
        let w = (img.width() as f64 * self.zoom_scale) as f32;
        let h = (img.height() as f64 * self.zoom_scale) as f32;
        let center = vp_rect.center() + self.pan_offset;
        Some(Rect::from_center_size(center, Vec2::new(w, h)))
    }

    pub fn screen_to_image_px(&self, pos: Pos2, vp_rect: Rect) -> Option<(i32, i32)> {
        let img_rect = self.image_screen_rect(vp_rect)?;
        let img = self.base_rgba.as_ref()?;
        let nx = (pos.x - img_rect.min.x) / img_rect.width().max(1e-4);
        let ny = (pos.y - img_rect.min.y) / img_rect.height().max(1e-4);
        let px = (nx * img.width() as f32).floor() as i32;
        let py = (ny * img.height() as f32).floor() as i32;
        Some((px, py))
    }

    pub fn ensure_texture(&mut self, ctx: &Context) {
        let want_nearest =
            !self.zoom_anim.active && self.zoom_scale >= self.config.scaling_threshold as f64;
        let filter_changed = self.main_texture.is_some() && want_nearest != self.last_tex_nearest;
        if !self.texture_dirty && !filter_changed {
            return;
        }
        self.texture_dirty = false;
        let Some(base) = &self.base_rgba else {
            self.main_texture = None;
            return;
        };
        let combined = combine_adjustments(&self.image_color, &self.config.viewer_color);
        let color_img = if combined.is_identity() {
            // Fast zero-clone upload when no color filters are active
            let (w, h) = base.dimensions();
            ColorImage::from_rgba_unmultiplied([w as usize, h as usize], base.as_raw())
        } else {
            let processed = apply_color_shader1(base, &combined);
            let (w, h) = processed.dimensions();
            ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &processed)
        };
        let opts = if want_nearest {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        self.last_tex_nearest = want_nearest;
        if let Some(tex) = &mut self.main_texture {
            tex.set(color_img, opts);
        } else {
            self.main_texture = Some(ctx.load_texture("main_image", color_img, opts));
        }
    }

    pub fn commit_image(&mut self, new_img: RgbaImage, mark_dirty: bool) {
        let (w, h) = new_img.dimensions();
        self.metadata.width = w;
        self.metadata.height = h;
        self.resize_w_str = w.to_string();
        self.resize_h_str = h.to_string();
        self.base_rgba = Some(new_img);
        self.texture_dirty = true;
        if mark_dirty {
            self.dirty = true;
        }
        if self.fit_mode {
            self.update_fit_zoom();
        }
    }

    pub fn reset_all(&mut self) {
        self.image_color = ColorAdjustments::default();
        self.free_rotate_base = None;
        self.free_rotate_angle = 0.0;
        self.crop_img_rect = None;
        self.load_current_image();
        self.notify("Reset");
    }

    pub fn reset_image_effects(&mut self) {
        if !self.image_color.is_identity() {
            self.redo_color = Some(self.image_color.clone());
        }
        self.image_color = ColorAdjustments::default();
        self.texture_dirty = true;
    }

    pub fn redo_image_effects(&mut self) {
        if let Some(prev) = self.redo_color.take() {
            self.image_color = prev;
            self.texture_dirty = true;
        }
    }

    pub fn apply_rotate(&mut self, cw: bool) {
        let Some(img) = self.base_rgba.take() else {
            return;
        };
        let rotated = if cw {
            rotate_90_cw(&img)
        } else {
            rotate_90_ccw(&img)
        };
        self.free_rotate_base = None;
        self.free_rotate_angle = 0.0;
        self.crop_img_rect = None;
        self.commit_image(rotated, true);
    }

    pub fn apply_mirror(&mut self, horizontal: bool) {
        let Some(img) = self.base_rgba.take() else {
            return;
        };
        let flipped = if horizontal {
            mirror_horizontal(&img)
        } else {
            mirror_vertical(&img)
        };
        self.free_rotate_base = None;
        self.free_rotate_angle = 0.0;
        self.commit_image(flipped, true);
    }

    pub fn free_rotate_step(&mut self, delta_deg: f64) {
        if self.free_rotate_base.is_none() {
            self.free_rotate_base = self.base_rgba.clone();
            self.free_rotate_angle = 0.0;
        }
        let Some(base) = &self.free_rotate_base else {
            return;
        };
        self.free_rotate_angle += delta_deg;
        let rotated = rotate_and_crop_same_size(base, self.free_rotate_angle);
        self.commit_image(rotated, true);
    }

    pub fn free_rotate_reset(&mut self) {
        self.free_rotate_base = None;
    }

    pub fn active_pixel_rect(&self) -> Option<PixelRect> {
        let r = self.crop_img_rect?;
        let img = self.base_rgba.as_ref()?;
        let iw = img.width() as f32;
        let ih = img.height() as f32;
        let x0 = r[0].min(r[2]).clamp(0.0, iw).floor() as u32;
        let y0 = r[1].min(r[3]).clamp(0.0, ih).floor() as u32;
        let x1 = r[0].max(r[2]).clamp(0.0, iw).ceil() as u32;
        let y1 = r[1].max(r[3]).clamp(0.0, ih).ceil() as u32;
        if x1 > x0 && y1 > y0 {
            Some(PixelRect {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
            })
        } else {
            None
        }
    }

    pub fn select_all(&mut self, vp_rect: Rect) {
        let Some(img) = &self.base_rgba else {
            return;
        };
        if let Some(img_rect) = self.image_screen_rect(vp_rect) {
            let vis = vp_rect.intersect(img_rect);
            if vis.width() > 1.0 && vis.height() > 1.0 {
                let x0 = ((vis.min.x - img_rect.min.x) / img_rect.width()) * img.width() as f32;
                let y0 = ((vis.min.y - img_rect.min.y) / img_rect.height()) * img.height() as f32;
                let x1 = ((vis.max.x - img_rect.min.x) / img_rect.width()) * img.width() as f32;
                let y1 = ((vis.max.y - img_rect.min.y) / img_rect.height()) * img.height() as f32;
                self.crop_img_rect = Some([x0, y0, x1, y1]);
                return;
            }
        }
        self.crop_img_rect = Some([0.0, 0.0, img.width() as f32, img.height() as f32]);
    }

    pub fn apply_crop(&mut self) {
        let Some(rect) = self.active_pixel_rect() else {
            return;
        };
        let Some(img) = self.base_rgba.take() else {
            return;
        };
        let cropped = crop_image(&img, rect);
        self.crop_img_rect = None;
        self.commit_image(cropped, true);
    }

    pub fn apply_delete_selection(&mut self) {
        let Some(rect) = self.active_pixel_rect() else {
            return;
        };
        let Some(mut img) = self.base_rgba.take() else {
            return;
        };
        let fill = self.config.background.to_rgba();
        delete_selection(&mut img, rect, fill);
        if fill[3] < 255 {
            self.force_png_save = true;
        }
        self.crop_img_rect = None;
        self.commit_image(img, true);
    }

    pub fn apply_insert_selection(&mut self) {
        let Some(rect) = self.active_pixel_rect() else {
            return;
        };
        let Some(mut img) = self.base_rgba.take() else {
            return;
        };
        insert_selection_inpaint(&mut img, rect);
        self.crop_img_rect = None;
        self.commit_image(img, true);
    }

    pub fn apply_noise_removal(&mut self) {
        let Some(img) = self.base_rgba.take() else {
            return;
        };
        let smoothed = apply_noise_removal_shader2(&img, 1.2);
        self.commit_image(smoothed, true);
    }

    pub fn apply_resize(&mut self) {
        let Ok(w) = self.resize_w_str.trim().parse::<u32>() else {
            self.notify("Invalid width value");
            return;
        };
        let Ok(h) = self.resize_h_str.trim().parse::<u32>() else {
            self.notify("Invalid height value");
            return;
        };
        if w == 0 || h == 0 {
            self.notify("Invalid dimensions");
            return;
        }
        let Some(img) = self.base_rgba.take() else {
            return;
        };
        let resized = resize_image(&img, w, h);
        self.show_resize_window = false;
        self.commit_image(resized, true);
    }

    pub fn rendered_output_image(&self) -> Option<RgbaImage> {
        let base = self.base_rgba.as_ref()?;
        Some(apply_color_shader1(base, &self.image_color))
    }

    pub fn open_file_dialog(&mut self) {
        let _modal_guard = platform::ModalElevationGuard::pause();
        let mut dlg = rfd::FileDialog::new();
        if !self.config.last_directory.is_empty() {
            dlg = dlg.set_directory(&self.config.last_directory);
        }
        if let Some(paths) = dlg.pick_files() {
            if paths.len() == 1 {
                self.open_path(&paths[0]);
            } else if !paths.is_empty() {
                self.open_multiple(paths);
            }
        }
    }

    pub fn save_current(&mut self, save_as: bool, selection_only: bool) {
        let Some(full_img) = self.rendered_output_image() else {
            return;
        };
        let to_save = if selection_only {
            if let Some(rect) = self.active_pixel_rect() {
                crop_image(&full_img, rect)
            } else {
                full_img
            }
        } else {
            full_img
        };

        let needs_png = self.force_png_save || image_has_transparency(&to_save);
        let current_supports_alpha = self
            .current_file()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .map(|s| matches!(s.to_ascii_lowercase().as_str(), "png" | "tif" | "tiff" | "gif"))
            .unwrap_or(false);
        let must_prompt_for_png = !save_as && needs_png && !current_supports_alpha;

        let target = if save_as || self.current_file().is_none() || self.is_temp_image || must_prompt_for_png {
            let _modal_guard = platform::ModalElevationGuard::pause();
            let mut dlg = rfd::FileDialog::new()
                .add_filter("PNG", &["png"])
                .add_filter("JPEG", &["jpg", "jpeg"])
                .add_filter("BMP", &["bmp"])
                .add_filter("TIFF", &["tif", "tiff"])
                .add_filter("GIF", &["gif"]);
            if !self.config.last_directory.is_empty() {
                dlg = dlg.set_directory(&self.config.last_directory);
            }
            let def_ext = if needs_png {
                ".png"
            } else {
                self.config.default_save_format.as_str()
            };
            let def_name = self
                .current_file()
                .and_then(|p| p.file_stem())
                .map(|s| format!("{}{}", s.to_string_lossy(), def_ext))
                .unwrap_or_else(|| format!("image{def_ext}"));
            dlg = dlg.set_file_name(def_name);
            let Some(mut p) = dlg.save_file() else {
                return;
            };
            if needs_png {
                let chosen_ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if chosen_ext == "jpg" || chosen_ext == "jpeg" {
                    p.set_extension("png");
                }
            }
            p
        } else {
            self.current_file().unwrap().clone()
        };

        match save_image_to_path(&to_save, &target, self.config.jpeg_quality) {
            Ok(()) => {
                self.dirty = false;
                if target
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.eq_ignore_ascii_case("png"))
                    .unwrap_or(false)
                {
                    self.force_png_save = false;
                }
                if let Some(md) = fs::metadata(&target).ok() {
                    self.metadata.file_size_bytes = md.len();
                }
                self.notify(format!("Saved {}", target.display()));
                if (save_as || must_prompt_for_png) && !selection_only {
                    self.open_path(&target);
                }
            }
            Err(e) => self.notify(format!("Save failed: {e}")),
        }
    }

    pub fn copy_to_clipboard(&mut self) {
        let Some(full_img) = self.rendered_output_image() else {
            return;
        };
        let to_copy = if let Some(rect) = self.active_pixel_rect() {
            crop_image(&full_img, rect)
        } else {
            full_img
        };
        let (w, h) = to_copy.dimensions();
        let Ok(mut cb) = arboard::Clipboard::new() else {
            self.notify("Clipboard unavailable");
            return;
        };
        let img_data = arboard::ImageData {
            width: w as usize,
            height: h as usize,
            bytes: std::borrow::Cow::Owned(to_copy.into_raw()),
        };
        if cb.set_image(img_data).is_ok() {
            self.notify("Copied to clipboard");
        }
    }

    pub fn paste_from_clipboard(&mut self) {
        let Ok(mut cb) = arboard::Clipboard::new() else {
            self.notify("Clipboard unavailable");
            return;
        };
        let Ok(img_data) = cb.get_image() else {
            self.notify("No image in clipboard");
            return;
        };
        let Some(rgba) = RgbaImage::from_raw(
            img_data.width as u32,
            img_data.height as u32,
            img_data.bytes.into_owned(),
        ) else {
            return;
        };

        if let Some(rect) = self.active_pixel_rect() {
            if let Some(mut base) = self.base_rgba.take() {
                let resized = resize_image(&rgba, rect.w, rect.h);
                for y in 0..rect.h {
                    for x in 0..rect.w {
                        let tx = rect.x + x;
                        let ty = rect.y + y;
                        if tx < base.width() && ty < base.height() {
                            let src = resized.get_pixel(x, y).0;
                            let dst = base.get_pixel(tx, ty).0;
                            let sa = src[3] as f32 / 255.0;
                            let out = [
                                (src[0] as f32 * sa + dst[0] as f32 * (1.0 - sa)) as u8,
                                (src[1] as f32 * sa + dst[1] as f32 * (1.0 - sa)) as u8,
                                (src[2] as f32 * sa + dst[2] as f32 * (1.0 - sa)) as u8,
                                dst[3].max(src[3]),
                            ];
                            base.put_pixel(tx, ty, image::Rgba(out));
                        }
                    }
                }
                self.crop_img_rect = None;
                self.commit_image(base, true);
                return;
            }
        }

        self.is_temp_image = true;
        self.metadata = ImageMetadata {
            file_name: "pasted image".into(),
            width: rgba.width(),
            height: rgba.height(),
            file_size_bytes: (rgba.width() * rgba.height() * 4) as u64,
            ..Default::default()
        };
        self.info_edit_text = format!("pasted image ({} x {})", rgba.width(), rgba.height());
        self.fit_mode = true;
        self.commit_image(rgba, true);
    }

    pub fn request_delete(&mut self, permanent: bool) {
        if self.current_file().is_none() {
            return;
        }
        if permanent && !self.config.never_ask_perm_delete {
            self.delete_prompt = DeletePrompt::Permanent;
        } else if !permanent && !self.config.never_ask_trash {
            self.delete_prompt = DeletePrompt::Trash;
        } else {
            self.execute_delete(permanent);
        }
    }

    pub fn execute_delete(&mut self, permanent: bool) {
        self.delete_prompt = DeletePrompt::None;
        let idx = self.ring.current();
        let Some(path) = self.files.get(idx).cloned() else {
            return;
        };
        let res = if permanent {
            fs::remove_file(&path).map_err(|e| e.to_string())
        } else {
            trash::delete(&path).map_err(|e| e.to_string())
        };
        match res {
            Ok(()) => {
                self.files.remove(idx);
                self.thumb_cache.remove(&path);
                let new_idx = if self.files.is_empty() {
                    0
                } else {
                    idx.min(self.files.len() - 1)
                };
                self.ring.init(self.files.len(), new_idx);
                self.load_current_image();
                self.notify(if permanent {
                    "Deleted permanently"
                } else {
                    "Moved to Trash"
                });
            }
            Err(e) => self.notify(format!("Delete failed: {e}")),
        }
    }

    pub fn apply_rename(&mut self) {
        let idx = self.ring.current();
        let Some(old_path) = self.files.get(idx).cloned() else {
            return;
        };
        let new_name = self.rename_text.trim();
        if new_name.is_empty() {
            return;
        }
        let Some(parent) = old_path.parent() else {
            return;
        };
        let mut new_path = parent.join(new_name);
        if new_path.extension().is_none() {
            if let Some(ext) = old_path.extension() {
                new_path.set_extension(ext);
            }
        }
        if let Err(e) = fs::rename(&old_path, &new_path) {
            self.notify(format!("Rename failed: {e}"));
            return;
        }
        self.files[idx] = new_path;
        self.rename_open = false;
        self.load_current_image();
    }

    pub fn is_transparent_overlay(&self) -> bool {
        self.config.background == BackgroundMode::Transparent || self.config.overlay_opacity < 0.99
    }

    pub fn native_fullscreen_active(&self) -> bool {
        self.fullscreen && !self.overlay_fullscreen
    }

    pub fn set_background_mode(&mut self, bg: BackgroundMode) {
        self.config.background = bg;
        self.topmost_promote_frames = 4;
        if self.config.background == BackgroundMode::Transparent && self.native_fullscreen_active() {
            self.pending_exit_native_fullscreen = true;
            self.overlay_fullscreen = true;
            self.overlay_bounds_dirty = true;
            self.overlay_bounds_frames = 2;
        }
        if self.config.background == BackgroundMode::Transparent && self.config.overlay_opacity >= 0.99 {
            let has_alpha = self.base_rgba.as_ref().map(image_has_transparency).unwrap_or(false);
            if !has_alpha {
                self.notify("Transparent margins active — click Ghost or Alt+Down for semi-translucent overlay");
            }
        }
        self.config.save();
    }

    pub fn set_overlay_opacity(&mut self, ctx: &Context, alpha: f32) {
        let clamped = alpha.clamp(0.10, 1.0);
        self.config.overlay_opacity = clamped;
        if clamped < 0.99 {
            if self.config.background != BackgroundMode::Transparent {
                self.config.background = BackgroundMode::Transparent;
            }
            if self.native_fullscreen_active() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                self.overlay_fullscreen = true;
                self.overlay_bounds_dirty = true;
                self.overlay_bounds_frames = 2;
            }
        }
        self.topmost_promote_frames = 4;
        self.config.save();
    }

    pub fn toggle_ghost_compare(&mut self, ctx: &Context) {
        if self.config.overlay_opacity < 0.95 {
            self.set_overlay_opacity(ctx, 1.0);
            self.notify("Solid overlay (100% opacity)");
        } else {
            self.set_overlay_opacity(ctx, 0.58);
            if !self.config.always_on_top {
                self.set_always_on_top(ctx, true);
            }
            self.notify("Ghost overlay (58% opacity + Always on top)");
        }
    }

    pub fn set_click_through(&mut self, ctx: &Context, on: bool) {
        self.click_through = on;
        self.click_through_dirty = true;
        if on {
            self.show_context_menu = false;
            if !self.config.always_on_top {
                self.set_always_on_top(ctx, true);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(true));
            self.notify("Screen control handed to app behind — press \\ anytime to take back control");
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(false));
            self.topmost_promote_frames = 4;
            self.notify("Screen control returned to Picasa Rebirth (press \\ to hand over)");
        }
    }

    pub fn toggle_click_through(&mut self, ctx: &Context) {
        let next = !self.click_through;
        self.set_click_through(ctx, next);
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.config.apply_theme_mode(mode);
        self.config.save();
    }

    pub fn apply_background_fill_brush(&mut self, cx: i32, cy: i32, remover: bool) {
        let Some(mut img) = self.base_rgba.take() else {
            return;
        };
        let fill = self.config.background.to_rgba();
        if fill[3] < 255 {
            self.force_png_save = true;
        }
        if remover {
            let [bw, bh] = self.config.remover_size;
            make_transparent_key(&mut img, cx, cy, bw, bh, fill);
        } else {
            let [bw, bh] = self.config.eraser_size;
            paint_transparent(&mut img, cx, cy, bw, bh, fill);
        }
        self.commit_image(img, true);
    }

    pub fn auto_remove_background(&mut self) {
        let Some(mut img) = self.base_rgba.take() else {
            self.notify("Open an image first");
            return;
        };
        let changed = remove_background_from_edges(&mut img, self.bg_tolerance);
        self.force_png_save = true;
        if self.config.background != BackgroundMode::Transparent {
            self.set_background_mode(BackgroundMode::Transparent);
        }
        self.commit_image(img, changed);
        if changed {
            self.notify("Removed background to transparent PNG (Ctrl+S to save)");
        } else {
            self.notify("No edge background matched; try raising tolerance");
        }
    }

    pub fn sample_pixel_as_background(&mut self, cx: i32, cy: i32) {
        let Some(img) = &self.base_rgba else {
            return;
        };
        if cx >= 0 && cy >= 0 && (cx as u32) < img.width() && (cy as u32) < img.height() {
            let p = img.get_pixel(cx as u32, cy as u32).0;
            self.set_background_mode(BackgroundMode::Custom(p));
        }
    }

    pub fn title_summary(&self) -> String {
        let mut parts = Vec::new();
        if self.config.show_app_name {
            parts.push("Picasa Rebirth".to_string());
        }
        if self.base_rgba.is_some() && self.config.show_scale {
            parts.push(format!("{}%", (self.zoom_scale * 100.0).round() as i64));
        }
        if self.config.show_filename && !self.metadata.file_name.is_empty() {
            let star = if self.dirty { "*" } else { "" };
            parts.push(format!("{star}{}", self.metadata.file_name));
        }
        if self.config.show_date && !self.metadata.date_taken.is_empty() {
            parts.push(self.metadata.date_taken.clone());
        }
        if self.config.show_time && !self.metadata.time_taken.is_empty() {
            parts.push(self.metadata.time_taken.clone());
        }
        if self.config.show_dimensions && self.metadata.width > 0 {
            parts.push(format!("{} x {}", self.metadata.width, self.metadata.height));
        }
        if self.config.show_filesize && self.metadata.file_size_bytes > 0 {
            parts.push(format_file_size(self.metadata.file_size_bytes));
        }
        if self.files.len() > 1 {
            parts.push(format!("[{}/{}]", self.ring.current() + 1, self.files.len()));
        }
        if parts.is_empty() {
            "Picasa Rebirth".to_string()
        } else {
            parts.join("  |  ")
        }
    }

    pub fn set_always_on_top(&mut self, ctx: &Context, on: bool) {
        self.config.always_on_top = on;
        if on && self.native_fullscreen_active() {
            // Switch native opaque fullscreen Space into borderless transparent overlay fullscreen
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
            self.overlay_fullscreen = true;
            self.overlay_bounds_dirty = true;
            self.overlay_bounds_frames = 2;
        }
        let lvl = if on {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(lvl));
        self.topmost_promote_frames = 4;
        self.config.save();
    }

    pub fn sync_window_flags(&mut self, ctx: &Context) {
        let dec = !self.fullscreen && self.config.border_style == BorderStyle::SystemDefault;
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(dec));
        if self.overlay_fullscreen {
            self.overlay_bounds_dirty = true;
            self.overlay_bounds_frames = 2;
        }
        if self.screenshot_path.is_none() {
            let lvl = if self.config.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(lvl));
            self.topmost_promote_frames = 4;
        }
    }

    pub fn toggle_fullscreen(&mut self, ctx: &Context) {
        self.fullscreen = !self.fullscreen;
        self.config.was_fullscreen = self.fullscreen;

        if self.fullscreen {
            let use_overlay = self.is_transparent_overlay() || self.config.always_on_top;
            if use_overlay {
                if self.saved_normal_outer.is_none() {
                    if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
                        self.saved_normal_outer = Some((r.min, r.size()));
                    }
                }
                self.overlay_fullscreen = true;
                self.overlay_bounds_dirty = true;
                self.overlay_bounds_frames = 2;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                if let Some(msz) = ctx.input(|i| i.viewport().monitor_size) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::ZERO));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(msz));
                }
            } else {
                self.overlay_fullscreen = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            }
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            let dec = self.config.border_style == BorderStyle::SystemDefault;
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(dec));
            if self.overlay_fullscreen {
                self.overlay_fullscreen = false;
                self.overlay_bounds_dirty = true;
                self.overlay_bounds_frames = 1;
                if let Some((pos, sz)) = self.saved_normal_outer.take() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(sz));
                }
            }
        }

        if self.screenshot_path.is_none() {
            let lvl = if self.config.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(lvl));
            self.topmost_promote_frames = 4;
        }
        if self.fit_mode {
            self.update_fit_zoom();
        }
        self.config.save();
    }

    pub fn cycle_border_style(&mut self, ctx: &Context) {
        self.config.border_style = self.config.border_style.next();
        let dec = !self.fullscreen && self.config.border_style == BorderStyle::SystemDefault;
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(dec));
        self.topmost_promote_frames = 3;
        self.notify(format!("Border style: {}", self.config.border_style.label()));
        self.config.save();
    }

    pub fn execute_key_combo(&mut self, combo: &KeyCombo, ctx: &Context, vp_rect: Rect) {
        if self.macro_state.recording {
            self.macro_state.steps.push(MacroStep::Key(combo.clone()));
        }

        let mapped = self.key_remap.remap(combo);
        let key = mapped.key.as_str();
        let ctrl = mapped.ctrl;
        let alt = mapped.alt;
        let shift = mapped.shift;
        let no_mods = !ctrl && !alt && !shift;

        match key {
            "None" => {}
            "Left" => {
                if ctrl && !alt && !shift {
                    self.apply_rotate(false);
                } else if shift && !ctrl && !alt {
                    self.apply_mirror(true);
                } else if alt && !ctrl && !shift {
                    self.free_rotate_step(-0.5);
                } else if no_mods {
                    self.step_prev();
                }
            }
            "Right" => {
                if ctrl && !alt && !shift {
                    self.apply_rotate(true);
                } else if shift && !ctrl && !alt {
                    self.apply_mirror(true);
                } else if alt && !ctrl && !shift {
                    self.free_rotate_step(0.5);
                } else if no_mods {
                    self.step_next();
                }
            }
            "Up" => {
                if shift && !ctrl && !alt {
                    self.apply_mirror(false);
                } else if alt && !ctrl && !shift {
                    self.set_overlay_opacity(ctx, self.config.overlay_opacity + 0.05);
                    self.notify(format!(
                        "Overlay opacity: {}%",
                        (self.config.overlay_opacity * 100.0).round() as i32
                    ));
                } else if ctrl && !alt && !shift {
                    self.fit_mode = true;
                    self.config.stretch = true;
                    self.update_fit_zoom();
                }
            }
            "Down" => {
                if shift && !ctrl && !alt {
                    self.apply_mirror(false);
                } else if alt && !ctrl && !shift {
                    self.set_overlay_opacity(ctx, self.config.overlay_opacity - 0.05);
                    self.notify(format!(
                        "Overlay opacity: {}%",
                        (self.config.overlay_opacity * 100.0).round() as i32
                    ));
                } else if ctrl && !alt && !shift {
                    self.fit_mode = true;
                    self.config.stretch = false;
                    self.update_fit_zoom();
                }
            }
            "R" if no_mods => self.step_prev(),
            "F" if no_mods => self.step_next(),
            "PageUp" => {
                if let Some(loaded) = &mut self.loaded {
                    if loaded.frames.len() > 1 {
                        loaded.current_frame = if loaded.current_frame == 0 {
                            loaded.frames.len() - 1
                        } else {
                            loaded.current_frame - 1
                        };
                        self.base_rgba = Some(loaded.active_image().clone());
                        self.texture_dirty = true;
                    }
                }
            }
            "PageDown" => {
                if let Some(loaded) = &mut self.loaded {
                    if loaded.frames.len() > 1 {
                        loaded.current_frame = (loaded.current_frame + 1) % loaded.frames.len();
                        self.base_rgba = Some(loaded.active_image().clone());
                        self.texture_dirty = true;
                    }
                }
            }
            "OemPlus" if !shift => self.zoom_by(0.1, None, vp_rect, alt),
            "OemMinus" if !shift => self.zoom_by(-0.1, None, vp_rect, alt),
            "Num0" | "E" if no_mods => self.toggle_scale_switch(),
            "Num0" if ctrl => self.toggle_scale_switch(),
            "Num1" if ctrl => {
                self.config.show_toolbar = !self.config.show_toolbar;
                self.config.save();
            }
            "Num2" if ctrl => {
                self.config.show_thumbnails = !self.config.show_thumbnails;
                self.config.save();
            }
            "Num3" if ctrl => {
                self.config.auto_hide_thumbnails = !self.config.auto_hide_thumbnails;
                self.config.save();
            }
            "A" if ctrl => self.select_all(vp_rect),
            "B" if ctrl => {
                if let Some(p) = self.current_file().cloned() {
                    match platform::set_desktop_wallpaper(&p) {
                        Ok(()) => self.notify("Desktop wallpaper updated"),
                        Err(e) => self.notify(e),
                    }
                }
            }
            "C" if ctrl => self.copy_to_clipboard(),
            "X" if ctrl => {
                self.copy_to_clipboard();
                self.apply_delete_selection();
            }
            "V" if ctrl => self.paste_from_clipboard(),
            "D" if ctrl => {
                self.config.show_info_bar = !self.config.show_info_bar;
                self.config.save();
            }
            "E" if ctrl => {
                if let Some(p) = self.current_file() {
                    platform::open_with_system(p);
                }
            }
            "F" if ctrl => {
                if let Some(p) = self.current_file() {
                    platform::show_in_folder(p);
                }
            }
            "G" if ctrl => {
                self.gif_maker.open = true;
            }
            "G" if alt && !ctrl && !shift => {
                self.toggle_ghost_compare(ctx);
            }
            "G" if shift => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.is_animated = !loaded.is_animated;
                }
            }
            "I" if ctrl => self.show_metadata_window = !self.show_metadata_window,
            "I" if shift => {
                if let Some((lat, lon)) = self.metadata.gps_lat_lon {
                    platform::open_url(&format!(
                        "https://www.google.com/maps/search/?api=1&query={lat},{lon}"
                    ));
                } else {
                    self.notify("No GPS metadata in this image");
                }
            }
            "K" if ctrl => self.keymap_editor_open = !self.keymap_editor_open,
            "M" if ctrl => self.show_macro_window = !self.show_macro_window,
            "N" if ctrl => self.apply_noise_removal(),
            "O" if ctrl => self.open_file_dialog(),
            "P" if ctrl => self.print_preview.open = !self.print_preview.open,
            "P" if shift => {
                if let Some(p) = self.current_file() {
                    if let Err(e) = platform::print_image_file(p) {
                        self.notify(e);
                    } else {
                        self.notify("Sent to printer");
                    }
                }
            }
            "Q" if ctrl => self.reset_image_effects(),
            "W" if ctrl => self.redo_image_effects(),
            "R" if ctrl => self.show_resize_window = !self.show_resize_window,
            "S" if ctrl && alt && !shift => self.save_current(true, false),
            "S" if ctrl && shift => self.save_current(true, true),
            "S" if ctrl => self.save_current(false, false),
            "T" if ctrl => {
                self.config_editor_text =
                    serde_json::to_string_pretty(&self.config).unwrap_or_default();
                self.show_config_window = true;
            }
            "Z" if ctrl => self.reset_all(),
            "Enter" => self.apply_crop(),
            "Delete" if !ctrl => {
                if self.crop_img_rect.is_some() {
                    self.apply_delete_selection();
                } else {
                    self.request_delete(shift);
                }
            }
            "Insert" => self.apply_insert_selection(),
            "Space" => {
                self.slideshow_active = !self.slideshow_active;
                self.last_slide_tick = Instant::now();
            }
            "F1" if ctrl => self.show_release_notes = !self.show_release_notes,
            "F1" => self.show_help_window = !self.show_help_window,
            "F2" if ctrl => {
                platform::show_in_folder(&AppConfig::config_path());
            }
            "F2" if shift => {
                self.config_editor_text =
                    serde_json::to_string_pretty(&self.config).unwrap_or_default();
                self.show_config_window = true;
            }
            "F2" => {
                if let Some(p) = self.current_file() {
                    self.rename_text = p
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    self.rename_open = true;
                }
            }
            "F3" => {
                self.config.fit_window = !self.config.fit_window;
                self.config.save();
            }
            "F4" if alt => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "F4" => {
                let next = !self.config.always_on_top;
                self.set_always_on_top(ctx, next);
            }
            "F5" => self.load_current_image(),
            "F6" if ctrl => {
                self.set_theme_mode(ThemeMode::Dark);
                self.set_background_mode(BackgroundMode::Black);
            }
            "F6" => self.set_background_mode(BackgroundMode::Black),
            "F7" if ctrl => {
                self.set_theme_mode(ThemeMode::Light);
                self.set_background_mode(BackgroundMode::White);
            }
            "F7" => self.set_background_mode(BackgroundMode::White),
            "F8" => {
                if self.native_fullscreen_active() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                }
                self.set_background_mode(BackgroundMode::Transparent);
            }
            "F9" => {
                self.slideshow_active = true;
                self.last_slide_tick = Instant::now();
            }
            "F10" => self.slideshow_active = false,
            "F11" => self.toggle_fullscreen(ctx),
            "F12" => self.cycle_border_style(ctx),
            "Backslash" if no_mods => self.toggle_click_through(ctx),
            "Escape" => {
                if self.config.exit_by_escape {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else if self.crop_img_rect.is_some() {
                    self.crop_img_rect = None;
                } else if self.show_context_menu {
                    self.show_context_menu = false;
                } else if self.config.show_info_bar {
                    self.config.show_info_bar = false;
                    self.config.save();
                } else {
                    self.slideshow_active = false;
                    if self.fullscreen {
                        self.toggle_fullscreen(ctx);
                    } else {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                }
            }
            _ => {}
        }
    }

    pub fn make_gif_now(&mut self) {
        if self.files.is_empty() {
            self.gif_maker.status = "No images loaded".into();
            return;
        }
        let _modal_guard = platform::ModalElevationGuard::pause();
        let Some(out) = rfd::FileDialog::new()
            .add_filter("GIF", &["gif"])
            .set_file_name("animation.gif")
            .save_file()
        else {
            return;
        };
        match make_gif_from_files(
            &self.files,
            &out,
            self.gif_maker.delay_ms,
            self.gif_maker.max_width,
            self.gif_maker.max_height,
            self.gif_maker.infinite_loop,
        ) {
            Ok(()) => {
                self.gif_maker.status = format!("Saved {}", out.display());
                self.notify("GIF created");
            }
            Err(e) => self.gif_maker.status = format!("Error: {e}"),
        }
    }

    pub fn step_macro_runner(&mut self, ctx: &Context, vp_rect: Rect) {
        if !self.macro_state.running {
            return;
        }
        if let Some(until) = self.macro_state.wait_until {
            if Instant::now() < until {
                ctx.request_repaint_after(Duration::from_millis(16));
                return;
            }
            self.macro_state.wait_until = None;
        }
        if self.macro_state.pc >= self.macro_state.steps.len() {
            self.macro_state.stop();
            return;
        }
        let step = self.macro_state.steps[self.macro_state.pc].clone();
        self.macro_state.pc += 1;
        match step {
            MacroStep::Key(combo) => self.execute_key_combo(&combo, ctx, vp_rect),
            MacroStep::DelayMs(ms) => {
                self.macro_state.wait_until = Some(Instant::now() + Duration::from_millis(ms));
            }
            MacroStep::LoopStart => {
                self.macro_state.loop_stack.push((self.macro_state.pc, 0));
            }
            MacroStep::LoopEnd(target) => {
                let limit = if target == 0 {
                    self.files.len().max(1)
                } else {
                    target
                };
                if let Some((start_pc, count)) = self.macro_state.loop_stack.last_mut() {
                    *count += 1;
                    if *count < limit {
                        self.macro_state.pc = *start_pc;
                    } else {
                        self.macro_state.loop_stack.pop();
                    }
                }
            }
        }
        ctx.request_repaint();
    }
}

/// Advances a log-scale critically damped spring by `dt` seconds.
/// Returns `(next_scale, next_vel_ln)`.
fn step_zoom_spring(
    cur_scale: f64,
    target_scale: f64,
    vel_ln: f64,
    omega: f64,
    dt: f64,
) -> (f64, f64) {
    let x = cur_scale.max(1e-5).ln();
    let target_x = target_scale.max(1e-5).ln();
    let diff = x - target_x;
    let e = (-omega * dt).exp();
    let c = vel_ln + omega * diff;
    let new_diff = (diff + c * dt) * e;
    let new_vel = (vel_ln - omega * c * dt) * e;
    ((target_x + new_diff).exp(), new_vel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_spring_converges_smoothly_without_overshoot() {
        let mut s = 1.0;
        let mut v = 0.0;
        let target = 2.5;
        for _ in 0..80 {
            let (ns, nv) = step_zoom_spring(s, target, v, 16.0, 1.0 / 120.0);
            assert!(ns >= s - 1e-12 && ns <= target + 1e-9);
            s = ns;
            v = nv;
        }
        assert!((s - target).abs() < 1e-3);
    }
}
