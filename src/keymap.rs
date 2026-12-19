use egui::{Key, Modifiers};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyCombo {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
}

impl KeyCombo {
    pub fn from_egui(key: Key, mods: Modifiers) -> Self {
        Self {
            ctrl: mods.ctrl || mods.mac_cmd || mods.command,
            alt: mods.alt,
            shift: mods.shift,
            key: key_to_name(key),
        }
    }

    pub fn display(&self) -> String {
        if self.key == "None" {
            return "None".to_string();
        }
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&self.key);
        parts.join(" + ")
    }
}

pub fn key_to_name(key: Key) -> String {
    match key {
        Key::ArrowLeft => "Left".to_string(),
        Key::ArrowRight => "Right".to_string(),
        Key::ArrowUp => "Up".to_string(),
        Key::ArrowDown => "Down".to_string(),
        Key::Enter => "Enter".to_string(),
        Key::Escape => "Escape".to_string(),
        Key::Space => "Space".to_string(),
        Key::Delete => "Delete".to_string(),
        Key::Insert => "Insert".to_string(),
        Key::PageUp => "PageUp".to_string(),
        Key::PageDown => "PageDown".to_string(),
        Key::Plus => "OemPlus".to_string(),
        Key::Equals => "OemPlus".to_string(),
        Key::Minus => "OemMinus".to_string(),
        _ => format!("{key:?}"),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMapEntry {
    pub from: KeyCombo,
    pub to: KeyCombo,
    #[serde(default)]
    pub tag: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeyRemap {
    pub entries: Vec<KeyMapEntry>,
    #[serde(skip)]
    from_set: HashMap<String, usize>,
    #[serde(skip)]
    to_map: HashMap<String, usize>,
}

impl KeyRemap {
    pub fn rebuild_index(&mut self) {
        self.from_set.clear();
        self.to_map.clear();
        for (i, e) in self.entries.iter().enumerate() {
            let f = e.from.display();
            let t = e.to.display();
            self.from_set.entry(f).or_insert(i);
            self.to_map.entry(t).or_insert(i);
        }
    }

    pub fn load_file(path: &Path) -> Option<Self> {
        let txt = fs::read_to_string(path).ok()?;
        let mut entries: Vec<KeyMapEntry> = serde_json::from_str(&txt).ok()?;
        let mut r = Self {
            entries: std::mem::take(&mut entries),
            ..Default::default()
        };
        r.rebuild_index();
        Some(r)
    }

    pub fn save_file(&self, path: &Path) -> Result<(), String> {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(&self.entries).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Mirrors `KeyRemap::getKey`:
    /// - If pressed key matches a `to` target, translate it to its `from` original key.
    /// - If pressed key matches a `from` source that wasn't overridden as a `to`, suppress it (`None`).
    pub fn remap(&self, combo: &KeyCombo) -> KeyCombo {
        let disp = combo.display();
        if let Some(&idx) = self.to_map.get(&disp) {
            return self.entries[idx].from.clone();
        }
        if self.from_set.contains_key(&disp) {
            return KeyCombo {
                ctrl: combo.ctrl,
                alt: combo.alt,
                shift: combo.shift,
                key: "None".to_string(),
            };
        }
        combo.clone()
    }

    pub fn preset_disable_space() -> Vec<KeyMapEntry> {
        vec![KeyMapEntry {
            from: KeyCombo {
                ctrl: false,
                alt: false,
                shift: false,
                key: "Space".into(),
            },
            to: KeyCombo {
                ctrl: false,
                alt: false,
                shift: false,
                key: "None".into(),
            },
            tag: "Disable Space".into(),
        }]
    }

    pub fn preset_exit_by_escape() -> Vec<KeyMapEntry> {
        vec![KeyMapEntry {
            from: KeyCombo {
                ctrl: false,
                alt: true,
                shift: false,
                key: "F4".into(),
            },
            to: KeyCombo {
                ctrl: false,
                alt: false,
                shift: false,
                key: "Escape".into(),
            },
            tag: "Exit by Escape".into(),
        }]
    }

    pub fn preset_simplify_ctrl() -> Vec<KeyMapEntry> {
        let pairs = [
            ("O", "O"),
            ("S", "S"),
            ("C", "C"),
            ("V", "V"),
            ("X", "X"),
            ("Z", "Z"),
            ("A", "A"),
            ("I", "I"),
            ("D", "D"),
            ("Q", "Q"),
            ("W", "W"),
            ("R", "R"),
            ("G", "G"),
            ("K", "K"),
            ("M", "M"),
            ("N", "N"),
            ("P", "P"),
            ("B", "B"),
            ("E", "E"),
            ("F", "F"),
        ];
        pairs
            .iter()
            .map(|(from_k, to_k)| KeyMapEntry {
                from: KeyCombo {
                    ctrl: true,
                    alt: false,
                    shift: false,
                    key: (*from_k).into(),
                },
                to: KeyCombo {
                    ctrl: false,
                    alt: false,
                    shift: false,
                    key: (*to_k).into(),
                },
                tag: "Simplify Ctrl".into(),
            })
            .collect()
    }
}
