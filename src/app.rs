use crate::config::{AppConfig, ThemeMode};
use gpui::{actions, Context, FocusHandle, KeyBinding, PathPromptOptions, Window};
use std::path::PathBuf;

actions!(library, [Open, AddFolder, Help, Notes, CloseMenu]);

pub fn bindings() -> [KeyBinding; 5] {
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
    [
        KeyBinding::new(open, Open, None),
        KeyBinding::new(folder, AddFolder, None),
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
    pub edit: crate::edit::Editor,
    pub viewer: crate::viewer::Viewer,
    pub keymap: crate::keymap::KeyRemap,
    pub screenshot: bool,
    pub config: AppConfig,
    pub focus: FocusHandle,
    pub input: Option<PathBuf>,
    pub library: crate::library::Library,
    pub sidebar: bool,
    pub starred: bool,
    pub menu: Option<Menu>,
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
        window.focus(&focus, cx);
        let mut app = Self {
            edit: crate::edit::Editor::new(),
            library: Default::default(),
            viewer: Default::default(),
            screenshot,
            keymap: config
                .active_keymap_path
                .as_deref()
                .and_then(|p| crate::keymap::KeyRemap::load_file(p.as_ref()))
                .unwrap_or_default(),
            config,
            focus,
            input,
            sidebar: true,
            starred: false,
            menu: None,
            message: None,
        };
        app.import(app.input.clone().into_iter().collect(), cx);
        app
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
        cx.notify();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: true,
            prompt: Some(if folder { "Add Folder" } else { "Open Image" }.into()),
        });
        cx.spawn(async move |this, cx| {
            let result = rx.await;
            this.update(cx, |s, cx| {
                match result {
                    Ok(Ok(Some(paths))) => {
                        s.import(paths, cx);
                    }
                    Ok(Ok(None)) => return,
                    _ => {
                        s.message = Some(
                            "Could not open the file picker. Try dropping a folder here.".into(),
                        )
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
