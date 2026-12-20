pub const CROP_PRESETS: &[(&str, Option<f64>)] = &[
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

use crate::{
    app::Photos,
    commands::Command,
    config::{BackgroundMode, ColorAdjustments},
    effects,
    image_ops::{self as ops, PixelRect},
    keymap::KeyCombo,
    viewer::{Pos, Surface, Viewer},
};
use gpui::{point, Context, KeyDownEvent, Modifiers, MouseMoveEvent};
use image::{imageops, RgbaImage};
use std::time::Instant;

pub const TOOLS: [(&str, &str); 12] = [
    ("Auto enhance", "magic-wand"),
    ("Crop", "crop"),
    ("Straighten", "ruler"),
    ("Red-eye", "eye"),
    ("Retouch", "bandaids"),
    ("Fill light", "sun-dim"),
    ("Text", "text-aa"),
    ("Resize", "corners-out"),
    ("Remove background", "selection-background"),
    ("Flip", "flip-horizontal"),
    ("Rotate", "arrow-clockwise"),
    ("Colour picker", "palette"),
];
pub const FX: [&str; 8] = [
    "None",
    "Monochrome",
    "Sepia",
    "Warm",
    "Cool",
    "Negative",
    "Soft focus",
    "Vivid",
];
pub const TONE: [&str; 15] = [
    "Fill light",
    "Highlights",
    "Shadows",
    "Exposure",
    "Contrast",
    "Temperature",
    "Saturation",
    "Sharpen",
    "Hue",
    "Gamma",
    "Tint",
    "Red",
    "Green",
    "Blue",
    "Opacity",
];
#[derive(Default)]
pub struct Editor {
    pub open: bool,
    pub tab: usize,
    pub tool: &'static str,
    pub selection: Option<PixelRect>,
    pub right: Option<Pos>,
    pub aspect: Option<f64>,
    pub start: Option<Pos>,
    pub brush: Option<&'static str>,
    pub cursor: Option<Pos>,
    pub slider: Option<usize>,
    pub tone: [f32; 15],
    pub negative: bool,
    pub amount: f32,
    pub effect: usize,
    pub previews: Vec<Surface>,
    pub width: u32,
    pub height: u32,
    pub locked: bool,
    pub input: Option<usize>,
    pub buffer: String,
    pub caption: String,
    pub location: Option<Pos>,
    pub angle: f32,
    pub tolerance: u8,
    pub undo: Vec<RgbaImage>,
    pub redo: Vec<RgbaImage>,
    pub notice: String,
    pub more: bool,
    pub last_preview: Option<Instant>,
    pub preview: bool,
    pub opened: Option<Instant>,
    pub free_base: Option<RgbaImage>,
    pub base_thumb: Option<RgbaImage>,
    pub colour_step: bool,
    pub colour_redo: bool,
}
impl Editor {
    pub fn new() -> Self {
        Editor {
            tolerance: 18,
            locked: true,
            amount: 1.,
            ..Default::default()
        }
    }

    pub fn panel_width(&self, w: f32) -> f32 {
        if !self.open {
            return 0.;
        }
        let t = self
            .opened
            .map_or(1., |i| (i.elapsed().as_secs_f32() / 0.28).min(1.));
        let full = if w >= 640. { 320. } else { 0. };
        full * (1. - (1. - t).powi(3))
    }
    pub fn render(&self, src: &RgbaImage, viewer: &ColorAdjustments) -> RgbaImage {
        if self.tab == 2 {
            return effects::apply_color_shader1(&effect(src, self.effect, self.amount), viewer);
        }
        let t = self.tone;
        let adj = ColorAdjustments {
            brightness: t[3] * 0.5,
            contrast: t[4],
            saturation: 1. + t[6],
            hue: 180. * t[8],
            gamma: 1. + t[9],
            temperature: t[5] * 0.6,
            tint: t[10] * 0.4,
            red: t[11],
            green: t[12],
            blue: t[13],
            opacity: t[14],
            negative: self.negative,
        };
        let mut img = effects::apply_color_shader1(src, &effects::combine_adjustments(&adj, viewer));
        if t[..3].iter().any(|&v| v != 0.) {
            for p in img.pixels_mut() {
                let l = (p[0] as f32 * 0.299 + p[1] as f32 * 0.587 + p[2] as f32 * 0.114) / 255.;
                let shift =
                    t[0] * (1. - l) * 88. + t[1] * l * l * 96. + t[2] * (1. - l).powi(2) * 96.;
                for c in &mut p.0[..3] {
                    *c = (*c as f32 + shift).clamp(0., 255.) as u8
                }
            }
        }
        if t[7] > 0. {
            imageops::unsharpen(&img, 1. + t[7] * 2., 2)
        } else if t[7] < 0. {
            imageops::blur(&img, -t[7] * 3.)
        } else {
            img
        }
    }
}
fn effect(src: &RgbaImage, n: usize, amount: f32) -> RgbaImage {
    if n == 0 {
        return src.clone();
    }
    let mut c = ColorAdjustments::default();
    match n {
        1 | 2 => c.saturation = 0.,
        3 => c.temperature = 0.4,
        4 => c.temperature = -0.4,
        5 => c.negative = true,
        7 => {
            c.contrast = 0.3;
            c.saturation = 1.6
        }
        _ => {}
    }
    let mut img = if n == 6 {
        imageops::blur(src, 3.)
    } else {
        effects::apply_color_shader1(src, &c)
    };
    for (p, q) in img.pixels_mut().zip(src.pixels()) {
        if n == 2 {
            p[0] = p[0].saturating_add(35);
            p[2] = p[2].saturating_sub(38)
        }
        for i in 0..3 {
            p[i] = (p[i] as f32 * amount + q[i] as f32 * (1. - amount)).round() as u8
        }
    }
    img
}
fn map(v: &Viewer, p: Pos) -> Pos {
    let origin = v.viewport * 0.5 + v.pan;
    (p - origin) * (1. / v.zoom.max(0.00001))
        + v.surface.as_ref().map_or(point(0., 0.), |s| s.size * 0.5)
}
fn selection(a: Pos, b: Pos, size: Pos, aspect: Option<f64>) -> Option<PixelRect> {
    let mut x = a.x.min(b.x).clamp(0., size.x);
    let mut y = a.y.min(b.y).clamp(0., size.y);
    let mut w = a.x.max(b.x).clamp(0., size.x) - x;
    let mut h = a.y.max(b.y).clamp(0., size.y) - y;
    if w <= 0. || h <= 0. {
        return None;
    }
    if let Some(r) = aspect {
        let r = r as f32;
        let nw = w.min(h * r);
        let nh = h.min(w / r);
        x += (w - nw) * 0.5;
        y += (h - nh) * 0.5;
        w = nw;
        h = nh;
    }
    Some(PixelRect {
        x: x as u32,
        y: y as u32,
        w: ((x + w).ceil().min(size.x) as u32).saturating_sub(x as u32),
        h: ((y + h).ceil().min(size.y) as u32).saturating_sub(y as u32),
    })
}
fn stamp(src: &mut RgbaImage, text: &str, p: Pos) -> bool {
    use std::sync::OnceLock;
    static FONT: OnceLock<Option<fontdue::Font>> = OnceLock::new();
    let Some(font) = FONT.get_or_init(|| {
        [
            "C:/Windows/Fonts/segoeui.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
        .iter()
        .find_map(|p| fontdue::Font::from_bytes(std::fs::read(p).ok()?, Default::default()).ok())
    }) else {
        return false;
    };
    let mut x = p.x as i32;
    let size = (src.width() as f32 / 22.).clamp(12., 180.);
    for ch in text.chars() {
        let (m, mask) = font.rasterize(ch, size);
        for (i, a) in mask.into_iter().enumerate() {
            if a == 0 {
                continue;
            }
            let dx = x + m.xmin + (i % m.width) as i32;
            let dy = p.y as i32 - m.ymin - m.height as i32 + (i / m.width) as i32;
            if let Some(px) = src.get_pixel_mut_checked(dx as u32, dy as u32) {
                use image::Pixel;
                px.blend(&image::Rgba([255, 255, 255, a]))
            }
        }
        x += m.advance_width.round() as i32;
    }
    true
}
impl Photos {
    pub fn clear_edit(&mut self) {
        self.viewer.retired.append(&mut self.edit.previews);
        self.edit = Editor::new();
    }
    pub fn pixels(&self) -> Option<&RgbaImage> {
        self.viewer.image.as_ref().map(|d| d.active_image())
    }
    fn sync_edit(&mut self) {
        if let Some(img) = self.pixels() {
            let s = Surface::graded(img, &self.config.viewer_color);
            self.viewer.replace(s);
            if self.viewer.fit {
                self.viewer.set_fit(true, self.config.stretch, false)
            }
        }
        self.edit.preview = false;
    }
    pub fn edit_open(&mut self, tab: usize) {
        if self.viewer.loading || self.viewer.image.is_none() {
            return;
        }
        self.edit_cancel();
        self.viewer.menu = false;
        self.viewer.slideshow = false;
        self.viewer.playing = false;
        if !self.edit.open {
            self.edit.opened =
                (!self.screenshot && self.config.smooth_animations).then(Instant::now);
            self.viewer.fit = true;
        }
        self.edit.open = true;
        self.edit.tab = tab;
        if tab != 0 {
            self.edit.selection = None;
        }
        if tab == 2 {
            self.refresh_fx()
        }
    }
    fn refresh_fx(&mut self) {
        self.viewer.retired.append(&mut self.edit.previews);
        if let Some(img) = self.pixels() {
            let (w, h) = img.dimensions();
            let ratio = (140. / w as f32).max(104. / h as f32);
            let small = imageops::thumbnail(
                img,
                (ratio * w as f32).round().clamp(1., 2048.) as u32,
                (ratio * h as f32).round().clamp(1., 2048.) as u32,
            );
            self.edit.previews = (0..FX.len())
                .map(|i| Surface::make(&effect(&small, i, 1.)))
                .collect()
        }
    }
    pub fn edit_done(&mut self) {
        self.edit_cancel();
        self.edit.open = false;
        self.edit.selection = None;
        self.viewer.fit = true;
        self.viewer.last_action = Some(Instant::now())
    }
    pub fn edit_cancel(&mut self) {
        if self.edit.preview {
            self.sync_edit()
        }
        let e = &mut self.edit;
        e.notice.clear();
        e.tool = "";
        e.negative = false;
        e.tone = [0.; 15];
        e.effect = 0;
        e.amount = 1.;
        e.slider = None;
        e.brush = None;
        e.input = None;
        e.angle = 0.;
        e.location = None;
        e.caption.clear();
        e.more = false;
        e.base_thumb = None;
        e.last_preview = None;
    }
    pub fn edit_escape(&mut self) -> bool {
        if self.edit.input.take().is_some() || self.edit.selection.take().is_some() {
            return true;
        }
        if self.edit.open {
            if !self.edit.tool.is_empty() || self.edit.preview {
                self.edit_cancel()
            } else {
                self.edit_done()
            }
            return true;
        }
        false
    }
    fn remember(&mut self, im: RgbaImage) {
        let e = &mut self.edit;
        e.redo.clear();
        e.undo.push(im);
        while e.undo.len() > 1
            && (e.undo.len() > 20
                || e.undo.iter().map(|i| i.len()).sum::<usize>() > 256 * 1024 * 1024)
        {
            e.undo.remove(0);
        }
    }
    pub fn commit_pixels(&mut self, img: RgbaImage) {
        let Some(d) = self.viewer.image.as_mut() else {
            return;
        };
        let old = std::mem::replace(d.active_image_mut(), img);
        self.edit.colour_step = false;
        self.edit.colour_redo = false;
        self.viewer.playing = false;
        self.viewer.slideshow = false;
        self.remember(old);
        self.viewer.dirty = true;
        self.edit.selection = None;
        self.edit.free_base = None;
        self.edit.preview = false;
        self.edit_cancel();
        self.sync_edit();
        if self.edit.tab == 2 {
            self.refresh_fx()
        }
    }
    pub fn edit_history(&mut self, redo: bool) {
        self.edit_cancel();
        let e = &mut self.edit;
        e.free_base = None;
        e.colour_step = false;
        e.colour_redo = false;
        if let Some(img) = if redo { e.redo.pop() } else { e.undo.pop() } {
            if let Some(d) = self.viewer.image.as_mut() {
                let old = std::mem::replace(d.active_image_mut(), img);
                if redo {
                    e.undo.push(old)
                } else {
                    e.redo.push(old)
                }
                self.viewer.dirty = true;
                self.viewer.playing = false;
                self.viewer.slideshow = false;
                e.selection = None;
                self.sync_edit();
                if self.edit.tab == 2 {
                    self.refresh_fx()
                }
            }
        }
    }
    pub fn edit_transform(&mut self, cmd: Command) {
        if self.viewer.loading {
            return;
        }
        if let Some(i) = self.pixels() {
            let r = match cmd {
                Command::Rotate(true) => ops::rotate_90_cw(i),
                Command::Rotate(false) => ops::rotate_90_ccw(i),
                Command::Mirror(true) => ops::mirror_horizontal(i),
                _ => ops::mirror_vertical(i),
            };
            self.viewer.fit = true;
            self.commit_pixels(r)
        }
    }
    pub fn select_visible(&mut self) {
        self.viewer.playing = false;
        self.viewer.slideshow = false;
        let v = &self.viewer;
        if let Some(s) = &v.surface {
            self.edit.selection = selection(
                map(v, point(0., 0.)),
                map(v, v.viewport),
                s.size,
                self.edit.aspect,
            )
            .or_else(|| selection(point(0., 0.), s.size, s.size, self.edit.aspect))
        }
    }
    pub fn set_selection(&mut self, a: Pos, b: Pos) {
        self.viewer.playing = false;
        self.viewer.slideshow = false;
        let v = &self.viewer;
        if let Some(s) = &v.surface {
            self.edit.selection = selection(map(v, a), map(v, b), s.size, self.edit.aspect);
            self.viewer.menu = false;
        }
    }
    pub fn crop_action(&mut self, op: &str) {
        let Some(rect) = self.edit.selection else {
            return;
        };
        let Some(src) = self.pixels() else { return };
        if op == "Clear" {
            self.edit.selection = None;
            return;
        }
        let mut img = if op == "Crop" || op == "Copy" {
            ops::crop_image(src, rect)
        } else {
            src.clone()
        };
        match op {
            "Copy" => {
                let (w, h) = img.dimensions();
                let result = arboard::Clipboard::new().and_then(|mut c| {
                    c.set_image(arboard::ImageData {
                        width: w as usize,
                        height: h as usize,
                        bytes: img.into_raw().into(),
                    })
                });
                self.edit.notice = if result.is_ok() {
                    "Copied"
                } else {
                    "Clipboard unavailable"
                }
                .into();
                return;
            }
            "Delete" => ops::delete_selection(&mut img, rect, self.config.background.to_rgba()),
            "Inpaint" => ops::insert_selection_inpaint(&mut img, rect),
            _ => self.viewer.fit = true,
        }
        if ops::image_has_transparency(&img) {
            self.config.default_save_format = ".png".into();
        }
        self.commit_pixels(img)
    }
    pub fn choose_tool(&mut self, tool: &'static str) {
        self.edit_cancel();
        let Some((w, h)) = self.pixels().map(|i| i.dimensions()) else {
            return;
        };
        self.edit.tool = tool;
        if tool != "Crop" {
            self.edit.selection = None;
        }
        self.edit.width = w;
        self.edit.height = h;
        match tool {
            "Crop" => self.select_visible(),
            "Fill light" => self.edit_open(1),
            "Auto enhance" => {
                self.edit.tone[4] = 0.20;
                self.edit.tone[6] = 0.13;
                self.edit.tone[0] = 0.17;
                self.preview_edit(true)
            }
            "Text" => self.edit.input = Some(2),
            _ => {}
        }
    }
    pub fn regrade(&mut self) {
        if self.edit.preview {
            self.preview_edit(true)
        } else {
            self.sync_edit()
        }
    }
    pub fn preview_edit(&mut self, force: bool) {
        if !force
            && self
                .edit
                .last_preview
                .is_some_and(|i| i.elapsed().as_millis() < 16)
        {
            return;
        }
        if self.edit.base_thumb.is_none() {
            let Some(i) = self.pixels() else { return };
            let scale = (1280. / i.width().max(i.height()) as f32).min(1.);
            self.edit.base_thumb = Some(imageops::thumbnail(
                i,
                (i.width() as f32 * scale).max(1.) as u32,
                (i.height() as f32 * scale).max(1.) as u32,
            ))
        }
        let src = self.edit.base_thumb.as_ref().unwrap();
        let grade = &self.config.viewer_color;
        let mut s = if self.edit.tool == "Straighten" {
            Surface::graded(&ops::rotate_and_crop_same_size(src, self.edit.angle as f64), grade)
        } else {
            Surface::make(&self.edit.render(src, grade))
        };
        if let Some(prev) = &self.viewer.surface {
            s.size = prev.size
        }
        self.viewer.replace(s);
        self.edit.preview = true;
        self.edit.last_preview = Some(Instant::now());
    }
    pub fn edit_apply(&mut self) {
        let e = &self.edit;
        let Some(i) = self.pixels() else { return };
        let out = match e.tool {
            "Crop" => return self.crop_action("Crop"),
            "Resize" => {
                if e.width == 0
                    || e.height == 0
                    || e.width.max(e.height) > 32768
                    || u64::from(e.width) * u64::from(e.height) > 100_000_000
                {
                    self.edit.notice = "Enter dimensions up to 100 MP and 32768 px.".into();
                    return;
                }
                ops::resize_image(i, e.width, e.height)
            }
            "Straighten" => ops::rotate_and_crop_same_size(i, e.angle as f64),
            "Remove background" => {
                let mut out = i.clone();
                if !ops::remove_background_from_edges(&mut out, e.tolerance) {
                    self.edit.notice = "No background matched the corners.".into();
                    return;
                }
                self.config.background = BackgroundMode::Transparent;
                self.config.default_save_format = ".png".into();
                out
            }
            "Text" => {
                let mut out = i.clone();
                if e.caption.is_empty()
                    || !stamp(
                        &mut out,
                        &e.caption,
                        e.location
                            .unwrap_or(point(i.width() as f32 * 0.1, i.height() as f32 * 0.5)),
                    )
                {
                    self.edit.notice = "Enter text and check system fonts.".into();
                    return;
                }
                out
            }
            "Auto enhance" | "" => self.edit.render(i, &ColorAdjustments::default()),
            _ => return,
        };
        let colour = e.tab == 1 || e.tool == "Auto enhance";
        self.commit_pixels(out);
        self.edit.colour_step = colour
    }
    pub fn resize_edit(&mut self, idx: usize, value: u32) {
        let Some((w, h)) = self.pixels().map(|i| i.dimensions()) else {
            return;
        };
        let e = &mut self.edit;
        if idx == 0 {
            e.width = value;
            if e.locked {
                e.height = (h as f64 * value as f64 / w as f64).round().max(1.) as u32
            }
        } else {
            e.height = value;
            if e.locked {
                e.width = (w as f64 * value as f64 / h as f64).round().max(1.) as u32
            }
        }
    }

    pub fn edit_key(&mut self, k: &KeyCombo, e: &KeyDownEvent) -> bool {
        if self.viewer.loading || self.viewer.image.is_none() {
            return false;
        }
        let key = k.key.as_str();
        if let Some(field) = self.edit.input {
            if key == "Enter" || key == "Escape" {
                self.edit.input = None;
                return true;
            }
            let buf = if field == 2 {
                &mut self.edit.caption
            } else {
                &mut self.edit.buffer
            };
            if key == "Backspace" {
                buf.pop();
            } else if let Some(c) = &e.keystroke.key_char {
                if field == 2 && buf.len() < 256
                    || field != 2 && buf.len() < 5 && c.chars().all(|c| c.is_ascii_digit())
                {
                    buf.push_str(c)
                }
            }
            if field != 2 {
                let n = buf.parse().unwrap_or(0);
                self.resize_edit(field, n)
            }
            return true;
        }
        match (key, k.ctrl, k.alt) {
            ("A", true, _) => self.select_visible(),
            ("Enter", _, _) if self.edit.selection.is_some() => self.crop_action("Crop"),
            ("Enter", _, _) if self.edit.open => self.edit_apply(),
            ("Insert", _, _) if self.edit.selection.is_some() => self.crop_action("Inpaint"),
            ("Delete", _, _) if self.edit.selection.is_some() => self.crop_action("Delete"),
            ("R", true, _) => {
                if self.edit.tool == "Resize" {
                    self.edit_cancel()
                } else {
                    self.edit_open(0);
                    self.choose_tool("Resize")
                }
            }
            ("N", true, _) => {
                let out = effects::apply_noise_removal_shader2(self.pixels().unwrap(), 1.2);
                self.commit_pixels(out)
            }
            ("Q", true, _) => {
                if self.edit.preview {
                    self.edit_cancel()
                } else if self.edit.colour_step {
                    self.edit_history(false);
                    self.edit.colour_redo = true
                }
            }
            ("W", true, _) => {
                if self.edit.colour_redo {
                    self.edit_history(true);
                    self.edit.colour_step = true
                }
            }
            ("Z", true, _) => return false,
            ("Left" | "Right", false, true) => {
                let src = self
                    .edit
                    .free_base
                    .take()
                    .unwrap_or_else(|| self.pixels().unwrap().clone());
                let a = self.edit.angle + if key == "Left" { -0.5 } else { 0.5 };
                let out = ops::rotate_and_crop_same_size(&src, a as f64);
                self.commit_pixels(out);
                self.edit.free_base = Some(src);
                self.edit.angle = a
            }
            _ => return false,
        }
        true
    }
    pub fn brush_scroll(&mut self, d: f32, m: Modifiers) -> bool {
        if !(m.control || m.platform) || !(m.shift || m.alt) {
            return false;
        }
        let (v, delta, max) = if m.alt {
            (&mut self.config.remover_size, 1, 32)
        } else {
            (&mut self.config.eraser_size, 4, 256)
        };
        *v = [(v[0] as i32 + delta * d.signum() as i32).clamp(1, max) as u32; 2];
        self.config.save();
        true
    }
    pub fn edit_press(&mut self, p: Pos, m: Modifiers) -> bool {
        if self.viewer.loading {
            return false;
        }
        let tool = if m.control || m.platform {
            match (m.shift, m.alt) {
                (true, true) => "Colour picker",
                (true, false) => "Erase",
                (false, true) => "Key",
                _ => "",
            }
        } else {
            self.edit.tool
        };
        let pos = map(&self.viewer, p);
        let Some(i) = self.pixels() else { return false };
        match tool {
            "Crop" => {
                self.edit.start = Some(p);
                self.edit.selection = None;
            }
            "Text" => {
                self.edit.location = Some(pos);
                self.edit.input = Some(2)
            }
            "Colour picker" => {
                if pos.x >= 0. && pos.y >= 0. {
                    if let Some(px) = i.get_pixel_checked(pos.x as u32, pos.y as u32) {
                        let c = px.0;
                        self.config.background = BackgroundMode::Custom(c);
                        self.edit.notice = format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
                    }
                }
            }
            "Erase" | "Key" | "Retouch" | "Red-eye" => {
                if pos.x < 0.
                    || pos.y < 0.
                    || pos.x >= i.width() as f32
                    || pos.y >= i.height() as f32
                {
                    return true;
                }
                let old = i.clone();
                self.remember(old);
                self.edit.free_base = None;
                self.edit.colour_step = false;
                self.edit.colour_redo = false;
                self.viewer.slideshow = false;
                self.edit.brush = Some(tool);
                self.viewer.playing = false;
                self.brush_at(pos)
            }
            _ => return false,
        }
        true
    }
    fn brush_at(&mut self, p: Pos) {
        let Some(data) = self.viewer.image.as_mut() else {
            return;
        };
        let img = data.active_image_mut();
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
            return;
        }
        let fill = self.config.background.to_rgba();
        if fill[3] != 255 {
            self.config.default_save_format = ".png".into();
        }
        let [w, h] = self.config.eraser_size.map(|i| i.clamp(1, 256));
        match self.edit.brush {
            Some("Key") => {
                let [a, b] = self.config.remover_size.map(|i| i.clamp(1, 32));
                ops::make_transparent_key(img, x, y, a, b, fill);
            }
            Some("Retouch") | Some("Red-eye") => {
                let x = (x as u32).saturating_sub(w / 2);
                let y = (y as u32).saturating_sub(h / 2);
                let r = PixelRect {
                    x,
                    y,
                    w: w.min(img.width() - x),
                    h: h.min(img.height() - y),
                };
                if self.edit.brush == Some("Retouch") {
                    ops::insert_selection_inpaint(img, r)
                } else {
                    for y in r.y..r.y + r.h {
                        for x in r.x..r.x + r.w {
                            let px = img.get_pixel_mut(x, y);
                            if px[0] as f32 > 1.4 * px[1].max(px[2]) as f32 {
                                px[0] = px[1].midpoint(px[2])
                            }
                        }
                    }
                }
            }
            _ => ops::paint_transparent(img, x, y, w, h, fill),
        }
        self.viewer.dirty = true;
        self.sync_edit()
    }
    pub fn edit_move(&mut self, p: Pos, e: &MouseMoveEvent, cx: &mut Context<Self>) -> bool {
        self.edit.cursor = Some(p);
        if !e.dragging() {
            self.edit_end();
            return false;
        }
        if let Some(a) = self.edit.start {
            self.set_selection(a, p)
        } else if self.edit.brush.is_some() {
            self.brush_at(map(&self.viewer, p))
        } else if let Some(a) = self.edit.right {
            if (a.x - p.x).hypot(a.y - p.y) > 6. {
                self.set_selection(a, p)
            }
        } else {
            return false;
        }
        cx.notify();
        true
    }
    pub fn edit_end(&mut self) {
        self.edit.start = None;
        self.edit.brush = None;
        if self.edit.slider.take().is_some() && self.edit.preview {
            self.preview_edit(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    #[test]
    fn inverted_viewport_and_all_ratios() {
        let v = Viewer {
            zoom: 2.,
            viewport: point(800., 600.),
            pan: point(-20., 50.),
            surface: Some(Surface::make(&RgbaImage::new(640, 480))),
            ..Default::default()
        };
        assert_eq!(map(&v, point(380., 350.)), point(320., 240.));
        let r = selection(
            map(&v, point(800., 600.)),
            map(&v, point(0., 0.)),
            point(640., 480.),
            None,
        )
        .unwrap();
        assert_eq!((r.x, r.y, r.w, r.h), (130, 65, 400, 300));
        assert_eq!(CROP_PRESETS.len(), 18);
        for (_, ratio) in CROP_PRESETS {
            let r = selection(
                point(-60., -10.),
                point(700., 600.),
                point(640., 480.),
                *ratio,
            )
            .unwrap();
            assert!(r.x + r.w <= 640 && r.y + r.h <= 480);
            if let Some(ratio) = ratio {
                assert!((r.w as f64 / r.h as f64 - ratio).abs() < 0.02)
            }
        }
    }
    #[test]
    fn viewer_colour_grades_preview_not_export() {
        let src = RgbaImage::from_pixel(2, 2, Rgba([100, 100, 100, 255]));
        let viewer = ColorAdjustments {
            brightness: 0.2,
            ..Default::default()
        };
        let mut e = Editor::new();
        e.tone[3] = 0.2;
        let plain = e.render(&src, &ColorAdjustments::default());
        let graded = e.render(&src, &viewer);
        assert!(graded.get_pixel(0, 0)[0] > plain.get_pixel(0, 0)[0]);
        assert_eq!(Editor::new().render(&src, &ColorAdjustments::default()), src);
    }
    #[gpui::test]
    fn edits_history_and_export(cx: &mut gpui::TestAppContext) {
        use crate::{
            config::AppConfig,
            image_ops::{FrameData, LoadedImageData},
        };
        let app = cx.add_window(|w, cx| Photos::new(AppConfig::default(), None, true, w, cx));
        app.update(cx, |s, _, _| {
            assert_eq!(s.edit.tolerance, 18);
            assert!(s.edit.locked);
            let original = RgbaImage::from_pixel(60, 40, Rgba([150, 70, 35, 255]));
            s.viewer.image = Some(LoadedImageData {
                frames: vec![FrameData {
                    image: original.clone(),
                    delay_ms: 100,
                }],
                current_frame: 0,
                is_animated: false,
            });
            s.viewer.viewport = point(300., 200.);
            s.viewer.fit = true;
            s.sync_edit();
            s.edit_open(1);
            s.edit.negative = true;
            s.preview_edit(true);
            assert!(s.edit.preview);
            s.edit_cancel();
            assert!(!s.edit.preview);
            assert_eq!(s.pixels(), Some(&original));
            s.edit.negative = true;
            s.edit_apply();
            let negative = s.pixels().unwrap().clone();
            assert_ne!(original, negative);
            s.edit_history(false);
            assert_eq!(s.pixels(), Some(&original));
            s.edit_history(true);
            assert_eq!(s.pixels(), Some(&negative));
            s.edit_open(2);
            assert_eq!(s.edit.previews.len(), 8);
            s.edit.effect = 1;
            s.edit_apply();
            let p = s.pixels().unwrap().get_pixel(1, 1);
            assert_eq!(p[0], p[1]);
            s.edit_open(0);
            s.choose_tool("Crop");
            s.edit.selection = Some(PixelRect {
                x: 5,
                y: 0,
                w: 30,
                h: 15,
            });
            s.edit_apply();
            assert_eq!(s.pixels().unwrap().dimensions(), (30, 15));
            s.choose_tool("Resize");
            s.resize_edit(0, 16);
            s.edit_apply();
            assert_eq!(s.pixels().unwrap().dimensions(), (16, 8));
            s.config.background = BackgroundMode::Transparent;
            s.edit.selection = Some(PixelRect {
                x: 0,
                y: 0,
                w: 5,
                h: 5,
            });
            s.crop_action("Delete");
            let path = std::env::temp_dir().join(format!("picasa-edit-{}.png", std::process::id()));
            ops::save_image_to_path(s.pixels().unwrap(), &path, 90).unwrap();
            let out = image::open(&path).unwrap().to_rgba8();
            std::fs::remove_file(path).unwrap();
            assert_eq!(out.dimensions(), (16, 8));
            assert_eq!(out.get_pixel(0, 0)[3], 0);
            assert_eq!(out.get_pixel(15, 7)[3], 255);
            assert_eq!(Some(&out), s.pixels());
            s.edit_history(false);
            s.config.eraser_size = [1, 1];
            s.edit.brush = Some("Erase");
            s.brush_at(point(1., 2.));
            assert_eq!(s.pixels().unwrap().get_pixel(1, 2)[3], 0);
            assert_eq!(s.pixels().unwrap().get_pixel(0, 2)[3], 255);
            s.edit.brush = Some("Key");
            s.brush_at(point(0., 2.));
            assert!(s.pixels().unwrap().pixels().all(|p| p[3] == 0));
            s.clear_edit();
            assert!(s.edit.undo.is_empty() && s.edit.redo.is_empty())
        })
        .unwrap();
    }
}
