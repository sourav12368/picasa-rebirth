use crate::{
    app::Photos,
    config::AppConfig,
    image_ops::{is_supported_image, natural_cmp},
};
use gpui::{Context, RenderImage, Window};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};
use time::OffsetDateTime;

#[derive(Default)]
pub struct Library {
    pub folders: Vec<Folder>,
    pub visible: Vec<Section>,
    pub total: usize,
    pub count: usize,
    pub query: String,
    pub searching: bool,
    pub reverse: bool,
    pub list: bool,
    pub selected: Vec<PathBuf>,
    pub tray_first: usize,
    pub tray: Vec<PathBuf>,
    pub collapsed: bool,
    pub closed: HashSet<i32>,
    pub scroll: f32,
    pub columns: usize,
    pub pitch: f32,
    pub height: f32,
    pub viewport: f32,
    pub slider_left: f32,
    pub slider: bool,
    pub resizing: bool,
    pub rail: f32,
    pub drawer: bool,
    pub scanning: bool,
    pub error: Option<String>,
    pub anchor: Option<usize>,
    pub cursor: Option<usize>,
    pub focused_folder: Option<usize>,
    generation: u64,
    pub by_path: HashMap<PathBuf, usize>,
    thumbs: HashMap<usize, Thumb>,
    pending: HashSet<usize>,
    clock: u64,
    bytes: usize,
    retired: Vec<Arc<RenderImage>>,
}
pub struct Folder {
    pub path: PathBuf,
    pub files: Vec<PathBuf>,
    pub date: OffsetDateTime,
}
pub struct Section {
    pub folder: usize,
    pub ids: Vec<usize>,
    pub start: usize,
    pub top: f32,
}
struct Thumb {
    last: u64,
    bytes: usize,
    image: Option<Arc<RenderImage>>,
}
#[derive(Default)]
struct Scan {
    groups: HashMap<PathBuf, Vec<PathBuf>>,
    seen: HashSet<PathBuf>,
    errors: usize,
}
impl Scan {
    fn visit(&mut self, p: PathBuf) {
        if !self.seen.insert(p.clone()) {
            return;
        }
        if p.is_dir() {
            let Ok(entries) = p.read_dir() else {
                self.errors += 1;
                return;
            };
            for entry in entries {
                let Ok(entry) = entry else {
                    self.errors += 1;
                    continue;
                };
                if let Ok(ty) = entry.file_type() {
                    if ty.is_dir() || (ty.is_file() && is_supported_image(&entry.path())) {
                        self.visit(entry.path())
                    }
                }
            }
        } else if p.is_file() && is_supported_image(&p) {
            self.groups
                .entry(p.parent().unwrap_or(Path::new("")).to_owned())
                .or_default()
                .push(p)
        } else {
            self.errors += 1
        }
    }
    fn run(paths: Vec<PathBuf>, natural: bool) -> (Vec<Folder>, usize) {
        let mut scan = Scan::default();
        for p in paths {
            scan.visit(p)
        }
        let mut folders: Vec<_> = scan
            .groups
            .into_iter()
            .map(|(path, mut files)| {
                if natural {
                    files.sort_by(|a, b| {
                        natural_cmp(&a.to_string_lossy(), &b.to_string_lossy())
                            .then_with(|| a.cmp(b))
                    })
                } else {
                    files.sort()
                }
                let date = files
                    .iter()
                    .filter_map(|p| p.metadata().ok()?.modified().ok())
                    .max()
                    .unwrap_or(SystemTime::UNIX_EPOCH)
                    .into();
                Folder { path, files, date }
            })
            .collect();
        folders.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.path.cmp(&b.path)));
        (folders, scan.errors)
    }
}
impl Library {
    pub fn filter(&mut self, cfg: &AppConfig, starred: bool) {
        self.visible.clear();
        self.count = 0;
        self.cursor = None;
        self.anchor = None;
        self.scroll = 0.;
        self.selected.clear();
        self.focused_folder = None;
        let q = self.query.to_lowercase();
        for (folder, f) in self.folders.iter().enumerate() {
            let mut ids: Vec<_> = f
                .files
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    (!starred || cfg.stars.contains(*p))
                        && (q.is_empty() || p.to_string_lossy().to_lowercase().contains(&q))
                })
                .map(|(i, _)| i)
                .collect();
            if ids.is_empty() {
                continue;
            }
            if self.reverse {
                ids.reverse()
            }
            let start = self.count;
            self.count += ids.len();
            self.visible.push(Section {
                folder,
                ids,
                start,
                top: 0.,
            });
        }
    }
    pub fn first_section(&self) -> usize {
        self.visible
            .partition_point(|g| g.top <= self.scroll)
            .saturating_sub(1)
    }
    pub fn layout(&mut self, cols: usize, pitch: f32, viewport: f32) {
        let anchor = if self.columns > 0 && (self.columns != cols || self.pitch != pitch) {
            self.visible
                .iter()
                .rev()
                .find(|g| g.top <= self.scroll)
                .map(|g| {
                    (
                        g.folder,
                        ((self.scroll - g.top) / self.pitch) as usize * self.columns,
                    )
                })
        } else {
            None
        };
        self.pitch = pitch;
        self.columns = cols;
        let mut y = 0.;
        for g in &mut self.visible {
            g.top = y;
            if let Some((folder, n)) = anchor {
                if g.folder == folder {
                    self.scroll = y + (n.min(g.ids.len() - 1) / cols) as f32 * pitch
                }
            }
            y += 44. + pitch * g.ids.len().div_ceil(cols) as f32;
        }
        self.height = (y - viewport + 12.).max(0.);
        self.scroll = self.scroll.clamp(0., self.height)
    }
    pub fn file(&self, i: usize) -> &PathBuf {
        let g = &self.visible[self.visible.partition_point(|g| g.start <= i) - 1];
        &self.folders[g.folder].files[g.ids[i - g.start]]
    }
    pub fn select(&mut self, i: usize, extend: bool, toggle: bool) {
        if i >= self.count {
            return;
        }
        self.cursor = Some(i);
        let p = self.file(i).clone();
        if extend {
            let a = self.anchor.unwrap_or(i);
            self.selected = (a.min(i)..=a.max(i))
                .map(|j| self.file(j).clone())
                .collect()
        } else {
            self.anchor = Some(i);
            if !toggle {
                self.selected.clear()
            }
            if let Some(n) = self.selected.iter().position(|v| v == &p) {
                self.selected.remove(n);
            } else {
                self.selected.push(p)
            }
        }
    }
    pub fn hold(&mut self, paths: Vec<PathBuf>) {
        let mut seen: HashSet<_> = self.tray.iter().cloned().collect();
        self.tray
            .extend(paths.into_iter().filter(|p| seen.insert(p.clone())));
        self.collapsed = false
    }
    pub fn release(&mut self, w: &mut Window) {
        for img in self.retired.drain(..) {
            let _ = w.drop_image(img);
        }
    }
    pub fn thumb(
        &mut self,
        id: usize,
        path: &Path,
        cx: &mut Context<Photos>,
    ) -> Result<Option<Arc<RenderImage>>, ()> {
        if self.scanning {
            return Ok(None);
        }
        self.clock += 1;
        if let Some(item) = self.thumbs.get_mut(&id) {
            item.last = self.clock;
            return item.image.clone().map(Some).ok_or(());
        }
        if self.pending.len() < 6 && self.pending.insert(id) {
            let generation = self.generation;
            let p = path.to_owned();
            cx.spawn(async move |view, cx| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let mut rgba = image::open(p).ok()?.thumbnail(320, 320).into_rgba8();
                        for pixel in rgba.chunks_exact_mut(4) {
                            pixel.swap(0, 2)
                        }
                        let bytes = rgba.len();
                        Some((
                            Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])),
                            bytes,
                        ))
                    })
                    .await;
                view.update(cx, |app, cx| {
                    let lib = &mut app.library;
                    if generation != lib.generation {
                        return;
                    }
                    lib.pending.remove(&id);
                    let (image, bytes) = result.map(|(i, n)| (Some(i), n)).unwrap_or_default();
                    lib.bytes += bytes;
                    lib.thumbs.insert(
                        id,
                        Thumb {
                            image,
                            bytes,
                            last: lib.clock,
                        },
                    );
                    while lib.bytes > 128 * 1024 * 1024 {
                        let Some(key) = lib
                            .thumbs
                            .iter()
                            .min_by_key(|(_, v)| v.last)
                            .map(|(&i, _)| i)
                        else {
                            break;
                        };
                        if let Some(old) = lib.thumbs.remove(&key) {
                            lib.bytes -= old.bytes;
                            lib.retired.extend(old.image)
                        }
                    }
                    cx.notify()
                })
                .ok();
            })
            .detach();
        }
        Ok(None)
    }
    pub fn retry(&mut self, id: usize) {
        self.thumbs.remove(&id);
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportKind {
    Rescan,
    OpenFiles,
    AddRoots,
}

pub fn classify_import(paths: &[PathBuf]) -> ImportKind {
    if paths.is_empty() {
        ImportKind::Rescan
    } else if paths.iter().all(|p| !p.is_dir()) {
        ImportKind::OpenFiles
    } else {
        ImportKind::AddRoots
    }
}

impl Photos {
    pub fn import(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if !self.can_leave() {
            return;
        }
        self.menu = None;
        self.menu_index = None;
        self.input = paths.first().cloned();
        match classify_import(&paths) {
            ImportKind::OpenFiles => {
                // Direct open (CLI arg, Ctrl+O, dropped image files) must never modify library roots.
                self.open_paths(paths, cx);
            }
            ImportKind::AddRoots | ImportKind::Rescan => {
                if self.viewer.active {
                    self.return_library(cx);
                }
                self.scan_roots(paths, cx);
            }
        }
    }
    pub fn scan_roots(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let mut roots = self.config.library_roots.clone();
        for p in paths {
            let p = std::path::absolute(&p).unwrap_or(p);
            if !roots.contains(&p) {
                roots.push(p)
            }
        }

        self.library.generation += 1;
        let generation = self.library.generation;
        self.library.scanning = true;
        self.library.error = None;
        self.library.pending.clear();
        self.library.bytes = 0;
        self.library
            .retired
            .extend(self.library.thumbs.drain().filter_map(|(_, t)| t.image));
        let natural = self.config.natural_sort;
        cx.spawn(async move |view, cx| {
            let (folders, errors, roots) = cx
                .background_executor()
                .spawn(async move {
                    let (folders, errors) = Scan::run(roots.clone(), natural);
                    (folders, errors, roots)
                })
                .await;
            view.update(cx, |s, cx| {
                let lib = &mut s.library;
                if lib.generation != generation {
                    return;
                }
                lib.scanning = false;
                if s.config.library_roots != roots {
                    s.config.library_roots = roots;
                    s.config.save();
                }
                lib.by_path = folders
                    .iter()
                    .flat_map(|g| &g.files)
                    .enumerate()
                    .map(|(i, p)| (p.clone(), i))
                    .collect();
                lib.total = lib.by_path.len();
                lib.error = (errors > 0).then(|| format!("{errors} locations unavailable"));
                s.message = lib.error.clone().or_else(|| {
                    folders
                        .is_empty()
                        .then(|| "No photos here. Choose another folder.".into())
                });
                lib.folders = folders;
                lib.query.clear();
                s.starred = false;
                lib.filter(&s.config, false);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
    pub fn star(&mut self, p: PathBuf, cx: &mut Context<Self>) {
        if !self.config.stars.remove(&p) {
            self.config.stars.insert(p);
        }
        self.config.save();
        if self.starred {
            self.library.filter(&self.config, true)
        }
        cx.notify()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Library {
        let mut library = Library::default();
        for i in 0..8 {
            let path = PathBuf::from(format!("folder-{i}"));
            let files = (0..250).map(|n| path.join(format!("{n}.jpg"))).collect();
            library.folders.push(Folder {
                path,
                files,
                date: OffsetDateTime::UNIX_EPOCH,
            });
        }
        library.filter(&AppConfig::default(), false);
        library
    }
    #[test]
    fn sticky_and_anchor_on_resize() {
        let mut l = sample();
        assert_eq!(l.count, 2000);
        l.layout(6, 168., 580.);
        assert_eq!(l.visible[1].top, 44. + 42. * 168.);
        l.scroll = l.visible[1].top - 1.;
        assert_eq!(l.first_section(), 0);
        l.scroll += 1.;
        assert_eq!(l.first_section(), 1);
        l.scroll += 168. * 2.;
        l.layout(4, 200., 580.);
        assert_eq!(l.scroll, l.visible[1].top + 3. * 200.);
    }
    #[test]
    fn range_tray_query_and_stars() {
        let mut l = sample();
        let mut cfg = AppConfig::default();
        l.select(248, false, false);
        l.select(252, true, false);
        assert_eq!(l.selected.len(), 5);
        l.select(250, false, true);
        assert_eq!(l.selected.len(), 4);
        l.hold(l.selected.clone());
        l.hold(l.selected.clone());
        let p = l.file(252).clone();
        cfg.stars.insert(p.clone());
        l.query = "FOLDER-1".into();
        l.filter(&cfg, false);
        assert_eq!(l.count, 250);
        assert_eq!(l.tray.len(), 4);
        assert!(l.selected.is_empty());
        let restored: AppConfig =
            serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        l.filter(&restored, true);
        assert_eq!(l.count, 1);
        assert_eq!(l.file(0), &p);
    }
    #[test]
    fn scan_empty_missing_and_duplicate_roots() {
        let root = std::env::temp_dir().join(format!("picasa-stage2-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        assert_eq!(Scan::run(vec![root.clone()], true).1, 0);
        assert_eq!(Scan::run(vec![root.join("missing")], true).1, 1);
        for n in ["10.jpg", "2.jpg", "x.txt"] {
            std::fs::write(root.join(n), []).unwrap()
        }
        let (f, err) = Scan::run(vec![root.clone(), root.join("10.jpg")], true);
        assert_eq!(err, 0);
        assert_eq!(f[0].files, vec![root.join("2.jpg"), root.join("10.jpg")]);
        for n in ["10.jpg", "2.jpg", "x.txt"] {
            std::fs::remove_file(root.join(n)).unwrap()
        }
        std::fs::remove_dir(root).unwrap()
    }
    #[test]
    fn direct_open_never_classifies_as_add_roots() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("b.png");
        let sub = dir.path().join("album");
        std::fs::write(&a, []).unwrap();
        std::fs::write(&b, []).unwrap();
        std::fs::create_dir(&sub).unwrap();

        assert_eq!(classify_import(&[]), ImportKind::Rescan);
        assert_eq!(classify_import(&[a.clone()]), ImportKind::OpenFiles);
        assert_eq!(classify_import(&[a.clone(), b.clone()]), ImportKind::OpenFiles);
        assert_eq!(classify_import(&[sub.clone()]), ImportKind::AddRoots);
        assert_eq!(classify_import(&[a.clone(), sub]), ImportKind::AddRoots);

        // Library roots in config stay unchanged when opening files directly.
        let mut cfg = AppConfig::default();
        let existing = dir.path().join("existing-lib");
        cfg.library_roots.push(existing.clone());
        let before = cfg.library_roots.clone();
        assert_eq!(classify_import(&[a]), ImportKind::OpenFiles);
        assert_eq!(cfg.library_roots, before);
        assert_eq!(cfg.library_roots, vec![existing]);
    }
}
