use crate::{
    app::Photos, image_ops as ops, keymap::KeyCombo, metadata::ImageMetadata, platform,
    viewer::Surface,
};
use gpui::Context;
use image::{imageops, RgbaImage};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Menu,
    Tray,
    Save,
    SaveAs,
    Selection,
    Copy,
    Cut,
    Paste,
    Reveal,
    External,
    Wallpaper,
    Exif,
    Map,
    Rename,
    Delete(bool),
    Gif,
    Print,
    DirectPrint,
    Export,
    Slide,
    Rotate(bool),
    Busy,
}
use Action::*;
impl Action {
    pub fn key(k: &KeyCombo) -> Option<Self> {
        Some(match (k.key.as_str(), k.ctrl, k.alt, k.shift) {
            ("S", true, false, false) => Save,
            ("S", true, true, false) => SaveAs,
            ("S", true, false, true) => Selection,
            ("C", true, false, false) => Copy,
            ("X", true, false, false) => Cut,
            ("V", true, false, false) => Paste,
            ("E", true, false, false) => External,
            ("F", true, false, false) => Reveal,
            ("B", true, false, false) => Wallpaper,
            ("I", true, false, false) => Exif,
            ("I", false, false, true) => Map,
            ("F2", false, false, false) => Rename,
            ("Delete", false, false, p) => Delete(p),
            ("G", true, false, false) => Gif,
            ("P", true, false, false) => Print,
            ("P", false, false, true) => DirectPrint,
            _ => return None,
        })
    }
    pub fn library(self) -> bool {
        matches!(
            self,
            Reveal | External | Rename | Delete(false) | Gif | Print | Copy
        )
    }
}
#[derive(Clone, Copy)]
pub struct Settings {
    pub delay: u32,
    pub width: u32,
    pub height: u32,
    pub repeat: bool,
    pub letter: bool,
    pub landscape: bool,
    pub horizontal: bool,
    pub vertical: bool,
    pub rotation: u8,
    pub margin: u32,
    pub scale: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            delay: 200,
            width: 1280,
            height: 720,
            repeat: true,
            letter: false,
            landscape: false,
            horizontal: true,
            vertical: true,
            rotation: 0,
            margin: 10,
            scale: 100,
        }
    }
}
impl Settings {
    pub fn layout(self, src: &RgbaImage, height: u32) -> RgbaImage {
        let (mut x, mut y) = if self.letter {
            (215.9, 279.4)
        } else {
            (210., 297.)
        };
        if self.landscape {
            std::mem::swap(&mut x, &mut y)
        }
        let unit = height as f32 / y;
        let width = (x * unit).round() as u32;
        let m = (self.margin as f32 * unit).round() as u32;
        let rot = match self.rotation % 4 {
            1 => Some(imageops::rotate90(src)),
            2 => Some(imageops::rotate180(src)),
            3 => Some(imageops::rotate270(src)),
            _ => None,
        };
        let src = rot.as_ref().unwrap_or(src);
        let factor = ((width - 2 * m) as f32 / src.width() as f32)
            .min((height - 2 * m) as f32 / src.height() as f32)
            * self.scale as f32
            / 100.;
        let img = imageops::resize(
            src,
            ((src.width() as f32 * factor) as u32).max(1),
            ((src.height() as f32 * factor) as u32).max(1),
            imageops::FilterType::Triangle,
        );
        let mut out = RgbaImage::from_pixel(width, height, image::Rgba([255; 4]));
        imageops::overlay(
            &mut out,
            &img,
            if self.horizontal {
                (width as i64 - img.width() as i64) / 2
            } else {
                m as i64
            },
            if self.vertical {
                (height as i64 - img.height() as i64) / 2
            } else {
                m as i64
            },
        );
        out
    }
}
#[derive(Default)]
pub struct Tools {
    pub dialog: Option<Action>,
    pub paths: Vec<PathBuf>,
    pub name: String,
    pub skip: bool,
    pub meta: ImageMetadata,
    pub status: String,
    pub toast: Option<String>,
    pub sequence: u64,
    pub settings: Settings,
    pub page: Option<Surface>,
    pub print_input: Option<RgbaImage>,
    pub field: Option<usize>,
    pub select_all: bool,
    pub pasted: Option<tempfile::TempPath>,
}
fn err(e: impl ToString) -> String {
    e.to_string()
}
fn extension(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
fn atomic(target: &Path, overwrite: bool, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let tmp = tempfile::Builder::new()
        .suffix(&format!(".{}", extension(target)))
        .tempfile_in(target.parent().unwrap_or(Path::new(".")))
        .map_err(err)?;
    write(tmp.path())?;
    tmp.as_file().sync_all().map_err(err)?;
    if overwrite {
        tmp.persist(target)
    } else {
        tmp.persist_noclobber(target)
    }
    .map_err(err)?;
    Ok(())
}
fn rename_file(p: &Path, name: &str) -> Result<PathBuf> {
    let name = name.trim();
    if name.is_empty()
        || name.contains(['/', '\\', ':'])
        || name.ends_with('.')
        || name.chars().any(char::is_control)
    {
        return Err("Enter a file name without folders.".into());
    }
    let mut new = p.with_file_name(name);
    if new.extension().is_none() {
        if let Some(ext) = p.extension() {
            new.set_extension(ext);
        }
    }
    if new == p {
        return Ok(new);
    }
    if !ops::is_supported_image(&new) {
        return Err("Use an image extension.".into());
    }
    // Same-directory link creation fails if any destination already exists.
    fs::hard_link(p, &new).map_err(err)?;
    fs::remove_file(p).map_err(|e| format!("Both file names remain. {e}"))?;
    Ok(new)
}
fn merge(img: &mut RgbaImage, src: &RgbaImage, rect: ops::PixelRect) {
    let scaled = ops::resize_image(src, rect.w, rect.h);
    imageops::overlay(img, &scaled, rect.x.into(), rect.y.into());
}
fn confirm(msg: &str) -> bool {
    let _pause = crate::platform::ModalElevationGuard::pause();
    rfd::MessageDialog::new()
        .set_title("Picasa Rebirth")
        .set_description(msg)
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        == rfd::MessageDialogResult::Yes
}
impl Photos {
    pub fn can_leave(&self) -> bool {
        if self.tools.dialog == Some(Busy) {
            return false;
        }
        !(self.viewer.active && (self.viewer.dirty || self.edit.preview))
            || confirm("Discard unsaved changes to this photo?")
    }
    pub fn screenshot_dialog(&mut self, cx: &mut Context<Self>) {
        if let Ok(name) = std::env::var("PICASA_DIALOG") {
            self.file_action(
                match name.as_str() {
                    "exif" => Exif,
                    "print" => Print,
                    "gif" => Gif,
                    "menu" => Menu,
                    "rename" => Rename,
                    _ => return,
                },
                cx,
            )
        }
    }
    pub fn toast(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        self.tools.toast = Some(msg.into());
        self.tools.sequence += 1;
        let id = self.tools.sequence;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            this.update(cx, |s, cx| {
                if s.tools.sequence == id {
                    s.tools.toast = None;
                    cx.notify()
                }
            })
            .ok();
        })
        .detach();
        cx.notify()
    }
    pub fn close_tools(&mut self) {
        if let Some(p) = self.tools.page.take() {
            self.viewer.retired.push(p)
        }
        self.tools.print_input = None;
        self.tools.dialog = None;
        self.tools.status.clear();
        self.tools.field = None;
        self.tools.skip = false;
    }
    pub fn preview_page(&mut self) {
        if let Some(img) = &self.tools.print_input {
            let p = Surface::make(&self.tools.settings.layout(img, 260));
            if let Some(old) = self.tools.page.replace(p) {
                self.viewer.retired.push(old)
            }
        }
    }
    pub fn file_action(&mut self, a: Action, cx: &mut Context<Self>) {
        if self.tools.dialog == Some(Busy)
            || self.viewer.loading
            || self.library.scanning && !self.viewer.active
        {
            return;
        }
        self.viewer.menu = false;
        self.viewer.playing = false;
        self.viewer.slideshow = false;
        self.tools.paths = if self.viewer.active {
            if a == Gif {
                self.viewer.files.clone()
            } else {
                self.viewer.current().cloned().into_iter().collect()
            }
        } else if a == Tray || self.tools.dialog == Some(Tray) {
            self.library.tray.clone()
        } else {
            self.library.selected.clone()
        };
        self.close_tools();
        if let Err(e) = self.run_file(a, cx) {
            self.toast(e, cx)
        }
        cx.notify()
    }
    fn run_file(&mut self, a: Action, cx: &mut Context<Self>) -> Result<()> {
        if a == Paste {
            self.tools.paths.clear();
        }
        let path = if a == Paste {
            PathBuf::new()
        } else {
            self.tools
                .paths
                .first()
                .cloned()
                .ok_or("No photo selected")?
        };
        if self.edit.preview
            && matches!(
                a,
                Save | SaveAs | Selection | Cut | Paste | Print | DirectPrint | Copy
            )
        {
            return Err("Apply or cancel the edit preview first.".into());
        }
        if !self.viewer.active && self.tools.paths.iter().any(|p| !p.is_file()) {
            return Err("One or more photos are missing. Refresh the folder and retry.".into());
        }
        let paths = self.tools.paths.clone();
        match a {
            Menu | Tray => self.tools.dialog = Some(a),
            Exif => self.tools.dialog = Some(a),
            Map => {
                let (lat, lon) = self
                    .tools
                    .meta
                    .gps_lat_lon
                    .ok_or("No GPS metadata in this image")?;
                platform::open_url(&format!(
                    "https://www.google.com/maps/search/?api=1&query={lat},{lon}"
                ))
            }
            External => platform::open_with_system(&path),
            Reveal => platform::show_in_folder(&path),
            Wallpaper => platform::set_desktop_wallpaper(&path)?,
            Rename => {
                self.tools.name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into();
                self.tools.select_all = true;
                self.tools.dialog = Some(a)
            }
            Delete(permanent) => {
                if !self.can_leave() {
                    return Ok(());
                }
                self.tools.dialog = Some(a);
                if paths.len() == 1
                    && if permanent {
                        self.config.never_ask_perm_delete
                    } else {
                        self.config.never_ask_trash
                    }
                {
                    self.apply_files(cx)
                }
            }
            Save | SaveAs | Selection => {
                let src = self.pixels().ok_or("No image")?;
                let selected = a == Selection;
                let img = if selected {
                    ops::crop_image(src, self.edit.selection.ok_or("Select a region first")?)
                } else {
                    src.clone()
                };
                let alpha = ops::image_has_transparency(&img);
                let current = extension(&path);
                let direct = a == Save
                    && !self.viewer.image.as_ref().is_some_and(|d| d.is_animated)
                    && matches!(
                        current.as_str(),
                        "png" | "jpg" | "jpeg" | "bmp" | "tif" | "tiff"
                    )
                    && (!alpha || matches!(current.as_str(), "png" | "tif" | "tiff"))
                    && !self.tools.pasted.as_ref().is_some_and(|p| **p == path);
                let (dest, overwrite) = if direct {
                    (path.clone(), true)
                } else {
                    let png = selected || alpha;
                    let ext = if png {
                        ".png"
                    } else {
                        &self.config.default_save_format
                    };
                    let _pause = crate::platform::ModalElevationGuard::pause();
                    let mut picker = rfd::FileDialog::new()
                        .set_file_name(format!(
                            "{}{}",
                            path.file_stem().unwrap_or_default().to_string_lossy(),
                            ext
                        ))
                        .add_filter("PNG", &["png"]);
                    if !png {
                        picker = picker
                            .add_filter("JPEG", &["jpg", "jpeg"])
                            .add_filter("Bitmap", &["bmp"])
                            .add_filter("TIFF", &["tif", "tiff"])
                            .add_filter("GIF", &["gif"])
                    }
                    let Some(mut p) = picker.save_file() else {
                        return Ok(());
                    };
                    if p.extension().is_none() {
                        p.set_extension(ext.trim_start_matches('.'));
                    }
                    if png && extension(&p) != "png" {
                        p.set_extension("png");
                    }
                    if selected && p == path {
                        return Err("Choose a separate file for the selection.".into());
                    }
                    let overwrite = p.exists();
                    if overwrite && !confirm(&format!("Replace {}?", p.display())) {
                        return Ok(());
                    }
                    (p, overwrite)
                };
                let quality = self.config.jpeg_quality;
                self.job(cx, move || {
                    atomic(&dest, overwrite, |p| {
                        ops::save_image_to_path(&img, p, quality)
                    })?;
                    Ok((
                        format!("Saved {}", dest.display()),
                        (!selected).then_some(dest),
                    ))
                });
            }
            Copy | Cut => {
                let img = if self.viewer.active {
                    let src = self.pixels().ok_or("No photo")?;
                    if let Some(r) = self.edit.selection {
                        ops::crop_image(src, r)
                    } else {
                        src.clone()
                    }
                } else {
                    image::open(path).map_err(err)?.to_rgba8()
                };
                let (w, h) = img.dimensions();
                arboard::Clipboard::new()
                    .map_err(err)?
                    .set_image(arboard::ImageData {
                        width: w as _,
                        height: h as _,
                        bytes: img.into_raw().into(),
                    })
                    .map_err(err)?;
                if a == Cut && self.edit.selection.is_some() {
                    self.crop_action("Delete")
                }
                self.toast("Copied image", cx)
            }
            Paste => {
                let clip = arboard::Clipboard::new()
                    .map_err(err)?
                    .get_image()
                    .map_err(err)?;
                let img =
                    RgbaImage::from_raw(clip.width as _, clip.height as _, clip.bytes.into_owned())
                        .ok_or("Invalid clipboard image")?;
                if let Some(rect) = self.edit.selection {
                    let mut out = self.pixels().ok_or("No image")?.clone();
                    merge(&mut out, &img, rect);
                    self.commit_pixels(out)
                } else if self.can_leave() {
                    let tmp = tempfile::Builder::new()
                        .prefix("Pasted image")
                        .suffix(".png")
                        .tempfile()
                        .map_err(err)?
                        .into_temp_path();
                    img.save(&tmp).map_err(err)?;
                    self.start_viewer(vec![tmp.to_path_buf()], 0, cx);
                    self.tools.pasted = Some(tmp)
                }
            }
            Gif => self.tools.dialog = Some(a),
            Print | DirectPrint => {
                self.tools.print_input = Some(if self.viewer.active {
                    self.pixels().ok_or("No image")?.clone()
                } else {
                    image::open(path).map_err(err)?.to_rgba8()
                });
                self.tools.dialog = Some(Print);
                if a == DirectPrint {
                    self.apply_files(cx)
                } else {
                    self.preview_page()
                }
            }
            Slide => {
                self.start_viewer(paths, 0, cx);
                self.viewer.slideshow = true
            }
            Export | Rotate(_) => {
                let _pause = crate::platform::ModalElevationGuard::pause();
                let Some(folder) = rfd::FileDialog::new()
                    .set_title("Export copies to a folder")
                    .pick_folder()
                else {
                    return Ok(());
                };
                self.job(cx, move || {
                    let mut count = 0;
                    for p in paths {
                        let dest = folder
                            .join(p.file_name().ok_or("Unnamed file")?)
                            .with_extension("png");
                        let mut im = image::open(&p).map_err(err)?.to_rgba8();
                        if let Rotate(cw) = a {
                            im = if cw {
                                ops::rotate_90_cw(&im)
                            } else {
                                ops::rotate_90_ccw(&im)
                            }
                        }
                        atomic(&dest, false, |tmp| im.save(tmp).map_err(err))
                            .map_err(|e| format!("{count} exported. {}: {e}", dest.display()))?;
                        count += 1;
                    }
                    Ok((format!("Exported {count} photos"), None))
                })
            }
            Busy => {}
        }
        Ok(())
    }
    fn job(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce() -> Result<(String, Option<PathBuf>)> + Send + 'static,
    ) {
        self.tools.dialog = Some(Busy);
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { work() }).await;
            this.update(cx, |s, cx| {
                s.close_tools();
                match result {
                    Err(e) => s.toast(e, cx),
                    Ok((msg, dest)) => {
                        if let Some(path) = dest {
                            s.viewer.dirty = false;
                            if s.viewer.current() == Some(&path) {
                                s.load_current(0, cx)
                            } else {
                                s.open_paths(vec![path], cx)
                            }
                            s.scan_roots(vec![], cx)
                        }
                        s.toast(msg, cx)
                    }
                }
            })
            .ok();
        })
        .detach();
    }
    pub fn apply_files(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = self.apply_dialog(cx) {
            self.tools.status = e
        }
        cx.notify()
    }
    fn apply_dialog(&mut self, cx: &mut Context<Self>) -> Result<()> {
        let paths = self.tools.paths.clone();
        let t = &mut self.tools;
        match t.dialog {
            Some(Rename) => {
                let new = rename_file(&paths[0], &t.name)?;
                self.relink(&paths[0], Some(new.clone()));
                self.tools.meta = crate::metadata::read_metadata(
                    &new,
                    self.tools.meta.width,
                    self.tools.meta.height,
                );
                self.scan_roots(vec![], cx);
                self.close_tools();
                self.toast("Renamed", cx)
            }
            Some(Delete(perm)) => {
                let skip = t.skip;
                let mut failures = Vec::new();
                let mut failed = vec![];
                let i = self.viewer.ring.current();
                for path in paths {
                    let result = if perm {
                        fs::remove_file(&path).map_err(err)
                    } else {
                        trash::delete(&path).map_err(err)
                    };
                    match result {
                        Ok(()) => self.relink(&path, None),
                        Err(e) => {
                            failures.push(e);
                            failed.push(path)
                        }
                    }
                }
                if skip && failures.is_empty() {
                    if perm {
                        self.config.never_ask_perm_delete = true
                    } else {
                        self.config.never_ask_trash = true
                    }
                    self.config.save()
                }
                self.close_tools();
                self.scan_roots(vec![], cx);
                if self.viewer.active && failed.is_empty() {
                    if self.viewer.files.is_empty() {
                        self.return_library(cx)
                    } else {
                        let n = self.viewer.files.len();
                        self.viewer.ring.init(n, i.min(n - 1));
                        self.load_current(0, cx)
                    }
                }
                if failures.is_empty() {
                    self.toast(
                        if perm {
                            "Deleted permanently"
                        } else {
                            "Moved to Trash"
                        },
                        cx,
                    )
                } else {
                    self.library.hold(failed);
                    self.toast(failures.join(", "), cx)
                }
            }
            Some(Gif) => {
                let _pause = crate::platform::ModalElevationGuard::pause();
                let Some(mut dest) = rfd::FileDialog::new()
                    .set_file_name("animation.gif")
                    .add_filter("GIF", &["gif"])
                    .save_file()
                else {
                    return Ok(());
                };
                dest.set_extension("gif");
                if paths.contains(&dest) || dest.exists() {
                    return Err("Choose a new GIF filename".into());
                }
                let s = t.settings;
                self.job(cx, move || {
                    atomic(&dest, false, |p| {
                        ops::make_gif_from_files(&paths, p, s.delay, s.width, s.height, s.repeat)
                    })?;
                    Ok((format!("Created {}", dest.display()), None))
                })
            }
            Some(Print) => {
                let src = t.print_input.take().ok_or("No page")?;
                let s = t.settings;
                self.job(cx, move || {
                    let page = s.layout(&src, 2400);
                    let temp = tempfile::Builder::new()
                        .suffix(".png")
                        .tempfile()
                        .map_err(err)?;
                    page.save(temp.path()).map_err(err)?;
                    platform::print_image_file(temp.path())?;
                    Ok(("Sent to printer".into(), None))
                })
            }
            _ => {}
        }
        Ok(())
    }
    pub fn save_layout(&mut self, cx: &mut Context<Self>) {
        let _pause = crate::platform::ModalElevationGuard::pause();
        if let Some(mut dest) = rfd::FileDialog::new()
            .set_file_name("layout.png")
            .add_filter("PNG", &["png"])
            .save_file()
        {
            dest.set_extension("png");
            let s = self.tools.settings;
            if let Some(src) = self.tools.print_input.take() {
                self.job(cx, move || {
                    atomic(&dest, false, |p| s.layout(&src, 2400).save(p).map_err(err))?;
                    Ok(("Saved print layout".into(), None))
                })
            }
        }
    }
    fn relink(&mut self, old: &Path, new: Option<PathBuf>) {
        for list in [
            &mut self.library.tray,
            &mut self.library.selected,
            &mut self.config.library_roots,
            &mut self.viewer.files,
        ] {
            list.retain_mut(|p| {
                if p != old {
                    return true;
                }
                if let Some(n) = &new {
                    *p = n.clone();
                    true
                } else {
                    false
                }
            })
        }
        if self.input.as_deref() == Some(old) {
            self.input = new.clone()
        }
        if self.config.stars.remove(old) {
            self.config.stars.extend(new)
        }
        self.config.save()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    #[test]
    fn safe_write_and_rename() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("photo.png");
        fs::write(&p, b"original").unwrap();
        assert!(atomic(&p, true, |tmp| {
            fs::write(tmp, b"incomplete").unwrap();
            Err("failed".into())
        })
        .is_err());
        assert!(atomic(&p, false, |tmp| fs::write(tmp, b"replacement").map_err(err)).is_err());
        assert_eq!(fs::read(&p).unwrap(), b"original");
        let other = dir.path().join("existing.png");
        fs::write(&other, b"other").unwrap();
        assert!(rename_file(&p, "existing").is_err());
        assert!(rename_file(&p, "../outside").is_err());
        let moved = rename_file(&p, "renamed").unwrap();
        assert!(!p.exists());
        assert_eq!(extension(&moved), "png");
        assert_eq!(fs::read(&moved).unwrap(), b"original");
        assert_eq!(fs::read(other).unwrap(), b"other");
    }
    #[test]
    fn selection_clipboard_layout_gif() {
        let dir = tempfile::tempdir().unwrap();
        let mut im = RgbaImage::from_pixel(80, 40, Rgba([255, 0, 0, 255]));
        let src = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 255, 128]));
        let r = ops::PixelRect {
            x: 10,
            y: 2,
            w: 12,
            h: 15,
        };
        merge(&mut im, &src, r);
        assert_eq!(im.get_pixel(0, 0)[2], 0);
        assert_eq!(im.get_pixel(10, 2)[2], 128);
        let crop = ops::crop_image(&im, r);
        assert_eq!(crop.dimensions(), (12, 15));
        let paths = [dir.path().join("a.png"), dir.path().join("b.png")];
        for (path, img) in paths.iter().zip([&im, &crop]) {
            atomic(path, false, |tmp| ops::save_image_to_path(img, tmp, 90)).unwrap();
            assert_eq!(image::open(path).unwrap().to_rgba8(), *img)
        }
        let gif = dir.path().join("animation.gif");
        atomic(&gif, false, |tmp| {
            ops::make_gif_from_files(&paths, tmp, 120, 40, 40, true)
        })
        .unwrap();
        let frames = ops::load_image_from_path(&gif).unwrap().frames;
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].delay_ms, 120);
        assert_eq!(frames[1].image.dimensions(), (40, 20));
        let page = Settings::default().layout(&im, 260);
        assert_eq!(page.dimensions(), (184, 260));
        assert_eq!(page.get_pixel(0, 0)[1], 255);
        assert_eq!(page.get_pixel(90, 130)[1], 0);
        let landscape = Settings {
            landscape: true,
            letter: true,
            rotation: 1,
            ..Default::default()
        }
        .layout(&im, 260);
        assert!(landscape.width() > 260);
        assert_eq!(
            crate::metadata::read_metadata(&paths[0], 80, 40).file_name,
            "a.png"
        );
    }
    #[gpui::test]
    fn destructive_prompts_are_separate_and_cancelable(cx: &mut gpui::TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("test.png");
        fs::write(&file, b"fixture").unwrap();
        let win = cx.add_window(|w, cx| {
            Photos::new(
                crate::config::AppConfig {
                    block_config_save: true,
                    ..Default::default()
                },
                None,
                true,
                w,
                cx,
            )
        });
        win.update(cx, |s, _, cx| {
            s.viewer.active = true;
            s.viewer.files = vec![file.clone()];
            s.viewer.ring.init(1, 0);
            for a in [Delete(false), Delete(true), Rename] {
                s.file_action(a, cx);
                assert_eq!(s.tools.dialog, Some(a));
                s.close_tools();
                assert!(file.exists())
            }
            s.file_action(Delete(true), cx);
            s.apply_files(cx);
            assert!(!file.exists());
            assert!(!s.viewer.active);
        })
        .unwrap();
    }
}
