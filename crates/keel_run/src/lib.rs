use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    Idle,
    Running,
    Finished(i32),
    Failed(String),
}

#[derive(Debug)]
pub struct RunManager {
    pub state: Arc<Mutex<RunState>>,
    pub output: Arc<Mutex<String>>,
    child: Arc<Mutex<Option<Child>>>,
}

impl Default for RunManager {
    fn default() -> Self {
        Self::new()
    }
}

impl RunManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(RunState::Idle)),
            output: Arc::new(Mutex::new(String::new())),
            child: Arc::new(Mutex::new(None)),
        }
    }
    pub fn start(&self, cmd: &str, args: &[String], cwd: Option<PathBuf>) {
        self.stop();
        *self.output.lock().unwrap() = String::new();
        *self.state.lock().unwrap() = RunState::Running;
        let mut c = Command::new(cmd);
        c.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
        if let Some(cwd) = cwd {
            c.current_dir(cwd);
        }
        let mut child = match c.spawn() {
            Ok(c) => c,
            Err(e) => {
                *self.state.lock().unwrap() = RunState::Failed(e.to_string());
                return;
            }
        };
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        *self.child.lock().unwrap() = Some(child);
        let out1 = self.output.clone();
        let st1 = self.state.clone();
        let ch1 = self.child.clone();
        if let Some(stdout) = stdout {
            let out = out1.clone();
            thread::spawn(move || {
                for l in BufReader::new(stdout).lines().map_while(Result::ok) {
                    let mut o = out.lock().unwrap();
                    o.push_str(&l);
                    o.push('\n');
                }
            });
        }
        if let Some(stderr) = stderr {
            let out = out1.clone();
            thread::spawn(move || {
                for l in BufReader::new(stderr).lines().map_while(Result::ok) {
                    let mut o = out.lock().unwrap();
                    o.push_str(&l);
                    o.push('\n');
                }
            });
        }
        thread::spawn(move || {
            loop {
                let status = {
                    let mut ch = ch1.lock().unwrap();
                    if let Some(c) = ch.as_mut() {
                        c.try_wait()
                    } else {
                        Ok(None)
                    }
                };
                match status {
                    Ok(Some(s)) => {
                        *st1.lock().unwrap() = RunState::Finished(s.code().unwrap_or(-1));
                        *ch1.lock().unwrap() = None;
                        break;
                    }
                    Ok(None) => thread::sleep(std::time::Duration::from_millis(50)),
                    Err(e) => {
                        *st1.lock().unwrap() = RunState::Failed(e.to_string());
                        *ch1.lock().unwrap() = None;
                        break;
                    }
                }
            }
        });
    }
    pub fn stop(&self) {
        let mut ch = self.child.lock().unwrap();
        if let Some(c) = ch.as_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
        *ch = None;
    }
    pub fn snapshot(&self) -> (RunState, String) {
        (
            self.state.lock().unwrap().clone(),
            self.output.lock().unwrap().clone(),
        )
    }
}

/// Persisted run-command history (one command per line).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunHistory {
    pub commands: Vec<String>,
}

impl RunHistory {
    pub fn load(path: impl AsRef<std::path::Path>) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        Self {
            commands: text
                .lines()
                .map(|l| l.to_string())
                .filter(|l| !l.trim().is_empty())
                .collect(),
        }
    }

    pub fn save(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(
            path,
            self.commands.join("\n") + if self.commands.is_empty() { "" } else { "\n" },
        )
    }

    pub fn remember(&mut self, cmd: &str) {
        let cmd = cmd.trim();
        if cmd.is_empty() {
            return;
        }
        self.commands.retain(|c| c != cmd);
        self.commands.push(cmd.to_string());
        if self.commands.len() > 50 {
            let drain = self.commands.len() - 50;
            self.commands.drain(..drain);
        }
    }

    /// Move to the previous (older) command. `idx` starts at commands.len().
    pub fn prev(&self, idx: &mut usize) -> Option<String> {
        if self.commands.is_empty() {
            return None;
        }
        *idx = idx.saturating_sub(1).min(self.commands.len() - 1);
        Some(self.commands[*idx].clone())
    }

    /// Move to the next (newer) command.
    pub fn next(&self, idx: &mut usize) -> Option<String> {
        if self.commands.is_empty() {
            return None;
        }
        if *idx + 1 >= self.commands.len() {
            *idx = self.commands.len();
            return Some(String::new());
        }
        *idx += 1;
        Some(self.commands[*idx].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_history_round_trip() {
        let mut h = RunHistory::default();
        h.remember("cargo test");
        h.remember("cargo build");
        h.remember("cargo test");
        assert_eq!(h.commands, vec!["cargo build", "cargo test"]);
        let mut idx = h.commands.len();
        assert_eq!(h.prev(&mut idx), Some("cargo test".to_string()));
        assert_eq!(h.prev(&mut idx), Some("cargo build".to_string()));
        assert_eq!(h.prev(&mut idx), Some("cargo build".to_string()));
        assert_eq!(h.next(&mut idx), Some("cargo test".to_string()));
        assert_eq!(h.next(&mut idx), Some(String::new()));
        let dir = std::env::temp_dir().join(format!("keel-runhist-{}", std::process::id()));
        let path = dir.join("run-history.txt");
        h.save(&path).unwrap();
        let loaded = RunHistory::load(&path);
        assert_eq!(loaded, h);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn runs_echo() {
        let m = RunManager::new();
        m.start("sh", &["-c".to_string(), "echo hi".to_string()], None);
        for _ in 0..100 {
            if matches!(m.snapshot().0, RunState::Finished(_)) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let (st, out) = m.snapshot();
        assert!(matches!(st, RunState::Finished(0)));
        assert!(out.contains("hi"));
    }
}
