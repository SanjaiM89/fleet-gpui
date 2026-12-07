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

    /// Whether the child process is still running.
    pub fn is_alive(&self) -> bool {
        let mut child = self._child.lock().unwrap();
        matches!(child.try_wait(), Ok(None))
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

/// Style of a rendered terminal span.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AnsiStyle {
    pub fg: Option<(u8, u8, u8)>,
    pub bold: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnsiSpan {
    pub text: String,
    pub style: AnsiStyle,
}

fn basic_color(i: u8) -> (u8, u8, u8) {
    const COLORS: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (205, 49, 49),
        (13, 188, 121),
        (229, 229, 16),
        (36, 114, 200),
        (188, 63, 188),
        (17, 168, 205),
        (229, 229, 229),
        (102, 102, 102),
        (241, 76, 76),
        (35, 209, 139),
        (245, 245, 67),
        (59, 142, 234),
        (214, 112, 214),
        (41, 184, 219),
        (255, 255, 255),
    ];
    COLORS[(i as usize).min(15)]
}

fn color256(n: u8) -> (u8, u8, u8) {
    match n {
        0..=15 => basic_color(n),
        16..=231 => {
            let n = n - 16;
            let r = n / 36;
            let g = (n % 36) / 6;
            let b = n % 6;
            let conv = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            (conv(r), conv(g), conv(b))
        }
        _ => {
            let v = 8 + (n - 232) * 10;
            (v, v, v)
        }
    }
}

fn apply_sgr(style: &mut AnsiStyle, params: &str) {
    let codes: Vec<u32> = params.split(';').map(|x| x.parse().unwrap_or(0)).collect();
    let codes = if codes.is_empty() { vec![0] } else { codes };
    let mut i = 0;
    while i < codes.len() {
        match codes[i] {
            0 => *style = AnsiStyle::default(),
            1 => style.bold = true,
            22 => style.bold = false,
            30..=37 => style.fg = Some(basic_color((codes[i] - 30) as u8)),
            39 => style.fg = None,
            90..=97 => style.fg = Some(basic_color((codes[i] - 90 + 8) as u8)),
            38 => {
                if i + 2 < codes.len() && codes[i + 1] == 5 {
                    style.fg = Some(color256(codes[i + 2] as u8));
                    i += 2;
                } else if i + 4 < codes.len() && codes[i + 1] == 2 {
                    style.fg = Some((codes[i + 2] as u8, codes[i + 3] as u8, codes[i + 4] as u8));
                    i += 4;
                }
            }
            _ => {}
        }
        i += 1;
    }
}

/// Parse terminal output into styled spans per line (basic SGR support).
pub fn parse_ansi(input: &str) -> Vec<Vec<AnsiSpan>> {
    // Character grid with a cursor column so carriage returns overwrite like a terminal.
    let mut grid: Vec<Vec<(char, AnsiStyle)>> = vec![Vec::new()];
    let mut col = 0usize;
    let mut style = AnsiStyle::default();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    chars.next();
                    let mut params = String::new();
                    let mut final_byte = None;
                    for n in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&n) {
                            final_byte = Some(n);
                            break;
                        }
                        params.push(n);
                    }
                    match final_byte {
                        Some('m') => apply_sgr(&mut style, &params),
                        Some('K') => {
                            if let Some(line) = grid.last_mut() {
                                line.truncate(col);
                            }
                        }
                        _ => {}
                    }
                }
                Some(']') => {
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
                    chars.next();
                }
            },
            '\n' => {
                grid.push(Vec::new());
                col = 0;
            }
            '\r' => col = 0,
            c if c.is_control() && c != '\t' => {}
            c => {
                let line = grid.last_mut().unwrap();
                if col < line.len() {
                    line[col] = (c, style.clone());
                } else {
                    line.push((c, style.clone()));
                }
                col += 1;
            }
        }
    }
    grid.into_iter()
        .map(|cells| {
            let mut spans: Vec<AnsiSpan> = Vec::new();
            for (ch, st) in cells {
                if let Some(last) = spans.last_mut()
                    && last.style == st
                {
                    last.text.push(ch);
                    continue;
                }
                spans.push(AnsiSpan {
                    text: ch.to_string(),
                    style: st,
                });
            }
            spans
        })
        .collect()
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
    fn parses_sgr_colors() {
        let lines = parse_ansi("plain \x1b[31mred\x1b[0m end");
        assert_eq!(lines.len(), 1);
        let texts: String = lines[0].iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, "plain red end");
        let red = lines[0].iter().find(|s| s.text == "red").unwrap();
        assert_eq!(red.style.fg, Some((205, 49, 49)));
        let end = lines[0].iter().find(|s| s.text.contains("end")).unwrap();
        assert_eq!(end.style.fg, None);
    }

    #[test]
    fn parses_multiline_and_256_color() {
        let lines = parse_ansi("a\x1b[38;5;196mb\nc");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0][1].style.fg, Some(color256(196)));
        assert_eq!(lines[1][0].text, "c");
    }

    #[test]
    fn strips_sgr_and_osc() {
        assert_eq!(strip_ansi("\x1b[31mred\x1b[0m plain"), "red plain");
        assert_eq!(strip_ansi("a\x1b]0;title\x07b"), "ab");
        assert_eq!(strip_ansi("keep\ttab\nnewline"), "keep\ttab\nnewline");
    }
}
