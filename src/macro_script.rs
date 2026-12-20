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
        self.loop_stack.clear();
    }

    /// Advances the runner by one step when ready. Returns a `Key` step to dispatch,
    /// or `None` when waiting on a delay, looping internally, or finished.
    pub fn step_ready(
        &mut self,
        now: std::time::Instant,
        file_count: usize,
    ) -> Option<KeyCombo> {
        if !self.running {
            return None;
        }
        if let Some(until) = self.wait_until {
            if now < until {
                return None;
            }
            self.wait_until = None;
        }
        for _ in 0..64 {
            let Some(step) = self.steps.get(self.pc).cloned() else {
                self.stop();
                return None;
            };
            match step {
                MacroStep::Key(k) => {
                    self.pc += 1;
                    return Some(k);
                }
                MacroStep::DelayMs(ms) => {
                    self.pc += 1;
                    if ms > 0 {
                        self.wait_until = Some(now + std::time::Duration::from_millis(ms));
                        return None;
                    }
                }
                MacroStep::LoopStart => {
                    self.pc += 1;
                    self.loop_stack.push((self.pc, 0));
                }
                MacroStep::LoopEnd(n) => {
                    let target = if n == 0 { file_count } else { n };
                    if let Some((start, done)) = self.loop_stack.last_mut() {
                        *done += 1;
                        if target > 0 && *done < target {
                            self.pc = *start;
                        } else {
                            self.loop_stack.pop();
                            self.pc += 1;
                        }
                    } else {
                        self.pc += 1;
                    }
                }
            }
        }
        self.stop();
        None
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn replays_preset_respects_delay_and_cancels() {
        let mut runner = MacroRunnerState {
            steps: MacroRunnerState::preset_next_rotate_right(),
            ..Default::default()
        };
        let t0 = Instant::now();
        runner.start_run();
        assert_eq!(runner.step_ready(t0, 3).unwrap().key, "Right");
        assert_eq!(runner.step_ready(t0, 3).unwrap().key, "S");
        assert_eq!(runner.step_ready(t0, 3).unwrap().key, "Right");
        assert!(runner.step_ready(t0, 3).is_none()); // waiting 100ms delay
        assert!(runner.running);
        assert!(runner.step_ready(t0 + Duration::from_millis(50), 3).is_none());
        assert!(runner.running);
        assert!(runner.step_ready(t0 + Duration::from_millis(120), 3).is_none());
        assert!(!runner.running);

        // LoopEnd(0) repeats file_count times and stops cleanly when cancelled.
        runner.steps = vec![
            MacroStep::LoopStart,
            MacroStep::Key(KeyCombo {
                ctrl: false,
                alt: false,
                shift: false,
                key: "Right".into(),
            }),
            MacroStep::LoopEnd(0),
        ];
        runner.start_run();
        assert_eq!(runner.step_ready(t0, 3).unwrap().key, "Right");
        runner.stop();
        assert!(!runner.running);
        assert!(runner.step_ready(t0, 3).is_none());

        runner.start_run();
        let mut fired = 0;
        while runner.running {
            if runner.step_ready(t0, 3).is_some() {
                fired += 1;
            }
        }
        assert_eq!(fired, 3);
    }

    #[test]
    fn saves_and_loads_macro_json() {
        let runner = MacroRunnerState {
            steps: MacroRunnerState::preset_next_rotate_left(),
            ..Default::default()
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("macro.json");
        runner.save_file(&path).unwrap();
        let mut loaded = MacroRunnerState::default();
        loaded.load_file(&path).unwrap();
        assert_eq!(loaded.steps, runner.steps);
    }
}
