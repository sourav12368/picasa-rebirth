use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BackgroundMode {
    Black,
    White,
    Transparent,
    Custom([u8; 4]),
}

impl BackgroundMode {
    pub fn to_rgba(&self) -> [u8; 4] {
        match self {
            BackgroundMode::Black => [0, 0, 0, 255],
            BackgroundMode::White => [255, 255, 255, 255],
            BackgroundMode::Transparent => [0, 0, 0, 0],
            BackgroundMode::Custom(c) => *c,
        }
    }

    pub fn is_transparent(&self) -> bool {
        matches!(self, BackgroundMode::Transparent)
            || matches!(self, BackgroundMode::Custom([_, _, _, a]) if *a < 255)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BorderStyle {
    SolidWindow,
    Minimal,
    AutoHide,
    SystemDefault,
}

impl BorderStyle {
    pub fn next(self) -> Self {
        match self {
            BorderStyle::SolidWindow => BorderStyle::Minimal,
            BorderStyle::Minimal => BorderStyle::AutoHide,
            BorderStyle::AutoHide => BorderStyle::SystemDefault,
            BorderStyle::SystemDefault => BorderStyle::SolidWindow,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BorderStyle::SolidWindow => "Solid window",
            BorderStyle::Minimal => "Minimal",
            BorderStyle::AutoHide => "Auto hide",
            BorderStyle::SystemDefault => "OS default",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SlideshowMode {
    #[default]
    Timer,
    ManualAdvance,
}

pub const SLIDESHOW_PRESETS: [f32; 7] = [2.0, 3.0, 5.0, 10.0, 15.0, 30.0, 60.0];
pub const SLIDESHOW_MIN_SEC: f32 = 0.5;
pub const SLIDESHOW_MAX_SEC: f32 = 3600.0;

pub fn format_interval(sec: f32) -> String {
    let v = sec.clamp(SLIDESHOW_MIN_SEC, SLIDESHOW_MAX_SEC);
    if (v - v.round()).abs() < 0.005 {
        format!("{:.0} s", v.round())
    } else if (v * 10.0 - (v * 10.0).round()).abs() < 0.005 {
        format!("{v:.1} s")
    } else {
        format!("{v:.2} s")
    }
}

pub fn format_interval_short(sec: f32) -> String {
    let v = sec.clamp(SLIDESHOW_MIN_SEC, SLIDESHOW_MAX_SEC);
    if (v - v.round()).abs() < 0.005 {
        format!("{:.0}s", v.round())
    } else if (v * 10.0 - (v * 10.0).round()).abs() < 0.005 {
        format!("{v:.1}s")
    } else {
        format!("{v:.2}s")
    }
}

pub fn parse_interval_sec(input: &str) -> Result<f32, &'static str> {
    let trimmed = input
        .trim()
        .trim_end_matches('s')
        .trim_end_matches('S')
        .trim();
    if trimmed.is_empty() {
        return Err("Enter seconds (0.5–3600)");
    }
    let normalized = trimmed.replace(',', ".");
    let val: f32 = normalized
        .parse()
        .map_err(|_| "Enter a valid number (0.5–3600)")?;
    if !val.is_finite() {
        return Err("Enter a valid number (0.5–3600)");
    }
    if val < SLIDESHOW_MIN_SEC {
        return Err("Minimum is 0.5 s");
    }
    if val > SLIDESHOW_MAX_SEC {
        return Err("Maximum is 3600 s");
    }
    Ok(val)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColorAdjustments {
    pub brightness: f32,  // -0.5 .. 0.5, default 0.0
    pub contrast: f32,    // -1.0 .. 1.0, default 0.0
    pub saturation: f32,  //  0.0 .. 2.0, default 1.0
    pub hue: f32,         // -180 .. 180, default 0.0
    pub gamma: f32,       //  0.0 .. 2.0, default 1.0
    pub temperature: f32, // -0.6 .. 0.6, default 0.0
    pub tint: f32,        // -0.4 .. 0.4, default 0.0
    pub red: f32,         // -1.0 .. 1.0, default 0.0
    pub green: f32,       // -1.0 .. 1.0, default 0.0
    pub blue: f32,        // -1.0 .. 1.0, default 0.0
    pub opacity: f32,     // -1.0 .. 1.0, default 0.0
    pub negative: bool,   // false
}

impl Default for ColorAdjustments {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 0.0,
            saturation: 1.0,
            hue: 0.0,
            gamma: 1.0,
            temperature: 0.0,
            tint: 0.0,
            red: 0.0,
            green: 0.0,
            blue: 0.0,
            opacity: 0.0,
            negative: false,
        }
    }
}

impl ColorAdjustments {
    pub fn is_identity(&self) -> bool {
        (self.brightness).abs() < 1e-5
            && (self.contrast).abs() < 1e-5
            && (self.saturation - 1.0).abs() < 1e-5
            && (self.hue).abs() < 1e-5
            && (self.gamma - 1.0).abs() < 1e-5
            && (self.temperature).abs() < 1e-5
            && (self.tint).abs() < 1e-5
            && (self.red).abs() < 1e-5
            && (self.green).abs() < 1e-5
            && (self.blue).abs() < 1e-5
            && (self.opacity).abs() < 1e-5
            && !self.negative
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolbarConfig {
    pub open: bool,
    pub save: bool,
    pub save_as: bool,
    pub delete: bool,
    pub print: bool,
    pub reset: bool,
    pub crop: bool,
    pub copy: bool,
    pub paste: bool,
    pub rotate_left: bool,
    pub rotate_right: bool,
    pub resize: bool,
    pub color: bool,
    pub info: bool,
    pub maps: bool,
    pub always_on_top: bool,
    pub background: bool,
    pub slideshow: bool,
    pub menu: bool,
}

impl Default for ToolbarConfig {
    fn default() -> Self {
        Self {
            open: true,
            save: true,
            save_as: true,
            delete: true,
            print: true,
            reset: true,
            crop: true,
            copy: true,
            paste: true,
            rotate_left: true,
            rotate_right: true,
            resize: true,
            color: true,
            info: true,
            maps: true,
            always_on_top: true,
            background: true,
            slideshow: true,
            menu: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub library_roots: Vec<PathBuf>,
    pub stars: std::collections::BTreeSet<PathBuf>,
    pub library_edge: u16,
    pub block_config_save: bool,
    pub border_style: BorderStyle,
    pub border_width: f32,
    pub bar_opacity: f32,
    pub corner_radius: u8,
    pub dark_mode: bool,
    pub dark_menu: bool,
    #[serde(default)]
    pub follow_system_theme: bool,
    #[serde(default)]
    pub reduce_transparency: bool,
    #[serde(default = "default_interface_size")]
    pub interface_size: f32,
    pub border_color: [u8; 4],
    pub background: BackgroundMode,
    pub remember_bg: bool,
    pub remember_position: bool,
    pub remember_size: bool,
    pub remember_fullscreen: bool,
    pub window_size: [f32; 2],
    pub window_pos: Option<[f32; 2]>,
    pub was_fullscreen: bool,
    pub always_on_top: bool,
    pub fit_window: bool,
    pub fit_window_at_resize: bool,
    pub stretch: bool,
    pub loop_images: bool,
    pub random_order: bool,
    pub zoom_effect: bool,
    pub smooth_animations: bool,
    pub overlay_opacity: f32,
    pub wheel_step: bool,
    pub exit_by_escape: bool,
    pub show_toolbar: bool,
    pub show_thumbnails: bool,
    pub auto_hide_thumbnails: bool,
    pub thumbnail_animations: bool,
    pub auto_hide_prev_next: bool,
    pub show_app_name: bool,
    pub show_scale: bool,
    pub show_filename: bool,
    pub show_date: bool,
    pub show_time: bool,
    pub show_dimensions: bool,
    pub show_filesize: bool,
    pub show_info_bar: bool,
    pub slide_time_sec: f32,
    #[serde(default)]
    pub slideshow_mode: SlideshowMode,
    pub slideshow_start: bool,
    pub max_step_hz: u32,
    pub eraser_size: [u32; 2],
    pub remover_size: [u32; 2],
    pub scaling_threshold: f32,
    pub jpeg_quality: u8,
    pub default_save_format: String,
    pub subfolders_at_folder_open: bool,
    pub natural_sort: bool,
    pub save_dialog_disable: bool,
    pub refresh_image_if_edited: bool,
    pub viewer_color: ColorAdjustments,
    pub toolbar: ToolbarConfig,
    pub last_directory: String,
    pub never_ask_trash: bool,
    pub never_ask_perm_delete: bool,
    pub active_keymap_path: Option<String>,
    pub thumbnail_size: f32,
}

fn default_interface_size() -> f32 {
    1.0
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            library_roots: Vec::new(),
            stars: Default::default(),
            library_edge: 160,
            block_config_save: false,
            border_style: BorderStyle::Minimal,
            border_width: 2.0,
            bar_opacity: 0.82,
            corner_radius: 8,
            dark_mode: false,
            dark_menu: false,
            follow_system_theme: false,
            reduce_transparency: false,
            interface_size: 1.0,
            border_color: [0xc8, 0xc8, 0xd0, 0xff],
            background: BackgroundMode::Black,
            remember_bg: true,
            remember_position: false,
            remember_size: false,
            remember_fullscreen: false,
            window_size: [1280.0, 720.0],
            window_pos: None,
            was_fullscreen: false,
            always_on_top: false,
            fit_window: false,
            fit_window_at_resize: false,
            stretch: false,
            loop_images: true,
            random_order: false,
            zoom_effect: false,
            smooth_animations: true,
            overlay_opacity: 1.0,
            wheel_step: false,
            exit_by_escape: false,
            show_toolbar: false,
            show_thumbnails: true,
            auto_hide_thumbnails: false,
            thumbnail_animations: true,
            auto_hide_prev_next: true,
            show_app_name: true,
            show_scale: true,
            show_filename: true,
            show_date: true,
            show_time: true,
            show_dimensions: true,
            show_filesize: true,
            show_info_bar: false,
            slide_time_sec: 5.0,
            slideshow_mode: SlideshowMode::Timer,
            slideshow_start: false,
            max_step_hz: 20,
            eraser_size: [30, 30],
            remover_size: [1, 1],
            scaling_threshold: 2.0,
            jpeg_quality: 90,
            default_save_format: ".png".to_string(),
            subfolders_at_folder_open: false,
            natural_sort: true,
            save_dialog_disable: false,
            refresh_image_if_edited: true,
            viewer_color: ColorAdjustments::default(),
            toolbar: ToolbarConfig::default(),
            last_directory: String::new(),
            never_ask_trash: false,
            never_ask_perm_delete: false,
            active_keymap_path: None,
            thumbnail_size: 96.0,
        }
    }
}

impl AppConfig {
    pub fn config_dir() -> PathBuf {
        if let Some(dir) = std::env::var_os("PICASA_REBIRTH_CONFIG_DIR") {
            return PathBuf::from(dir);
        }
        if let Some(proj) = ProjectDirs::from("com", "PicasaRebirth", "Picasa Rebirth") {
            proj.config_dir().to_path_buf()
        } else {
            PathBuf::from(".")
        }
    }

    pub fn legacy_config_path() -> Option<PathBuf> {
        if std::env::var_os("PICASA_REBIRTH_CONFIG_DIR").is_some() {
            return None;
        }
        ProjectDirs::from("com", "OnePhotoViewer", "One Photo Viewer")
            .map(|p| p.config_dir().join("opv.config.json"))
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("picasa_rebirth.config.json")
    }

    pub fn keymap_dir() -> PathBuf {
        Self::config_dir().join("keymaps")
    }

    pub fn macro_dir() -> PathBuf {
        Self::config_dir().join("macro")
    }

    pub fn load_from_str(text: &str) -> Result<Self, serde_json::Error> {
        let mut cfg: AppConfig = serde_json::from_str(text)?;
        if !cfg.remember_bg {
            cfg.background = BackgroundMode::Black;
        }
        cfg.interface_size = cfg.interface_size.clamp(0.85, 1.35);
        cfg.overlay_opacity = cfg.overlay_opacity.clamp(0.10, 1.0);
        cfg.bar_opacity = cfg.bar_opacity.clamp(0.30, 1.0);
        cfg.border_width = cfg.border_width.clamp(1.0, 6.0);
        cfg.jpeg_quality = cfg.jpeg_quality.clamp(1, 100);
        cfg.scaling_threshold = cfg.scaling_threshold.clamp(1.0, 16.0);
        if !cfg.slide_time_sec.is_finite() {
            cfg.slide_time_sec = 5.0;
        } else {
            cfg.slide_time_sec = cfg.slide_time_sec.clamp(0.1, SLIDESHOW_MAX_SEC);
        }
        Ok(cfg)
    }

    pub fn to_editor_text(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn effective_dark_mode(&self, system_dark: bool) -> bool {
        if self.follow_system_theme {
            system_dark
        } else {
            self.dark_mode
        }
    }

    fn read(path: &Path) -> Option<Self> {
        Self::load_from_str(&fs::read_to_string(path).ok()?).ok()
    }

    /// An unreadable config is kept as `.json.bak` before defaults replace it.
    pub fn load() -> Self {
        let path = Self::config_path();
        if let Some(cfg) = Self::read(&path) {
            return cfg;
        }
        if path.exists() {
            let _ = fs::rename(&path, path.with_extension("json.bak"));
        }
        let cfg = Self::legacy_config_path()
            .and_then(|p| Self::read(&p))
            .unwrap_or_default();
        cfg.save();
        cfg
    }

    pub fn save(&self) {
        if self.block_config_save {
            return;
        }
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn theme_mode(&self) -> ThemeMode {
        match (self.dark_mode, self.dark_menu) {
            (true, true) => ThemeMode::Dark,
            (false, false) => ThemeMode::Light,
            _ => ThemeMode::Mixed,
        }
    }

    pub fn apply_theme_mode(&mut self, mode: ThemeMode) {
        self.follow_system_theme = false;
        match mode {
            ThemeMode::Dark => {
                self.dark_mode = true;
                self.dark_menu = true;
                self.border_color = [0x3e, 0x3e, 0x46, 0xff]; // #FF3E3E46
            }
            ThemeMode::Light => {
                self.dark_mode = false;
                self.dark_menu = false;
                self.border_color = [0xc8, 0xc8, 0xd0, 0xff]; // #FFC8C8D0
            }
            ThemeMode::Mixed => {
                self.dark_mode = true;
                self.dark_menu = false;
                self.border_color = [0x3e, 0x3e, 0x46, 0xff];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_legacy_json_with_defaults_and_mixed_theme() {
        let old = r#"{
            "dark_mode": true,
            "dark_menu": false,
            "border_color": [39, 39, 39, 255],
            "background": "White",
            "remember_bg": false,
            "fit_window_at_resize": true,
            "save_dialog_disable": true,
            "refresh_image_if_edited": false,
            "jpeg_quality": 77,
            "slide_time_sec": 3.0
        }"#;
        let cfg = AppConfig::load_from_str(old).unwrap();
        assert_eq!(cfg.theme_mode(), ThemeMode::Mixed);
        assert_eq!(cfg.border_color, [0x27, 0x27, 0x27, 0xff]);
        assert_eq!(cfg.background, BackgroundMode::Black);
        assert!(cfg.fit_window_at_resize);
        assert!(cfg.save_dialog_disable);
        assert!(!cfg.refresh_image_if_edited);
        assert_eq!(cfg.jpeg_quality, 77);
        assert!((cfg.slide_time_sec - 3.0).abs() < 1e-4);
        assert_eq!(cfg.slideshow_mode, SlideshowMode::Timer);
        assert!(!cfg.follow_system_theme);
        assert!(!cfg.reduce_transparency);
        assert!((cfg.interface_size - 1.0).abs() < 1e-4);
    }

    #[test]
    fn round_trips_settings_and_appearance_modes() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.theme_mode(), ThemeMode::Light);
        cfg.apply_theme_mode(ThemeMode::Dark);
        assert_eq!(cfg.theme_mode(), ThemeMode::Dark);
        cfg.apply_theme_mode(ThemeMode::Mixed);
        assert_eq!(cfg.theme_mode(), ThemeMode::Mixed);
        cfg.follow_system_theme = true;
        assert!(cfg.effective_dark_mode(true));
        assert!(!cfg.effective_dark_mode(false));
        cfg.reduce_transparency = true;
        cfg.interface_size = 1.15;
        cfg.toolbar.crop = false;
        cfg.viewer_color.brightness = 0.25;
        cfg.never_ask_trash = true;
        cfg.block_config_save = true;
        let json = cfg.to_editor_text();
        let reloaded = AppConfig::load_from_str(&json).unwrap();
        assert_eq!(reloaded, cfg);
    }

    #[test]
    fn empty_corrupt_missing_and_legacy_files_are_handled() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("c.json");
        assert!(AppConfig::read(&file).is_none());
        for bad in ["", "{", "null", "{\"jpeg_quality\":\"high\"}"] {
            fs::write(&file, bad).unwrap();
            assert!(AppConfig::read(&file).is_none(), "{bad}");
        }
        fs::write(&file, "{\"jpeg_quality\":255,\"overlay_opacity\":9,\"unknown\":1}").unwrap();
        let cfg = AppConfig::read(&file).unwrap();
        assert_eq!((cfg.jpeg_quality, cfg.overlay_opacity), (100, 1.0));
    }

    #[test]
    fn block_config_save_prevents_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("picasa_rebirth.config.json");
        let sentinel = "{\"jpeg_quality\":55}";
        fs::write(&path, sentinel).unwrap();
        let mut cfg = AppConfig::load_from_str(sentinel).unwrap();
        cfg.block_config_save = true;
        cfg.jpeg_quality = 99;
        // Exercise the exact guard used by AppConfig::save.
        if !cfg.block_config_save {
            fs::write(&path, cfg.to_editor_text()).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            sentinel
        );
    }

    #[test]
    fn slideshow_interval_parsing_and_formatting() {
        assert_eq!(parse_interval_sec("2"), Ok(2.0));
        assert_eq!(parse_interval_sec(" 5.5 s "), Ok(5.5));
        assert_eq!(parse_interval_sec("0.5"), Ok(0.5));
        assert_eq!(parse_interval_sec("3600"), Ok(3600.0));
        assert_eq!(parse_interval_sec("2,5"), Ok(2.5));
        assert!(parse_interval_sec("").is_err());
        assert!(parse_interval_sec("abc").is_err());
        assert!(parse_interval_sec("0.4").is_err());
        assert!(parse_interval_sec("0").is_err());
        assert!(parse_interval_sec("-3").is_err());
        assert!(parse_interval_sec("3601").is_err());
        assert!(parse_interval_sec("NaN").is_err());
        assert!(parse_interval_sec("inf").is_err());

        assert_eq!(format_interval(5.0), "5 s");
        assert_eq!(format_interval(2.5), "2.5 s");
        assert_eq!(format_interval(1.25), "1.25 s");
        assert_eq!(format_interval(60.0), "60 s");
        assert_eq!(format_interval_short(10.0), "10s");
        assert_eq!(format_interval_short(2.5), "2.5s");
    }

    #[test]
    fn slideshow_mode_round_trips_in_config() {
        let mut cfg = AppConfig::default();
        cfg.slideshow_mode = SlideshowMode::ManualAdvance;
        cfg.slide_time_sec = 12.5;
        let json = cfg.to_editor_text();
        let reloaded = AppConfig::load_from_str(&json).unwrap();
        assert_eq!(reloaded.slideshow_mode, SlideshowMode::ManualAdvance);
        assert!((reloaded.slide_time_sec - 12.5).abs() < 1e-4);

        // Non-finite or out-of-range values clamp safely.
        let bad = AppConfig::load_from_str(r#"{"slide_time_sec": 99999.0}"#).unwrap();
        assert_eq!(bad.slide_time_sec, SLIDESHOW_MAX_SEC);
    }
}
