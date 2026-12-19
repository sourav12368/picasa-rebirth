use crate::keymap::KeyCombo;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroStep {
    Key(KeyCombo),
    DelayMs(u64),
    LoopStart,
    LoopEnd(usize),
}

impl MacroStep {
    pub fn display(&self) -> String {
        match self {
            MacroStep::Key(k) => format!("Key: {}", k.display()),
            MacroStep::DelayMs(ms) => format!("Delay: {ms} ms"),
            MacroStep::LoopStart => "Loop start".to_string(),
            MacroStep::LoopEnd(n) => format!("Loop x{n}"),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MacroRunnerState {
    pub steps: Vec<MacroStep>,
    pub recording: bool,
    pub running: bool,
    pub pc: usize,
    pub loop_stack: Vec<(usize, usize)>,
    pub wait_until: Option<std::time::Instant>,
}

impl MacroRunnerState {
    pub fn load_file(&mut self, path: &Path) -> Result<(), String> {
        let s = fs::read_to_string(path).map_err(|e| e.to_string())?;
        self.steps = serde_json::from_str(&s).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn save_file(&self, path: &Path) -> Result<(), String> {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let s = serde_json::to_string_pretty(&self.steps).map_err(|e| e.to_string())?;
        fs::write(path, s).map_err(|e| e.to_string())
    }

    pub fn start_run(&mut self) {
        self.pc = 0;
        self.loop_stack.clear();
        self.wait_until = None;
        self.running = !self.steps.is_empty();
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.wait_until = None;
    }

    pub fn preset_next_rotate_right() -> Vec<MacroStep> {
        vec![
            MacroStep::LoopStart,
            MacroStep::Key(KeyCombo {
                ctrl: true,
                alt: false,
                shift: false,
                key: "Right".into(),
            }),
            MacroStep::Key(KeyCombo {
                ctrl: true,
                alt: false,
                shift: false,
                key: "S".into(),
            }),
            MacroStep::Key(KeyCombo {
                ctrl: false,
                alt: false,
                shift: false,
                key: "Right".into(),
            }),
            MacroStep::DelayMs(100),
            MacroStep::LoopEnd(1),
        ]
    }

    pub fn preset_next_rotate_left() -> Vec<MacroStep> {
        vec![
            MacroStep::LoopStart,
            MacroStep::Key(KeyCombo {
                ctrl: true,
                alt: false,
                shift: false,
                key: "Left".into(),
            }),
            MacroStep::Key(KeyCombo {
                ctrl: true,
                alt: false,
                shift: false,
                key: "S".into(),
            }),
            MacroStep::Key(KeyCombo {
                ctrl: false,
                alt: false,
                shift: false,
                key: "Right".into(),
            }),
            MacroStep::DelayMs(100),
            MacroStep::LoopEnd(1),
        ]
    }
}
