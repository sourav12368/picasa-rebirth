use gpui::{rgb, rgba, Rgba};

#[derive(Clone, Copy)]
pub struct Theme {
    pub content: Rgba,
    pub sidebar: Rgba,
    pub raised: Rgba,
    pub label: Rgba,
    pub secondary: Rgba,
    pub separator: Rgba,
    pub hover: Rgba,
    pub tint: Rgba,
    pub accent_text: Rgba,
}

impl Theme {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                content: rgb(0x212121),
                sidebar: rgb(0x1a1a1a),
                raised: rgb(0x303030),
                label: rgb(0xf5f5f5),
                secondary: rgb(0xbdbdbd),
                separator: rgba(0xffffff1f),
                hover: rgba(0xffffff14),
                tint: rgba(0x64b5f633),
                accent_text: rgb(0x90caf9),
            }
        } else {
            Self {
                content: rgb(0xfafafa),
                sidebar: rgb(0xeeeeee),
                raised: rgb(0xffffff),
                label: rgb(0x212121),
                secondary: rgb(0x616161),
                separator: rgba(0x0000001f),
                hover: rgba(0x0000000d),
                tint: rgba(0x1976d229),
                accent_text: rgb(0x1565c0),
            }
        }
    }
    pub fn star() -> Rgba {
        rgb(0xffb300)
    }
    pub fn accent() -> Rgba {
        rgb(0x1976d2)
    }
    pub fn accent_hover() -> Rgba {
        rgb(0x1565c0)
    }
    pub fn on_accent() -> Rgba {
        rgb(0xffffff)
    }
    pub fn close_hover() -> Rgba {
        rgb(0xe81123)
    }
    pub fn font() -> &'static str {
        if cfg!(windows) {
            "Segoe UI"
        } else if cfg!(target_os = "macos") {
            ".SystemUIFont"
        } else {
            "Ubuntu"
        }
    }
}
