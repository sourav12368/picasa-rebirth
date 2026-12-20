use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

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

    #[allow(dead_code)]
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
            show_thumbnails: false,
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

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&text) {
                if !cfg.remember_bg {
                    cfg.background = BackgroundMode::Black;
                }
                return cfg;
            }
        }
        if let Some(legacy) = Self::legacy_config_path() {
            if let Ok(text) = fs::read_to_string(&legacy) {
                if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&text) {
                    if !cfg.remember_bg {
                        cfg.background = BackgroundMode::Black;
                    }
                    cfg.save();
                    return cfg;
                }
            }
        }
        let cfg = Self::default();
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
