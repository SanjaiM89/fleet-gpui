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

#[cfg(test)]
mod tests {
    use super::*;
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
