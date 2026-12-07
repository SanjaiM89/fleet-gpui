use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::thread;

pub struct TerminalSession {
    pub output: Arc<Mutex<String>>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    _child: Arc<Mutex<Box<dyn portable_pty::Child + Send>>>,
    master: Arc<Mutex<Box<dyn portable_pty::MasterPty + Send>>>,
}

impl TerminalSession {
    pub fn spawn(
        shell: &str,
        rows: u16,
        cols: u16,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let pty_system = NativePtySystem::default();
        let pair = pty_system.openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;
        let mut cmd = CommandBuilder::new(shell);
        cmd.env("TERM", "xterm-256color");
        let child = pair.slave.spawn_command(cmd)?;
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader()?;
        let writer = pair.master.take_writer()?;
        let output = Arc::new(Mutex::new(String::new()));
        let out = output.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let s = String::from_utf8_lossy(&buf[..n]);
                        let mut o = out.lock().unwrap();
                        o.push_str(&s);
                        if o.len() > 100_000 {
                            let drain = o.len() - 80_000;
                            o.drain(..drain);
                        }
                    }
                }
            }
        });
        Ok(Self {
            output,
            writer: Arc::new(Mutex::new(writer)),
            _child: Arc::new(Mutex::new(child)),
            master: Arc::new(Mutex::new(pair.master)),
        })
    }
    pub fn write_input(&self, data: &[u8]) {
        if let Ok(mut w) = self.writer.lock() {
            let _ = w.write_all(data);
            let _ = w.flush();
        }
    }
    pub fn resize(&self, rows: u16, cols: u16) {
        if let Ok(m) = self.master.lock() {
            let _ = m.resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    }
    pub fn snapshot(&self) -> String {
        self.output.lock().unwrap().clone()
    }

    /// Snapshot with ANSI escape sequences stripped, suitable for plain-text display.
    pub fn snapshot_plain(&self) -> String {
        strip_ansi(&self.snapshot())
    }

    pub fn clear(&self) {
        if let Ok(mut o) = self.output.lock() {
            o.clear();
        }
    }
}

/// Remove ANSI/VT escape sequences (CSI, OSC, and single-char ESC sequences).
pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            // Also drop other C0 controls except tab/newline/carriage return.
            if c.is_control() && c != '\n' && c != '\t' && c != '\r' {
                continue;
            }
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some('[') => {
                // CSI: ESC [ params final-byte (0x40-0x7e)
                chars.next();
                for n in chars.by_ref() {
                    if ('\x40'..='\x7e').contains(&n) {
                        break;
                    }
                }
            }
            Some(']') => {
                // OSC: ESC ] ... terminated by BEL or ESC backslash
                chars.next();
                let mut prev = '\0';
                for n in chars.by_ref() {
                    if n == '\x07' || (prev == '\x1b' && n == '\\') {
                        break;
                    }
                    prev = n;
                }
            }
            _ => {
                // Single-character escape (e.g. ESC 7, ESC ( B)
                chars.next();
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spawns_shell() {
        let s = TerminalSession::spawn("/bin/sh", 24, 80);
        assert!(s.is_ok());
    }

    #[test]
    fn strips_sgr_and_osc() {
        assert_eq!(strip_ansi("\x1b[31mred\x1b[0m plain"), "red plain");
        assert_eq!(strip_ansi("a\x1b]0;title\x07b"), "ab");
        assert_eq!(strip_ansi("keep\ttab\nnewline"), "keep\ttab\nnewline");
    }
}
