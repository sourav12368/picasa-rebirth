use crate::config::{AppConfig, ThemeMode};
use gpui::{actions, Context, FocusHandle, KeyBinding, Window};
use std::path::PathBuf;

actions!(library, [Open, AddFolder, Help, Notes, CloseMenu, OpenSettings]);

pub fn bindings() -> [KeyBinding; 6] {
    let open = if cfg!(target_os = "macos") {
        "cmd-o"
    } else {
        "ctrl-o"
    };
    let folder = if cfg!(target_os = "macos") {
        "cmd-shift-o"
    } else {
        "ctrl-shift-o"
    };
    let prefs = if cfg!(target_os = "macos") {
        "cmd-,"
    } else {
        "ctrl-,"
    };
    [
        KeyBinding::new(open, Open, None),
        KeyBinding::new(folder, AddFolder, None),
        KeyBinding::new(prefs, OpenSettings, None),
        KeyBinding::new("f1", Help, None),
        KeyBinding::new("ctrl-f1", Notes, None),
        KeyBinding::new("escape", CloseMenu, None),
    ]
}

#[derive(PartialEq, Clone, Copy)]
pub enum Menu {
    More,
    Help,
    Notes,
}

pub struct Photos {
    pub overlay: crate::overlay::Overlay,
    pub tools: crate::files::Tools,
    pub edit: crate::edit::Editor,
    pub viewer: crate::viewer::Viewer,
    pub keymap: crate::keymap::KeyRemap,
    pub macros: crate::macro_script::MacroRunnerState,
    pub settings: crate::ui::settings::SettingsState,
    pub screenshot: bool,
    pub config: AppConfig,
    pub dialog_focus: FocusHandle,
    pub focus: FocusHandle,
    pub input: Option<PathBuf>,
    pub library: crate::library::Library,
    pub sidebar: bool,
    pub starred: bool,
    pub menu: Option<Menu>,
    pub menu_pos: Option<gpui::Point<gpui::Pixels>>,
    pub menu_index: Option<usize>,
    pub submenu_open: Option<usize>,
    pub submenu_index: Option<usize>,
    pub message: Option<String>,
}

impl Photos {
    pub fn new(
        config: AppConfig,
        input: Option<PathBuf>,
        screenshot: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            weak.upgrade().is_none_or(|app| app.read(cx).can_leave())
        });
        window.focus(&focus, cx);
        if !screenshot {
            cx.observe_window_bounds(window, |s, w, cx| s.remember_window(w, cx))
                .detach();
            cx.observe_window_activation(window, |s, _, cx| {
                s.overlay.promote = 4;
                cx.notify()
            })
            .detach();
        }
        let mut app = Self {
            overlay: crate::overlay::Overlay::new(&config),
            tools: Default::default(),
            dialog_focus: cx.focus_handle(),
            edit: crate::edit::Editor::new(),
            library: Default::default(),
            viewer: Default::default(),
            screenshot,
            keymap: config
                .active_keymap_path
                .as_deref()
                .and_then(|p| crate::keymap::KeyRemap::load_file(p.as_ref()))
                .unwrap_or_default(),
            macros: Default::default(),
            settings: Default::default(),
            config,
            focus,
            input,
            sidebar: true,
            starred: false,
            menu: None,
            menu_pos: None,
            menu_index: None,
            submenu_open: None,
            submenu_index: None,
            message: None,
        };
        app.apply_screenshot_overlay_env();
        app.apply_screenshot_settings_env();
        app.import(app.input.clone().into_iter().collect(), cx);
        app
    }

    pub fn close_lib_menu(&mut self) {
        self.menu = None;
        self.menu_index = None;
        self.submenu_open = None;
        self.submenu_index = None;
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let next = if self.config.dark_mode {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        self.config.apply_theme_mode(next);
        self.config.save();
        self.menu = None;
        cx.notify();
    }

    pub fn choose(&mut self, folder: bool, cx: &mut Context<Self>) {
        self.menu = None;
        let mut picker = rfd::AsyncFileDialog::new().set_title(if folder {
            "Add folders"
        } else {
            "Open photos"
        });
        if !self.config.last_directory.is_empty() {
            picker = picker.set_directory(&self.config.last_directory)
        }
        cx.spawn(async move |this, cx| {
            let _pause = crate::platform::ModalElevationGuard::pause();
            let result = if folder {
                picker.pick_folders().await
            } else {
                picker
                    .add_filter("Images", crate::image_ops::STANDARD_EXTS)
                    .add_filter("All files", &["*"])
                    .pick_files()
                    .await
            };
            if let Some(files) = result {
                this.update(cx, |s, cx| {
                    let paths: Vec<_> = files.into_iter().map(|p| p.path().to_path_buf()).collect();
                    if let Some(dir) = paths.first().and_then(|p| p.parent()) {
                        s.config.last_directory = dir.to_string_lossy().into();
                        s.config.save()
                    }
                    if !paths.is_empty() {
                        s.import(paths, cx)
                    }
                })
                .ok();
            }
        })
        .detach();
        cx.notify();
    }
}
