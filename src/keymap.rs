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
    pub fn from_gpui(k: &gpui::Keystroke) -> Self {
        let mods = k.modifiers;
        Self {
            ctrl: mods.control || mods.platform,
            alt: mods.alt,
            shift: mods.shift,
            key: key_to_name(&k.key),
        }
    }

    pub fn display_tokens(&self) -> Vec<String> {
        if self.key == "None" {
            return vec!["None".to_string()];
        }
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push(if cfg!(target_os = "macos") {
                "Cmd".to_string()
            } else {
                "Ctrl".to_string()
            });
        }
        if self.alt {
            parts.push(if cfg!(target_os = "macos") {
                "Option".to_string()
            } else {
                "Alt".to_string()
            });
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        parts.push(self.key.clone());
        parts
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

pub fn key_to_name(key: &str) -> String {
    match key {
        "\\" => "Backslash".into(),
        "," | "comma" => "Comma".into(),
        "pageup" | "page_up" => "PageUp".into(),
        "pagedown" | "page_down" => "PageDown".into(),
        "+" | "=" => "OemPlus".into(),
        "-" => "OemMinus".into(),
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() => format!("Num{k}"),
        k => {
            let mut s = k.to_owned();
            if let Some(first) = s.get_mut(..1) {
                first.make_ascii_uppercase()
            }
            s
        }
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

    /// Returns a human-readable collision warning for `index`, naming the conflicting action.
    pub fn conflict_for(&self, index: usize) -> Option<String> {
        let entry = self.entries.get(index)?;
        if entry.to.key == "None" {
            return None;
        }
        let target = entry.to.display();
        for (j, other) in self.entries.iter().enumerate() {
            if j != index && other.to.key != "None" && other.to.display() == target {
                let name = crate::commands::Command::from_key(&other.from)
                    .map(|c| c.label())
                    .unwrap_or("another remap");
                return Some(format!("Already assigned to {name}"));
            }
        }
        if let Some(cmd) = crate::commands::Command::from_key(&entry.to) {
            if entry.to != entry.from && !self.from_set.contains_key(&target) {
                return Some(format!("Already assigned to {}", cmd.label()));
            }
        }
        None
    }

    /// Returns the display chord that currently triggers `default_combo`, or `"None"` if disabled.
    pub fn effective_chord(&self, default_combo: &KeyCombo) -> String {
        let target = default_combo.display();
        if let Some(e) = self
            .entries
            .iter()
            .find(|e| e.from.display() == target)
        {
            return e.to.display();
        }
        target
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

#[cfg(test)]
mod tests {
    use super::*;

    fn kc(ctrl: bool, alt: bool, shift: bool, key: &str) -> KeyCombo {
        KeyCombo {
            ctrl,
            alt,
            shift,
            key: key.into(),
        }
    }

    #[test]
    fn remap_translates_suppresses_and_detects_conflicts() {
        let mut r = KeyRemap {
            entries: vec![
                KeyMapEntry {
                    from: kc(true, false, false, "Right"),
                    to: kc(false, false, false, "J"),
                    tag: String::new(),
                },
                KeyMapEntry {
                    from: kc(false, false, false, "Space"),
                    to: kc(false, false, false, "None"),
                    tag: String::new(),
                },
                KeyMapEntry {
                    from: kc(true, false, false, "Left"),
                    to: kc(false, false, false, "J"),
                    tag: String::new(),
                },
            ],
            ..Default::default()
        };
        r.rebuild_index();
        assert_eq!(r.remap(&kc(false, false, false, "J")), kc(true, false, false, "Right"));
        assert_eq!(r.remap(&kc(true, false, false, "Right")).key, "None");
        assert_eq!(r.remap(&kc(false, false, false, "Space")).key, "None");
        assert_eq!(r.effective_chord(&kc(false, false, false, "Space")), "None");
        assert_eq!(r.effective_chord(&kc(true, false, false, "Right")), "J");
        let conflict = r.conflict_for(0).unwrap();
        assert!(conflict.contains("Rotate left"), "unexpected: {conflict}");
        assert!(r.conflict_for(1).is_none());

        // Built-in collision warning when remapping to an active un-remapped chord.
        let mut r2 = KeyRemap {
            entries: vec![KeyMapEntry {
                from: kc(true, false, false, "Right"),
                to: kc(false, false, false, "Space"),
                tag: String::new(),
            }],
            ..Default::default()
        };
        r2.rebuild_index();
        let builtin = r2.conflict_for(0).unwrap();
        assert!(builtin.contains("slideshow"), "unexpected: {builtin}");
    }

    #[test]
    fn presets_and_json_round_trip() {
        let mut r = KeyRemap {
            entries: KeyRemap::preset_simplify_ctrl(),
            ..Default::default()
        };
        r.rebuild_index();
        assert_eq!(r.entries.len(), 20);
        assert_eq!(r.remap(&kc(false, false, false, "O")), kc(true, false, false, "O"));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keymap.json");
        r.save_file(&path).unwrap();
        let loaded = KeyRemap::load_file(&path).unwrap();
        assert_eq!(loaded.entries.len(), 20);
        assert_eq!(
            loaded.remap(&kc(false, false, false, "S")),
            kc(true, false, false, "S")
        );
        assert_eq!(key_to_name(","), "Comma");
    }
}
