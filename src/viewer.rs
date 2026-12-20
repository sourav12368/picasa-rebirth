use crate::{
    app::Photos,
    config::{format_interval, ColorAdjustments, SlideshowMode},
    image_ops::{self, LoadedImageData, RingIndex},
};
use gpui::{point, Context, Point, RenderImage, Window};
use std::{path::PathBuf, sync::Arc, time::Instant};

pub type Pos = Point<f32>;
#[derive(Clone)]
pub struct Surface {
    pub texture: Arc<RenderImage>,
    pub size: Pos,
}
impl Surface {
    pub fn graded(src: &image::RgbaImage, viewer: &ColorAdjustments) -> Self {
        Self::make(&crate::effects::apply_color_shader1(src, viewer))
    }
    pub fn make(src: &image::RgbaImage) -> Self {
        let (w, h) = src.dimensions();
        let mut rgba = if w.max(h) > 8192 {
            let ratio = 8192. / w.max(h) as f32;
            image::imageops::thumbnail(
                src,
                (w as f32 * ratio).max(1.) as u32,
                (h as f32 * ratio).max(1.) as u32,
            )
        } else {
            src.clone()
        };
        for p in rgba.chunks_exact_mut(4) {
            p.swap(0, 2)
        }
        Self {
            texture: Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])),
            size: point(w as f32, h as f32),
        }
    }
}
#[derive(Default)]
pub struct Viewer {
    pub wake_pending: bool,
    pub active: bool,
    pub files: Vec<PathBuf>,
    pub ring: RingIndex,
    pub image: Option<LoadedImageData>,
    pub surface: Option<Surface>,
    pub retired: Vec<Surface>,
    pub previous: Option<(Surface, Instant, f32, Pos, f32)>,
    pub loading: bool,
    pub error: Option<String>,
    pub dirty: bool,
    pub generation: u64,
    pub viewport: Pos,
    pub zoom: f32,
    pub target: f32,
    pub pan: Pos,
    pub goal: Pos,
    pub fit: bool,
    pub omega: f32,
    pub velocity: f32,
    pub tick: Option<Instant>,
    pub drag: Option<(Pos, Pos)>,
    pub zoom_box: Option<(Pos, Pos)>,
    pub last_action: Option<Instant>,
    pub hud: Option<Instant>,
    pub slideshow: bool,
    pub slideshow_hud: Option<(String, Instant)>,
    pub slideshow_popover: bool,
    pub slideshow_manual_editing: bool,
    pub slideshow_manual_input: String,
    pub slideshow_manual_error: Option<String>,
    pub slideshow_manual_select_all: bool,
    pub slideshow_entered_fullscreen: bool,
    pub playing: bool,
    pub since: Option<Instant>,
    pub frame_time: Option<Instant>,
    pub menu: bool,
    pub menu_pos: Option<Pos>,
    pub menu_index: Option<usize>,
    pub submenu_open: Option<usize>,
    pub submenu_index: Option<usize>,
    pub strip_offset: f32,
    pub strip_goal: f32,
    pub hover: bool,
    pub edge: i8,
    pub last_step: Option<Instant>,
}
impl Viewer {
    pub fn release(&mut self, w: &mut Window) {
        for old in self.retired.drain(..) {
            let _ = w.drop_image(old.texture);
        }
    }
    pub fn show_slideshow_hud(&mut self, msg: impl Into<String>, now: Instant) {
        self.slideshow_hud = Some((msg.into(), now));
    }
    pub fn toggle_slideshow(
        &mut self,
        explicit: Option<bool>,
        mode: SlideshowMode,
        interval_sec: f32,
        now: Instant,
    ) -> bool {
        let next = explicit.unwrap_or(!self.slideshow);
        self.slideshow = next;
        if next {
            self.since = Some(now);
            let msg = match mode {
                SlideshowMode::ManualAdvance => "Slideshow · Manual advance".to_string(),
                SlideshowMode::Timer => format!("Slideshow · {}", format_interval(interval_sec)),
            };
            self.show_slideshow_hud(msg, now);
        } else {
            self.since = None;
            self.show_slideshow_hud("Paused", now);
        }
        next
    }
    pub fn close_menu(&mut self) {
        self.menu = false;
        self.menu_index = None;
        self.submenu_open = None;
        self.submenu_index = None;
    }
    pub fn close_slideshow_popover(&mut self) {
        self.slideshow_popover = false;
        self.slideshow_manual_editing = false;
        self.slideshow_manual_error = None;
        self.slideshow_manual_select_all = false;
    }
    pub fn current(&self) -> Option<&PathBuf> {
        self.files.get(self.ring.current())
    }
    pub fn fit_scale(&self, stretch: bool) -> f32 {
        let Some(surface) = &self.surface else {
            return 1.;
        };
        let scale = ((self.viewport.x - 4.).max(32.) / surface.size.x)
            .min((self.viewport.y - 4.).max(32.) / surface.size.y);
        if stretch {
            scale
        } else {
            scale.min(1.)
        }
    }
    pub fn set_fit(&mut self, fit: bool, stretch: bool, animate: bool) {
        self.fit = fit;
        self.target = if fit { self.fit_scale(stretch) } else { 1. };
        self.goal = point(0., 0.);
        self.omega = 9.5;
        if !animate {
            self.snap()
        }
    }
    pub fn snap(&mut self) {
        self.zoom = self.target;
        self.pan = self.goal;
        self.velocity = 0.
    }
    pub fn zoom_step(&mut self, d: f32, smooth: bool, pos: Pos) {
        let factor = if smooth {
            1.15_f32.powf(d / 0.1)
        } else if d >= 0. {
            1. + d
        } else {
            1. / (1. - d)
        };
        self.zoom_around(factor, pos)
    }
    pub fn zoom_around(&mut self, factor: f32, pos: Pos) {
        let scale = (self.target * factor).clamp(0.01, 100.);
        if factor > 1.
            && self
                .surface
                .as_ref()
                .is_some_and(|s| scale * s.size.x.max(s.size.y) > 15000.)
        {
            return;
        }
        self.fit = false;
        self.omega = 16.;
        let cursor = pos - self.viewport * 0.5;
        self.goal = cursor - (cursor - self.goal) * (scale / self.target.max(0.001));
        self.target = scale;
        self.hud = Some(Instant::now());
    }
    pub fn advance_zoom(&mut self, dt: f32, smooth: bool) -> bool {
        let dt = dt.clamp(0.0005, 0.05);
        self.omega = self.omega.clamp(4., 40.);
        if !smooth
            || self.target <= 0.
            || ((self.zoom.max(1e-5).ln() - self.target.ln()).abs() < 2e-4
                && self.velocity.abs() < 2e-3
                && (self.pan.x - self.goal.x).hypot(self.pan.y - self.goal.y) < 0.2)
        {
            self.snap();
            return false;
        }
        let diff = self.zoom.max(0.00001).ln() - self.target.ln();
        let e = (-self.omega * dt).exp();
        let c = self.velocity + self.omega * diff;
        let new_zoom = (self.target.ln() + (diff + c * dt) * e).exp();
        self.velocity = (self.velocity - self.omega * c * dt) * e;
        let ratio = if (self.zoom - self.target).abs() > 0.00001 {
            ((new_zoom - self.target) / (self.zoom - self.target)).clamp(0., 1.)
        } else {
            e
        };
        self.pan = self.goal + (self.pan - self.goal) * ratio;
        self.zoom = new_zoom;
        true
    }
    pub fn replace(&mut self, s: Surface) {
        if let Some(old) = self.surface.replace(s) {
            self.retired.push(old)
        }
    }
    pub fn frame(&mut self, d: isize, viewer: &ColorAdjustments) {
        if let Some(image) = &mut self.image {
            image.current_frame =
                (image.current_frame as isize + d).rem_euclid(image.frames.len() as isize) as usize;
            let surface = Surface::graded(image.active_image(), viewer);
            self.replace(surface);
            self.frame_time = Some(Instant::now())
        }
    }
    fn accept(&self, generation: u64, path: &PathBuf) -> bool {
        self.active && generation == self.generation && self.current() == Some(path)
    }
    pub fn invalidate(&mut self) {
        self.generation += 1;
        self.loading = false;
        self.error = None;
        self.image = None;
        self.retired.extend(self.surface.take());
        if let Some((s, ..)) = self.previous.take() {
            self.retired.push(s)
        }
    }
}

fn same_path(a: &std::path::Path, b: &std::path::Path) -> bool {
    if a == b {
        return true;
    }
    #[cfg(windows)]
    {
        a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn sibling_files(paths: Vec<PathBuf>, subfolders: bool, natural: bool) -> (Vec<PathBuf>, usize) {
    if paths.len() == 1 {
        let path = &paths[0];
        let mut files = path
            .parent()
            .map(|p| image_ops::collect_images_in_folder(p, subfolders, natural))
            .unwrap_or_default();
        let index = files
            .iter()
            .position(|p| same_path(p, path))
            .unwrap_or_else(|| {
                files.insert(0, path.clone());
                0
            });
        (files, index)
    } else {
        let mut files: Vec<_> = paths
            .into_iter()
            .filter(|p| image_ops::is_supported_image(p))
            .collect();
        if natural {
            files.sort_by(|a, b| {
                image_ops::natural_cmp(&a.to_string_lossy(), &b.to_string_lossy())
            })
        }
        (files, 0)
    }
}

impl Photos {
    pub fn return_library(&mut self, cx: &mut Context<Self>) {
        self.viewer.invalidate();
        self.clear_edit();
        self.viewer.active = false;
        self.viewer.files.clear();
        self.viewer.close_menu();
        self.viewer.menu_pos = None;
        self.viewer.close_slideshow_popover();
        self.viewer.slideshow = false;
        self.viewer.slideshow_hud = None;
        self.viewer.slideshow_entered_fullscreen = false;
        self.viewer.playing = false;
        self.input = None;
        if self.library.folders.is_empty()
            && !self.library.scanning
            && !self.config.library_roots.is_empty()
        {
            self.scan_roots(vec![], cx);
        }
        cx.notify()
    }
    pub fn open_index(&mut self, i: usize, cx: &mut Context<Self>) {
        let files = (0..self.library.count)
            .map(|n| self.library.file(n).clone())
            .collect();
        self.start_viewer(files, i, cx)
    }
    pub fn open_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let paths: Vec<_> = paths
            .into_iter()
            .map(|p| std::path::absolute(&p).unwrap_or(p))
            .collect();
        self.viewer.invalidate();
        self.viewer.active = true;
        self.viewer.loading = true;
        self.viewer.files.clear();
        let generation = self.viewer.generation;
        let natural = self.config.natural_sort;
        let subfolders = self.config.subfolders_at_folder_open;
        cx.spawn(async move |this, cx| {
            let (files, index) = cx
                .background_executor()
                .spawn(async move { sibling_files(paths, subfolders, natural) })
                .await;
            this.update(cx, |s, cx| {
                if s.viewer.generation == generation {
                    s.start_viewer(files, index, cx)
                }
            })
            .ok();
        })
        .detach();
        cx.notify()
    }
    pub fn start_viewer(&mut self, files: Vec<PathBuf>, i: usize, cx: &mut Context<Self>) {
        self.menu = None;
        self.menu_index = None;
        self.submenu_open = None;
        self.submenu_index = None;
        let v = &mut self.viewer;
        v.invalidate();
        v.files = files;
        v.active = true;
        v.close_menu();
        v.menu_pos = None;
        v.close_slideshow_popover();
        v.hover = false;
        v.ring.infinite_loop = self.config.loop_images;
        v.ring.init(v.files.len(), i);
        v.ring.set_random(self.config.random_order);
        let auto_start = self.config.slideshow_start && !self.screenshot;
        if auto_start {
            v.toggle_slideshow(
                Some(true),
                self.config.slideshow_mode,
                self.config.slide_time_sec,
                Instant::now(),
            );
        } else {
            v.slideshow = false;
            v.slideshow_hud = None;
        }
        v.last_action = Some(Instant::now());
        v.strip_offset = i as f32;
        self.load_current(0, cx)
    }
    pub fn navigate(&mut self, delta: isize, cx: &mut Context<Self>) {
        if !self.can_leave() {
            self.viewer.slideshow = false;
            return;
        }
        if self.viewer.ring.step(delta).is_some() {
            self.load_current(delta, cx)
        } else {
            self.viewer.slideshow = false
        }
    }
    pub fn load_current(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.clear_edit();
        let v = &mut self.viewer;
        let Some(path) = v.current().cloned() else {
            v.error = Some("No supported image selected".into());
            v.loading = false;
            cx.notify();
            return;
        };
        self.input = Some(path.clone());
        v.generation += 1;
        v.error = None;
        v.loading = true;
        v.dirty = false;
        self.tools.meta = Default::default();
        v.playing = false;
        v.close_menu();
        v.drag = None;
        v.zoom_box = None;
        v.strip_goal = v.ring.current() as f32;
        let generation = v.generation;
        let grade = self.config.viewer_color.clone();
        cx.spawn(async move |this, cx| {
            let source = path.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    let data = image_ops::load_image_from_path(&source)?;
                    let (w, h) = data.active_image().dimensions();
                    let meta = crate::metadata::read_metadata(&source, w, h);
                    let surface = Surface::graded(data.active_image(), &grade);
                    Ok::<_, String>((data, surface, meta))
                })
                .await;
            this.update(cx, |s, cx| {
                let v = &mut s.viewer;
                if !v.accept(generation, &path) {
                    return;
                }
                v.loading = false;
                v.since = Some(Instant::now());
                v.frame_time = v.since;
                if let Some((surface, ..)) = v.previous.take() {
                    v.retired.push(surface)
                }
                match result {
                    Ok((data, surface, meta)) => {
                        if delta != 0 && s.config.smooth_animations && !s.screenshot {
                            v.previous = v.surface.take().map(|old| {
                                (old, Instant::now(), v.zoom, v.pan, delta.signum() as f32)
                            });
                        }
                        v.playing = data.is_animated && !s.screenshot;
                        v.image = Some(data);
                        s.tools.meta = meta;
                        v.replace(surface);
                        v.set_fit(true, s.config.stretch, false);
                        if s.screenshot {
                            s.screenshot_dialog(cx);
                            s.apply_screenshot_overlay_env();
                            if let Ok(tab) = std::env::var("PICASA_EDIT_TAB") {
                                s.edit_open(match tab.as_str() {
                                    "tuning" => 1,
                                    "effects" => 2,
                                    _ => 0,
                                });
                            }
                        }
                    }
                    Err(e) => {
                        v.image = None;
                        v.retired.extend(v.surface.take());
                        v.error = Some(format!("Could not open this photo · {e}"))
                    }
                }
                cx.notify()
            })
            .ok();
        })
        .detach();
        cx.notify()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rapid_navigation_stale_decode() {
        let mut v = Viewer {
            active: true,
            files: vec!["a".into(), "b".into()],
            ..Default::default()
        };
        v.ring.init(2, 0);
        let a = v.current().unwrap().clone();
        for _ in 0..100 {
            v.ring.step(1);
            v.generation += 1
        }
        assert!(!v.accept(0, &a));
        assert!(v.accept(100, &a));
        v.invalidate();
        assert!(!v.accept(100, &a))
    }
    #[test]
    fn linear_steps_fit_and_dimension_limit() {
        let mut v = Viewer {
            viewport: point(804., 604.),
            surface: Some(Surface::make(&image::RgbaImage::new(1600, 1200))),
            ..Default::default()
        };
        v.set_fit(true, false, false);
        assert_eq!(v.zoom, 0.5);
        v.zoom_step(0.1, false, point(402., 302.));
        assert_eq!(v.target, 0.55);
        v.zoom_step(-0.1, false, point(402., 302.));
        assert_eq!(v.target, 0.5);
        v.zoom_around(100., point(0., 0.));
        assert_eq!(v.target, 0.5);
        v.zoom_around(0.00001, point(0., 0.));
        assert_eq!(v.target, 0.01);
    }
    #[test]
    fn anchored_zoom_and_pinch() {
        let mut v = Viewer {
            viewport: point(1000., 600.),
            zoom: 1.,
            target: 1.,
            ..Default::default()
        };
        v.zoom_around(1.12, point(600., 400.));
        assert!((v.goal.x + 12.).abs() < 0.001);
        for _ in 0..120 {
            v.advance_zoom(1. / 60., true);
        }
        assert_eq!(v.zoom, 1.12);
        assert_eq!(v.pan, v.goal)
    }
    #[test]
    fn direct_open_finds_siblings_without_duplicating() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("1.jpg");
        let b = dir.path().join("2.png");
        let c = dir.path().join("10.webp");
        std::fs::write(&a, []).unwrap();
        std::fs::write(&b, []).unwrap();
        std::fs::write(&c, []).unwrap();
        std::fs::write(dir.path().join("notes.txt"), []).unwrap();

        let (files, idx) = sibling_files(vec![b.clone()], false, true);
        assert_eq!(files.len(), 3);
        assert_eq!(files[idx], b);
        assert_eq!(files[0], a);
        assert_eq!(files[2], c);

        #[cfg(windows)]
        {
            let upper = PathBuf::from(b.to_string_lossy().to_ascii_uppercase());
            let (files_case, idx_case) = sibling_files(vec![upper], false, true);
            assert_eq!(files_case.len(), 3);
            assert_eq!(idx_case, 1);
        }
    }

    #[test]
    fn slideshow_space_toggle_state_machine() {
        let mut v = Viewer::default();
        let t0 = Instant::now();
        assert!(!v.slideshow);

        // Start in timer mode: sets slideshow, timer start, and HUD text.
        assert!(v.toggle_slideshow(None, SlideshowMode::Timer, 5.0, t0));
        assert!(v.slideshow);
        assert!(v.since.is_some());
        assert_eq!(v.slideshow_hud.as_ref().unwrap().0, "Slideshow · 5 s");

        // Space again pauses and stays on current state with "Paused" HUD.
        let t1 = t0 + std::time::Duration::from_secs(2);
        assert!(!v.toggle_slideshow(None, SlideshowMode::Timer, 5.0, t1));
        assert!(!v.slideshow);
        assert!(v.since.is_none());
        assert_eq!(v.slideshow_hud.as_ref().unwrap().0, "Paused");

        // Start in manual advance mode: HUD reflects manual advance.
        assert!(v.toggle_slideshow(Some(true), SlideshowMode::ManualAdvance, 5.0, t1));
        assert!(v.slideshow);
        assert_eq!(
            v.slideshow_hud.as_ref().unwrap().0,
            "Slideshow · Manual advance"
        );

        // Explicit stop pauses.
        assert!(!v.toggle_slideshow(Some(false), SlideshowMode::ManualAdvance, 5.0, t1));
        assert!(!v.slideshow);
        assert_eq!(v.slideshow_hud.as_ref().unwrap().0, "Paused");
    }
}
