pub mod controls;
mod dialogs;
mod edit;
mod library;
pub mod settings;
mod theme;
mod viewer;

use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub struct Assets;
macro_rules! icons {
    ($($name:literal),*) => {
        const ICONS:&[(&str,&[u8])]=&[$(($name,include_bytes!(concat!("../../assets/phosphor/",$name,".svg")))),*];
    };
}

icons!(
    "sidebar-simple",
    "images-fill",
    "images",
    "star",
    "star-fill",
    "image",
    "folder-open",
    "tray",
    "dots-three",
    "minus",
    "square",
    "x",
    "copy-simple",
    "moon",
    "sun",
    "caret-down",
    "caret-right",
    "magnifying-glass",
    "x-circle",
    "plus",
    "check-circle",
    "squares-four",
    "rows",
    "arrows-down-up",
    "caret-left",
    "play",
    "pause",
    "arrow-counter-clockwise",
    "arrow-clockwise",
    "magnifying-glass-minus",
    "magnifying-glass-plus",
    "info",
    "sliders-horizontal",
    "magic-wand",
    "crop",
    "ruler",
    "eye",
    "bandaids",
    "sun-dim",
    "text-aa",
    "corners-out",
    "selection-background",
    "flip-horizontal",
    "palette",
    "sliders",
    "sparkle",
    "arrow-u-up-left",
    "arrow-u-up-right"
);

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = if path == "mark.png" {
            Some(include_bytes!("../../packaging/logo/png/mark-256.png"))
        } else {
            ICONS
                .iter()
                .find(|(key, _)| *key == path)
                .map(|(_, data)| *data)
        };
        Ok(bytes.map(Cow::Borrowed))
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .map(|(k, _)| *k)
            .chain(["mark.png"])
            .filter(|k| k.starts_with(path))
            .map(Into::into)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_an_embedded_svg() {
        let assets = Assets;
        for (name, _) in ICONS {
            let bytes = assets.load(name).unwrap().unwrap();
            assert!(bytes.starts_with(b"<svg"), "{name}");
        }
        let mark = assets.load("mark.png").unwrap().unwrap();
        assert_eq!(image::load_from_memory(&mark).unwrap().width(), 256);
        assert!(assets.load("../Cargo.toml").unwrap().is_none());
    }
}
