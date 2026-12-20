use image::codecs::gif::GifDecoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPDecoder;
use image::imageops::{self, FilterType};
use image::{AnimationDecoder, DynamicImage, Rgba, RgbaImage};
use rand::seq::SliceRandom;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};

pub const STANDARD_EXTS: &[&str] = &[
    "jpg", "jpeg", "jpe", "jif", "jfif", "jfi", "png", "bmp", "gif", "tif", "tiff", "ico",
    "webp", "pnm", "tga", "dds", "hdr", "qoi",
];

#[allow(dead_code)]
pub const SAVE_EXTS: &[&str] = &["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff"];

pub fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| STANDARD_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Natural Explorer-style comparison (`StrCmpLogicalW` equivalent).
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();

    loop {
        match (ia.peek(), ib.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(&ca), Some(&cb)) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    let mut na = String::new();
                    while let Some(&c) = ia.peek() {
                        if c.is_ascii_digit() {
                            na.push(c);
                            ia.next();
                        } else {
                            break;
                        }
                    }
                    let mut nb = String::new();
                    while let Some(&c) = ib.peek() {
                        if c.is_ascii_digit() {
                            nb.push(c);
                            ib.next();
                        } else {
                            break;
                        }
                    }
                    let va = na.trim_start_matches('0');
                    let vb = nb.trim_start_matches('0');
                    let ord = va.len().cmp(&vb.len()).then_with(|| va.cmp(vb));
                    if ord != Ordering::Equal {
                        return ord;
                    }
                    let len_ord = na.len().cmp(&nb.len());
                    if len_ord != Ordering::Equal {
                        return len_ord;
                    }
                } else {
                    let la = ca.to_ascii_lowercase();
                    let lb = cb.to_ascii_lowercase();
                    let ord = la.cmp(&lb);
                    if ord != Ordering::Equal {
                        return ord;
                    }
                    ia.next();
                    ib.next();
                }
            }
        }
    }
}

pub fn collect_images_in_folder(dir: &Path, recursive: bool, natural: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_recursive(dir, recursive, &mut out);
    if natural {
        out.sort_by(|a, b| {
            let sa = a.file_name().and_then(|s| s.to_str()).unwrap_or("");
            let sb = b.file_name().and_then(|s| s.to_str()).unwrap_or("");
            natural_cmp(sa, sb).then_with(|| a.cmp(b))
        });
    } else {
        out.sort();
    }
    out
}

fn collect_recursive(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_symlink(){continue}
        if p.is_dir() {
            if recursive {
                collect_recursive(&p, true, out);
            }
        } else if is_supported_image(&p) {
            out.push(p);
        }
    }
}

/// Mirrors `OnePhotoViewer.RingIndex`.
#[derive(Debug, Clone)]
pub struct RingIndex {
    current: usize,
    count: usize,
    pub infinite_loop: bool,
    pub random: bool,
    order: Vec<usize>,
    random_pos: usize,
}

impl Default for RingIndex {
    fn default() -> Self {
        Self {
            current: 0,
            count: 0,
            infinite_loop: true,
            random: false,
            order: Vec::new(),
            random_pos: 0,
        }
    }
}

impl RingIndex {
    pub fn init(&mut self, count: usize, start: usize) {
        self.count = count;
        self.current = if count == 0 { 0 } else { start.min(count - 1) };
        self.rebuild_random();
    }

    pub fn set_random(&mut self, random: bool) {
        self.random = random;
        if random {
            self.rebuild_random();
        }
    }

    pub fn rebuild_random(&mut self) {
        self.order = (0..self.count).collect();
        if self.count > 1 {
            let mut rng = rand::rng();
            self.order.shuffle(&mut rng);
            if let Some(pos) = self.order.iter().position(|&x| x == self.current) {
                self.order.swap(0, pos);
            }
        }
        self.random_pos = 0;
    }

    #[allow(dead_code)]
    pub fn count(&self) -> usize {
        self.count
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn set_current(&mut self, idx: usize) {
        if self.count == 0 {
            self.current = 0;
            return;
        }
        self.current = idx.min(self.count - 1);
        if self.random {
            if let Some(pos) = self.order.iter().position(|&x| x == self.current) {
                self.random_pos = pos;
            }
        }
    }

    pub fn step(&mut self, delta: isize) -> Option<usize> {
        if self.count == 0 {
            return None;
        }
        if self.random && !self.order.is_empty() {
            let next_pos = if delta >= 0 {
                let p = self.random_pos as isize + delta;
                if p >= self.count as isize {
                    if !self.infinite_loop {
                        return None;
                    }
                    (p as usize) % self.count
                } else {
                    p as usize
                }
            } else {
                let p = self.random_pos as isize + delta;
                if p < 0 {
                    if !self.infinite_loop {
                        return None;
                    }
                    (p.rem_euclid(self.count as isize)) as usize
                } else {
                    p as usize
                }
            };
            self.random_pos = next_pos;
            self.current = self.order[next_pos];
            return Some(self.current);
        }

        let next = self.current as isize + delta;
        if next < 0 || next >= self.count as isize {
            if !self.infinite_loop {
                return None;
            }
            self.current = next.rem_euclid(self.count as isize) as usize;
        } else {
            self.current = next as usize;
        }
        Some(self.current)
    }

    #[allow(dead_code)]
    pub fn peek(&self, delta: isize) -> Option<usize> {
        if self.count == 0 {
            return None;
        }
        let next = self.current as isize + delta;
        if next < 0 || next >= self.count as isize {
            if !self.infinite_loop {
                return None;
            }
            Some(next.rem_euclid(self.count as isize) as usize)
        } else {
            Some(next as usize)
        }
    }
}

#[derive(Clone)]
pub struct FrameData {
    pub image: RgbaImage,
    pub delay_ms: u32,
}

#[derive(Clone)]
pub struct LoadedImageData {
    pub frames: Vec<FrameData>,
    pub current_frame: usize,
    pub is_animated: bool,
}

impl LoadedImageData {
    pub fn active_image(&self) -> &RgbaImage {
        &self.frames[self.current_frame.min(self.frames.len() - 1)].image
    }

    #[allow(dead_code)]
    pub fn active_image_mut(&mut self) -> &mut RgbaImage {
        let idx = self.current_frame.min(self.frames.len() - 1);
        &mut self.frames[idx].image
    }
}

pub fn load_image_from_path(path: &Path) -> Result<LoadedImageData, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    if ext == "gif" {
        if let Ok(file) = File::open(path) {
            if let Ok(dec) = GifDecoder::new(BufReader::new(file)) {
                if let Ok(frames) = dec.into_frames().collect_frames() {
                    if !frames.is_empty() {
                        let out: Vec<FrameData> = frames
                            .into_iter()
                            .map(|f| {
                                let (num, den) = f.delay().numer_denom_ms();
                                let delay = if den == 0 { 100 } else { (num / den).max(20) };
                                FrameData {
                                    image: f.into_buffer(),
                                    delay_ms: delay,
                                }
                            })
                            .collect();
                        let is_animated = out.len() > 1;
                        return Ok(LoadedImageData {
                            frames: out,
                            current_frame: 0,
                            is_animated,
                        });
                    }
                }
            }
        }
    }

    if ext == "webp" {
        if let Ok(file) = File::open(path) {
            if let Ok(dec) = WebPDecoder::new(BufReader::new(file)) {
                if dec.has_animation() {
                    if let Ok(frames) = dec.into_frames().collect_frames() {
                        if !frames.is_empty() {
                            let out: Vec<FrameData> = frames
                                .into_iter()
                                .map(|f| {
                                    let (num, den) = f.delay().numer_denom_ms();
                                    let delay = if den == 0 { 100 } else { (num / den).max(20) };
                                    FrameData {
                                        image: f.into_buffer(),
                                        delay_ms: delay,
                                    }
                                })
                                .collect();
                            let is_animated = out.len() > 1;
                            return Ok(LoadedImageData {
                                frames: out,
                                current_frame: 0,
                                is_animated,
                            });
                        }
                    }
                }
            }
        }
    }

    let img = image::open(path).map_err(|e| format!("Failed to open {}: {e}", path.display()))?;
    Ok(LoadedImageData {
        frames: vec![FrameData {
            image: img.to_rgba8(),
            delay_ms: 100,
        }],
        current_frame: 0,
        is_animated: false,
    })
}

pub fn save_image_to_path(img: &RgbaImage, path: &Path, jpeg_quality: u8) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "png".to_string());

    if ext == "jpg" || ext == "jpeg" {
        let rgb = DynamicImage::ImageRgba8(img.clone()).to_rgb8();
        let mut f = File::create(path).map_err(|e| e.to_string())?;
        let mut enc = JpegEncoder::new_with_quality(&mut f, jpeg_quality.clamp(1, 100));
        enc.encode_image(&rgb).map_err(|e| e.to_string())?;
        return Ok(());
    }

    DynamicImage::ImageRgba8(img.clone())
        .save(path)
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Copy)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Paint Eraser (`Ctrl+Shift + Click/Drag`, `MainWindow::paintTransparent`).
pub fn paint_transparent(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    brush_w: u32,
    brush_h: u32,
    fill: [u8; 4],
) {
    let (iw, ih) = img.dimensions();
    let x0 = (cx - (brush_w as i32 / 2)).max(0) as u32;
    let y0 = (cy - (brush_h as i32 / 2)).max(0) as u32;
    let x1 = ((cx - (brush_w as i32 / 2)) + brush_w as i32).min(iw as i32).max(0) as u32;
    let y1 = ((cy - (brush_h as i32 / 2)) + brush_h as i32).min(ih as i32).max(0) as u32;

    for y in y0..y1 {
        for x in x0..x1 {
            img.put_pixel(x, y, Rgba(fill));
        }
    }
}

/// Color-key Background Remover (`Ctrl+Alt + Click/Drag`, `MainWindow::makeTransparent`).
/// Collects all distinct colors inside `box_w x box_h` around `(cx, cy)` and replaces every
/// matching pixel across the entire image with `fill`.
pub fn make_transparent_key(
    img: &mut RgbaImage,
    cx: i32,
    cy: i32,
    box_w: u32,
    box_h: u32,
    fill: [u8; 4],
) -> bool {
    let (iw, ih) = img.dimensions();
    if iw == 0 || ih == 0 {
        return false;
    }
    let mut keys: HashSet<[u8; 4]> = HashSet::new();
    let sx0 = cx - (box_w as i32 / 2);
    let sy0 = cy - (box_h as i32 / 2);
    for dy in 0..box_h as i32 {
        for dx in 0..box_w as i32 {
            let px = sx0 + dx;
            let py = sy0 + dy;
            if px >= 0 && py >= 0 && (px as u32) < iw && (py as u32) < ih {
                keys.insert(img.get_pixel(px as u32, py as u32).0);
            }
        }
    }
    if keys.is_empty() {
        return false;
    }

    let mut changed = false;
    for p in img.pixels_mut() {
        if keys.contains(&p.0) && p.0 != fill {
            *p = Rgba(fill);
            changed = true;
        }
    }
    changed
}

/// Returns `true` if any pixel in `img` has alpha `< 255`.
pub fn image_has_transparency(img: &RgbaImage) -> bool {
    img.pixels().any(|p| p.0[3] < 255)
}

/// Flood-fills transparent (`[0, 0, 0, 0]`) from all image border pixels that match
/// any corner color within `tolerance` (max RGB channel delta).
pub fn remove_background_from_edges(img: &mut RgbaImage, tolerance: u8) -> bool {
    let (iw, ih) = img.dimensions();
    if iw == 0 || ih == 0 {
        return false;
    }
    let corners = [
        img.get_pixel(0, 0).0,
        img.get_pixel(iw - 1, 0).0,
        img.get_pixel(0, ih - 1).0,
        img.get_pixel(iw - 1, ih - 1).0,
    ];
    let tol = tolerance as i16;
    let matches_corner = |px: [u8; 4]| -> bool {
        if px[3] == 0 {
            return true;
        }
        corners.iter().any(|c| {
            c[3] > 0
                && (px[0] as i16 - c[0] as i16).abs() <= tol
                && (px[1] as i16 - c[1] as i16).abs() <= tol
                && (px[2] as i16 - c[2] as i16).abs() <= tol
        })
    };

    let total = (iw as usize) * (ih as usize);
    let mut visited = vec![false; total];
    let mut queue: Vec<(u32, u32)> = Vec::with_capacity((iw as usize + ih as usize) * 2);
    let mut to_clear: Vec<(u32, u32)> = Vec::new();

    let try_push = |x: u32,
                    y: u32,
                    visited: &mut [bool],
                    queue: &mut Vec<(u32, u32)>| {
        let idx = (y as usize) * (iw as usize) + (x as usize);
        if !visited[idx] && matches_corner(img.get_pixel(x, y).0) {
            visited[idx] = true;
            queue.push((x, y));
        }
    };

    for x in 0..iw {
        try_push(x, 0, &mut visited, &mut queue);
        if ih > 1 {
            try_push(x, ih - 1, &mut visited, &mut queue);
        }
    }
    for y in 1..ih.saturating_sub(1) {
        try_push(0, y, &mut visited, &mut queue);
        if iw > 1 {
            try_push(iw - 1, y, &mut visited, &mut queue);
        }
    }

    while let Some((x, y)) = queue.pop() {
        to_clear.push((x, y));
        if x > 0 {
            try_push(x - 1, y, &mut visited, &mut queue);
        }
        if x + 1 < iw {
            try_push(x + 1, y, &mut visited, &mut queue);
        }
        if y > 0 {
            try_push(x, y - 1, &mut visited, &mut queue);
        }
        if y + 1 < ih {
            try_push(x, y + 1, &mut visited, &mut queue);
        }
    }

    let mut changed = false;
    for (x, y) in to_clear {
        let p = img.get_pixel_mut(x, y);
        if p.0 != [0, 0, 0, 0] {
            *p = Rgba([0, 0, 0, 0]);
            changed = true;
        }
    }
    changed
}

/// Delete selection (`MainWindow::deleteSelection`): fills selection with `fill`.
pub fn delete_selection(img: &mut RgbaImage, rect: PixelRect, fill: [u8; 4]) {
    let (iw, ih) = img.dimensions();
    let x1 = (rect.x + rect.w).min(iw);
    let y1 = (rect.y + rect.h).min(ih);
    for y in rect.y.min(ih)..y1 {
        for x in rect.x.min(iw)..x1 {
            img.put_pixel(x, y, Rgba(fill));
        }
    }
}

/// Smart Selection Inpaint (`Insert` -> `MainWindow::insertSelection` -> `PixelImage::replace(21)`).
/// Samples the top, right, bottom, and left edges of `rect`, runs a circular 1D box filter of
/// width `21`, and fills interior pixels by inverse-distance weighted interpolation.
pub fn insert_selection_inpaint(img: &mut RgbaImage, rect: PixelRect) {
    let (iw, ih) = img.dimensions();
    let x0 = rect.x.min(iw);
    let y0 = rect.y.min(ih);
    let rw = rect.w.min(iw.saturating_sub(x0));
    let rh = rect.h.min(ih.saturating_sub(y0));
    if rw < 3 || rh < 3 {
        return;
    }

    let w = rw as usize;
    let h = rh as usize;
    let get = |rx: usize, ry: usize| -> [u8; 4] {
        img.get_pixel(x0 + rx as u32, y0 + ry as u32).0
    };

    let mut ring: Vec<[u8; 4]> = Vec::with_capacity(2 * w + 2 * h);
    for x in 0..w {
        ring.push(get(x, 0));
    }
    for y in 0..h {
        ring.push(get(w - 1, y));
    }
    for x in (0..w).rev() {
        ring.push(get(x, h - 1));
    }
    for y in (0..h).rev() {
        ring.push(get(0, y));
    }

    // Circular 1D box filter of width 21 (half = 10)
    let half: isize = 10;
    let denom = (2 * half + 1) as f64;
    let n = ring.len() as isize;
    let mut filtered = vec![[0u8; 4]; ring.len()];
    for i in 0..ring.len() {
        let mut acc = [0.0f64; 4];
        for d in -half..=half {
            let idx = (i as isize + d).rem_euclid(n) as usize;
            for c in 0..4 {
                acc[c] += ring[idx][c] as f64;
            }
        }
        filtered[i] = [
            (acc[0] / denom) as u8,
            (acc[1] / denom) as u8,
            (acc[2] / denom) as u8,
            (acc[3] / denom) as u8,
        ];
    }

    let top = &filtered[0..w];
    let right = &filtered[w..w + h];
    let bottom: Vec<[u8; 4]> = filtered[w + h..2 * w + h].iter().copied().rev().collect();
    let left: Vec<[u8; 4]> = filtered[2 * w + h..2 * w + 2 * h].iter().copied().rev().collect();

    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let wt = (h - y) as f64 / h as f64;
            let wb = 1.0 + (y as isize - h as isize) as f64 / h as f64;
            let wl = (w - x) as f64 / w as f64;
            let wr = 1.0 + (x as isize - w as isize) as f64 / w as f64;

            let m1 = wt.max(wb);
            let m2 = wl.max(wr);
            let ratio = if m2 > 1e-9 { m1 / m2 } else { 1.0 };

            let mut wt = wt * ratio;
            let mut wb = wb * ratio;
            let mut wl = wl / ratio;
            let mut wr = wr / ratio;
            let sum = (wt + wb + wl + wr).max(1e-9);
            wt /= sum;
            wb /= sum;
            wl /= sum;
            wr /= sum;

            let mut out_px = [0u8; 4];
            for c in 0..4 {
                let v = wt * top[x][c] as f64
                    + wb * bottom[x][c] as f64
                    + wl * left[y][c] as f64
                    + wr * right[y][c] as f64;
                out_px[c] = v.clamp(0.0, 255.0) as u8;
            }
            img.put_pixel(x0 + x as u32, y0 + y as u32, Rgba(out_px));
        }
    }
}

pub fn crop_image(img: &RgbaImage, rect: PixelRect) -> RgbaImage {
    let (iw, ih) = img.dimensions();
    let x = rect.x.min(iw.saturating_sub(1));
    let y = rect.y.min(ih.saturating_sub(1));
    let w = rect.w.max(1).min(iw - x);
    let h = rect.h.max(1).min(ih - y);
    imageops::crop_imm(img, x, y, w, h).to_image()
}

pub fn resize_image(img: &RgbaImage, new_w: u32, new_h: u32) -> RgbaImage {
    imageops::resize(img, new_w.max(1), new_h.max(1), FilterType::Lanczos3)
}

pub fn rotate_90_cw(img: &RgbaImage) -> RgbaImage {
    imageops::rotate90(img)
}

pub fn rotate_90_ccw(img: &RgbaImage) -> RgbaImage {
    imageops::rotate270(img)
}

pub fn mirror_horizontal(img: &RgbaImage) -> RgbaImage {
    imageops::flip_horizontal(img)
}

pub fn mirror_vertical(img: &RgbaImage) -> RgbaImage {
    imageops::flip_vertical(img)
}

/// Mirrors `OpvBitmapSource::RotateAndCropToSameSize`: rotates around center and scales
/// down/up by `min(w / (w*|cos| + h*|sin|), h / (h*|cos| + w*|sin|))`? Actually in
/// `RotateAndCropToSameSize` (`0x10e84`), it zooms in so the rotated image fills the original
/// rectangle without empty corners!
pub fn rotate_and_crop_same_size(src: &RgbaImage, angle_deg: f64) -> RgbaImage {
    let (iw, ih) = src.dimensions();
    if iw == 0 || ih == 0 || angle_deg.abs() < 1e-6 {
        return src.clone();
    }
    let w = iw as f64;
    let h = ih as f64;
    let rad = angle_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();

    // Scale factor so no background corners appear inside the original frame
    let req_w = w * cos_a.abs() + h * sin_a.abs();
    let req_h = h * cos_a.abs() + w * sin_a.abs();
    let scale = (req_w / w).max(req_h / h).max(1.0);

    let cx = (w - 1.0) * 0.5;
    let cy = (h - 1.0) * 0.5;
    let mut out = RgbaImage::new(iw, ih);

    for y in 0..ih {
        let dy = (y as f64 - cy) / scale;
        for x in 0..iw {
            let dx = (x as f64 - cx) / scale;
            let sx = dx * cos_a + dy * sin_a + cx;
            let sy = -dx * sin_a + dy * cos_a + cy;
            out.put_pixel(x, y, sample_bilinear(src, sx, sy));
        }
    }
    out
}

fn sample_bilinear(img: &RgbaImage, x: f64, y: f64) -> Rgba<u8> {
    let (w, h) = img.dimensions();
    let x0 = (x.floor() as i64).clamp(0, w as i64 - 1) as u32;
    let y0 = (y.floor() as i64).clamp(0, h as i64 - 1) as u32;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = (x - x.floor()).clamp(0.0, 1.0);
    let fy = (y - y.floor()).clamp(0.0, 1.0);

    let p00 = img.get_pixel(x0, y0).0;
    let p10 = img.get_pixel(x1, y0).0;
    let p01 = img.get_pixel(x0, y1).0;
    let p11 = img.get_pixel(x1, y1).0;

    let mut out = [0u8; 4];
    for c in 0..4 {
        let top = p00[c] as f64 * (1.0 - fx) + p10[c] as f64 * fx;
        let bot = p01[c] as f64 * (1.0 - fx) + p11[c] as f64 * fx;
        out[c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
    }
    Rgba(out)
}

/// Builds an animated GIF from a list of image paths (`Ctrl+G` -> `GifWindow`).
pub fn make_gif_from_files(
    paths: &[PathBuf],
    out_path: &Path,
    delay_ms: u32,
    max_w: u32,
    max_h: u32,
    infinite_loop: bool,
) -> Result<(), String> {
    if paths.is_empty() {
        return Err("No images loaded".into());
    }
    let first = image::open(&paths[0]).map_err(|e| e.to_string())?.to_rgba8();
    let (mut tw, mut th) = first.dimensions();
    if max_w > 0 && tw > max_w {
        let ratio = max_w as f64 / tw as f64;
        tw = max_w;
        th = (th as f64 * ratio).round().max(1.0) as u32;
    }
    if max_h > 0 && th > max_h {
        let ratio = max_h as f64 / th as f64;
        th = max_h;
        tw = (tw as f64 * ratio).round().max(1.0) as u32;
    }

    let mut out_file = File::create(out_path).map_err(|e| e.to_string())?;
    let mut encoder = gif::Encoder::new(&mut out_file, tw as u16, th as u16, &[])
        .map_err(|e| e.to_string())?;
    if infinite_loop {
        encoder
            .set_repeat(gif::Repeat::Infinite)
            .map_err(|e| e.to_string())?;
    }

    let delay_cs = (delay_ms.max(20) / 10) as u16;
    for p in paths {
        let rgba = image::open(p).map_err(|e| e.to_string())?.to_rgba8();
        let resized = if rgba.dimensions() != (tw, th) {
            imageops::resize(&rgba, tw, th, FilterType::Triangle)
        } else {
            rgba
        };
        let mut raw = resized.into_raw();
        let mut frame = gif::Frame::from_rgba_speed(tw as u16, th as u16, &mut raw, 10);
        frame.delay = delay_cs;
        encoder.write_frame(&frame).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_sort_orders_numbers_logically() {
        let mut names = ["img10.png", "img2.png", "img1.png", "img20.png"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, ["img1.png", "img2.png", "img10.png", "img20.png"]);
    }

    #[test]
    fn ring_index_steps_and_loops() {
        let mut r = RingIndex::default();
        r.infinite_loop = true;
        r.init(3, 0);
        assert_eq!(r.step(-1), Some(2));
        assert_eq!(r.step(1), Some(0));
        r.infinite_loop = false;
        assert_eq!(r.step(-1), None);
    }

    #[test]
    fn color_key_make_transparent_replaces_all_matching_pixels() {
        let mut img = RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 255, 255]));
        img.put_pixel(2, 2, image::Rgba([10, 20, 30, 255]));
        let changed = make_transparent_key(&mut img, 0, 0, 1, 1, [0, 0, 0, 0]);
        assert!(changed);
        assert_eq!(img.get_pixel(3, 3).0, [0, 0, 0, 0]);
        assert_eq!(img.get_pixel(2, 2).0, [10, 20, 30, 255]);
    }

    #[test]
    fn inpaint_selection_fills_interior_smoothly() {
        let mut img = RgbaImage::from_pixel(10, 10, image::Rgba([120, 120, 120, 255]));
        img.put_pixel(5, 5, image::Rgba([0, 0, 0, 255]));
        insert_selection_inpaint(
            &mut img,
            PixelRect {
                x: 2,
                y: 2,
                w: 6,
                h: 6,
            },
        );
        assert_eq!(img.get_pixel(5, 5).0, [120, 120, 120, 255]);
    }

    #[test]
    fn free_rotate_crop_preserves_dimensions() {
        let img = RgbaImage::from_pixel(40, 30, image::Rgba([50, 100, 150, 255]));
        let out = rotate_and_crop_same_size(&img, 15.0);
        assert_eq!(out.dimensions(), (40, 30));
        assert_eq!(out.get_pixel(20, 15).0, [50, 100, 150, 255]);
    }

    #[test]
    fn edge_background_removal_preserves_isolated_interior_subject() {
        let mut img = RgbaImage::from_pixel(10, 10, image::Rgba([250, 250, 250, 255]));
        // Interior subject ring in dark blue + trapped white dot inside the ring
        for y in 3..7 {
            for x in 3..7 {
                img.put_pixel(x, y, image::Rgba([20, 40, 200, 255]));
            }
        }
        img.put_pixel(5, 5, image::Rgba([250, 250, 250, 255]));

        let changed = remove_background_from_edges(&mut img, 12);
        assert!(changed);
        assert!(image_has_transparency(&img));
        assert_eq!(img.get_pixel(0, 0).0, [0, 0, 0, 0]);
        assert_eq!(img.get_pixel(4, 4).0, [20, 40, 200, 255]);
        assert_eq!(img.get_pixel(5, 5).0, [250, 250, 250, 255]);
    }

    #[test]
    fn png_save_roundtrips_transparency() {
        let mut img = RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 0, 0]));
        img.put_pixel(1, 1, image::Rgba([12, 34, 56, 128]));
        let tmp = std::env::temp_dir().join("opv_test_alpha.png");
        save_image_to_path(&img, &tmp, 95).unwrap();
        let reloaded = load_image_from_path(&tmp).unwrap();
        let px = reloaded.active_image().get_pixel(0, 0).0;
        let mid = reloaded.active_image().get_pixel(1, 1).0;
        let _ = fs::remove_file(&tmp);
        assert_eq!(px[3], 0);
        assert_eq!(mid, [12, 34, 56, 128]);
    }
}
