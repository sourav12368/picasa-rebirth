use crate::config::ColorAdjustments;
use image::RgbaImage;

/// Applies the exact `shader1.fx` color adjustment pipeline to an RGBA image,
/// using row-level multi-threading and a precomputed gamma LUT for real-time slider speed.
pub fn apply_color_shader1(src: &RgbaImage, adj: &ColorAdjustments) -> RgbaImage {
    if adj.is_identity() {
        return src.clone();
    }

    let (w, h) = src.dimensions();
    let total_px = (w as usize) * (h as usize);
    if total_px == 0 {
        return src.clone();
    }

    let ang = adj.hue.to_radians();
    let do_hue = adj.hue.abs() > 1e-5;
    let cosa = ang.cos();
    let sina = ang.sin();
    let k = 0.577_350_269_189_626_f32;
    let one_minus_cosa = 1.0 - cosa;
    let inv_gamma = if adj.gamma.abs() > 1e-4 {
        1.0 / adj.gamma
    } else {
        100.0
    };

    // Precompute normalized + optionally inverted + gamma-corrected LUT for 8-bit channels
    let mut lut = [0.0f32; 256];
    let use_gamma = (inv_gamma - 1.0).abs() > 1e-5;
    for (i, slot) in lut.iter_mut().enumerate() {
        let mut v = i as f32 * (1.0 / 255.0);
        if adj.negative {
            v = 1.0 - v;
        }
        if use_gamma {
            v = v.powf(inv_gamma);
        }
        *slot = v;
    }

    let mut out_raw = vec![0u8; total_px * 4];
    let src_raw = src.as_raw();

    let process_chunk = |in_bytes: &[u8], out_bytes: &mut [u8]| {
        for (p, o) in in_bytes.chunks_exact(4).zip(out_bytes.chunks_exact_mut(4)) {
            let mut a = p[3] as f32 * (1.0 / 255.0);
            let mut r = lut[p[0] as usize];
            let mut g = lut[p[1] as usize];
            let mut b = lut[p[2] as usize];

            if do_hue {
                let dot_k = k * (r + g + b);
                let cross_r = k * (b - g);
                let cross_g = k * (r - b);
                let cross_b = k * (g - r);
                r = r * cosa + cross_r * sina + k * dot_k * one_minus_cosa;
                g = g * cosa + cross_g * sina + k * dot_k * one_minus_cosa;
                b = b * cosa + cross_b * sina + k * dot_k * one_minus_cosa;
            }

            r += adj.brightness;
            g += adj.brightness;
            b += adj.brightness;

            let luminance = r * 0.299 + g * 0.587 + b * 0.114;
            let lum_diff = 0.5 - luminance;
            let lum_factor = 1.0 - 4.0 * lum_diff * lum_diff;
            let tin_factor = adj.tint * lum_factor;
            let temp_factor = adj.temperature * lum_factor;

            r = (r + adj.red + tin_factor * 0.5 + temp_factor).clamp(0.0, 1.0);
            g = (g + adj.green - tin_factor).clamp(0.0, 1.0);
            b = (b + adj.blue + tin_factor * 0.5 - temp_factor).clamp(0.0, 1.0);

            r = luminance + (r - luminance) * adj.saturation;
            g = luminance + (g - luminance) * adj.saturation;
            b = luminance + (b - luminance) * adj.saturation;

            let c_scale = 1.0 + adj.contrast;
            r = (r - 0.5) * c_scale + 0.5;
            g = (g - 0.5) * c_scale + 0.5;
            b = (b - 0.5) * c_scale + 0.5;

            if adj.opacity < 0.0 {
                let delta = adj.opacity * 0.5;
                a = (a + delta).clamp(0.0, 1.0);
                r += delta;
                g += delta;
                b += delta;
            } else if adj.opacity > 0.0 {
                a = (a + adj.opacity).clamp(0.0, 1.0);
            }

            o[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            o[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            o[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            o[3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    };

    let workers = if total_px >= 65_536 {
        std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 16))
            .unwrap_or(4)
    } else {
        1
    };

    if workers <= 1 {
        process_chunk(src_raw, &mut out_raw);
    } else {
        let px_per_worker = total_px.div_ceil(workers);
        let bytes_per_chunk = px_per_worker * 4;
        std::thread::scope(|scope| {
            for (in_c, out_c) in src_raw
                .chunks(bytes_per_chunk)
                .zip(out_raw.chunks_mut(bytes_per_chunk))
            {
                scope.spawn(move || process_chunk(in_c, out_c));
            }
        });
    }

    RgbaImage::from_raw(w, h, out_raw).unwrap_or_else(|| src.clone())
}

/// Combines image-level and viewer-level color adjustments into a single pass.
pub fn combine_adjustments(img: &ColorAdjustments, viewer: &ColorAdjustments) -> ColorAdjustments {
    ColorAdjustments {
        brightness: img.brightness + viewer.brightness,
        contrast: (1.0 + img.contrast) * (1.0 + viewer.contrast) - 1.0,
        saturation: img.saturation * viewer.saturation,
        hue: img.hue + viewer.hue,
        gamma: img.gamma * viewer.gamma,
        temperature: img.temperature + viewer.temperature,
        tint: img.tint + viewer.tint,
        red: img.red + viewer.red,
        green: img.green + viewer.green,
        blue: img.blue + viewer.blue,
        opacity: img.opacity,
        negative: img.negative ^ viewer.negative,
    }
}

/// Applies the exact `shader2.fx` edge-preserving 3x3 noise removal (`Ctrl+N`), smoothsize = 1.2,
/// multi-threaded across row bands.
pub fn apply_noise_removal_shader2(src: &RgbaImage, smooth_size: f32) -> RgbaImage {
    let (w, h) = src.dimensions();
    if w == 0 || h == 0 {
        return src.clone();
    }
    let step = smooth_size.round().max(1.0) as i32;
    let wi = w as i32;
    let hi = h as i32;
    let row_bytes = (w as usize) * 4;
    let src_raw = src.as_raw();
    let mut out_raw = vec![0u8; src_raw.len()];

    let workers = if (w as usize) * (h as usize) >= 32_768 {
        std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 16))
            .unwrap_or(4)
    } else {
        1
    };
    let rows_per_chunk = (h as usize).div_ceil(workers).max(1);

    let process_rows = |y_start: usize, out_slice: &mut [u8]| {
        let num_rows = out_slice.len() / row_bytes;
        for ry in 0..num_rows {
            let y = (y_start + ry) as i32;
            let out_row = &mut out_slice[ry * row_bytes..(ry + 1) * row_bytes];
            let sy_rows = [
                (y - step).clamp(0, hi - 1) as usize * row_bytes,
                y as usize * row_bytes,
                (y + step).clamp(0, hi - 1) as usize * row_bytes,
            ];
            let center_row = sy_rows[1];

            for x in 0..wi {
                let ci = center_row + (x as usize) * 4;
                let cr = src_raw[ci] as f32 * (1.0 / 255.0);
                let cg = src_raw[ci + 1] as f32 * (1.0 / 255.0);
                let cb = src_raw[ci + 2] as f32 * (1.0 / 255.0);

                let sx_cols = [
                    (x - step).clamp(0, wi - 1) as usize * 4,
                    (x as usize) * 4,
                    (x + step).clamp(0, wi - 1) as usize * 4,
                ];

                let (mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32);
                for &r_off in &sy_rows {
                    for &c_off in &sx_cols {
                        let i = r_off + c_off;
                        sr += src_raw[i] as u32;
                        sg += src_raw[i + 1] as u32;
                        sb += src_raw[i + 2] as u32;
                    }
                }
                let inv_9_255 = 1.0 / (9.0 * 255.0);
                let mr = sr as f32 * inv_9_255;
                let mg = sg as f32 * inv_9_255;
                let mb = sb as f32 * inv_9_255;

                let diff = (cr - mr).abs().max((cg - mg).abs()).max((cb - mb).abs());
                let xx = if diff <= 1e-5 {
                    1.0
                } else {
                    (0.01 * (1.0 / diff - 1.0)).clamp(0.0, 1.0)
                };

                let r = ((1.0 - xx) * cr + xx * mr).clamp(0.0, 1.0);
                let g = ((1.0 - xx) * cg + xx * mg).clamp(0.0, 1.0);
                let b = ((1.0 - xx) * cb + xx * mb).clamp(0.0, 1.0);

                let oi = (x as usize) * 4;
                out_row[oi] = (r * 255.0).round() as u8;
                out_row[oi + 1] = (g * 255.0).round() as u8;
                out_row[oi + 2] = (b * 255.0).round() as u8;
                out_row[oi + 3] = src_raw[ci + 3];
            }
        }
    };

    if workers <= 1 {
        process_rows(0, &mut out_raw);
    } else {
        let bytes_per_chunk = rows_per_chunk * row_bytes;
        std::thread::scope(|scope| {
            for (chunk_idx, out_c) in out_raw.chunks_mut(bytes_per_chunk).enumerate() {
                let y_start = chunk_idx * rows_per_chunk;
                scope.spawn(move || process_rows(y_start, out_c));
            }
        });
    }

    RgbaImage::from_raw(w, h, out_raw).unwrap_or_else(|| src.clone())
}

/// Picasa Photo Viewer cubic smoothstep easing (`GooglePhotoViewer.exe` `0x42ea30`): `t^2 * (3 - 2t)`.
pub fn picasa_smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Picasa Photo Viewer normalized exponential easing (`GooglePhotoViewer.exe` `0x42ea50` + `0x504dc0`):
/// fast initial response `(1 - exp(-8t))` normalized to reach exact `1.0` at `t = 1`.
pub fn picasa_ease_exp(t: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let denom = 1.0 - (-8.0_f64).exp();
    ((1.0 - (-8.0 * t).exp()) / denom).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_shader1_preserves_pixels() {
        let mut img = RgbaImage::new(2, 2);
        img.put_pixel(0, 0, image::Rgba([10, 20, 30, 255]));
        img.put_pixel(1, 0, image::Rgba([200, 150, 100, 128]));
        let out = apply_color_shader1(&img, &ColorAdjustments::default());
        assert_eq!(out.get_pixel(0, 0).0, [10, 20, 30, 255]);
        assert_eq!(out.get_pixel(1, 0).0, [200, 150, 100, 128]);
    }

    #[test]
    fn negative_shader1_inverts_rgb_keeps_alpha() {
        let mut img = RgbaImage::new(1, 1);
        img.put_pixel(0, 0, image::Rgba([10, 100, 255, 200]));
        let mut adj = ColorAdjustments::default();
        adj.negative = true;
        let out = apply_color_shader1(&img, &adj);
        assert_eq!(out.get_pixel(0, 0).0, [245, 155, 0, 200]);
    }

    #[test]
    fn shader2_smooths_isolated_noise_pixel() {
        let mut img = RgbaImage::from_pixel(5, 5, image::Rgba([100, 100, 100, 255]));
        img.put_pixel(2, 2, image::Rgba([105, 105, 105, 255]));
        let out = apply_noise_removal_shader2(&img, 1.2);
        assert!(out.get_pixel(2, 2).0[0] <= 105);
        assert!(out.get_pixel(2, 2).0[0] >= 100);
    }

    #[test]
    fn picasa_easing_curves_match_endpoints_and_monotonicity() {
        assert_eq!(picasa_ease_exp(0.0), 0.0);
        assert_eq!(picasa_ease_exp(1.0), 1.0);
        assert!(picasa_ease_exp(0.25) > 0.8);
        assert!(picasa_ease_exp(0.5) > picasa_ease_exp(0.25));
        assert_eq!(picasa_smoothstep(0.0), 0.0);
        assert!((picasa_smoothstep(0.5) - 0.5).abs() < 1e-12);
        assert_eq!(picasa_smoothstep(1.0), 1.0);
    }
}
