use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: u32,
    pub message: String,
    pub severity: Option<u32>,
}

pub struct LspClient {
    stdin: Arc<Mutex<ChildStdin>>,
    next_id: Arc<Mutex<i64>>,
    pub diagnostics: Arc<Mutex<Vec<Diagnostic>>>,
    _child: Arc<Mutex<Child>>,
}

impl LspClient {
    pub fn spawn(cmd: &str, args: &[String]) -> std::io::Result<Self> {
        let mut child = Command::new(cmd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| std::io::Error::other("no stdin"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| std::io::Error::other("no stdout"))?;
        let diagnostics = Arc::new(Mutex::new(Vec::new()));
        let diag = diagnostics.clone();
        thread::spawn(move || {
            read_loop(stdout, diag);
        });
        Ok(Self {
            stdin: Arc::new(Mutex::new(stdin)),
            next_id: Arc::new(Mutex::new(1)),
            diagnostics,
            _child: Arc::new(Mutex::new(child)),
        })
    }

    pub fn send_message(stdin: &mut ChildStdin, msg: &Value) -> std::io::Result<()> {
        let body = serde_json::to_vec(msg).map_err(std::io::Error::other)?;
        write!(stdin, "Content-Length: {}\r\n\r\n", body.len())?;
        stdin.write_all(&body)?;
        stdin.flush()
    }

    pub fn notify(&self, method: &str, params: Value) -> std::io::Result<()> {
        let msg = json!({"jsonrpc":"2.0","method":method,"params":params});
        let mut stdin = self.stdin.lock().unwrap();
        Self::send_message(&mut stdin, &msg)
    }

    pub fn initialize(&self, root_uri: &str) -> std::io::Result<()> {
        let id = {
            let mut n = self.next_id.lock().unwrap();
            let id = *n;
            *n += 1;
            id
        };
        let msg = json!({"jsonrpc":"2.0","id":id,"method":"initialize","params":{"processId":std::process::id(),"rootUri":root_uri,"capabilities":{}}});
        let mut stdin = self.stdin.lock().unwrap();
        Self::send_message(&mut stdin, &msg)?;
        drop(stdin);
        self.notify("initialized", json!({}))
    }

    pub fn did_open(&self, uri: &str, language_id: &str, text: &str) -> std::io::Result<()> {
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri,"languageId":language_id,"version":1,"text":text}}),
        )
    }

    pub fn did_change(&self, uri: &str, version: i32, text: &str) -> std::io::Result<()> {
        self.notify(
            "textDocument/didChange",
            json!({"textDocument":{"uri":uri,"version":version},"contentChanges":[{"text":text}]}),
        )
    }

    pub fn did_save(&self, uri: &str, text: &str) -> std::io::Result<()> {
        self.notify(
            "textDocument/didSave",
            json!({"textDocument":{"uri":uri},"text":text}),
        )
    }
}

fn read_loop(stdout: std::process::ChildStdout, diagnostics: Arc<Mutex<Vec<Diagnostic>>>) {
    let mut reader = BufReader::new(stdout);
    loop {
        let mut header = String::new();
        if reader
            .read_line(&mut header)
            .ok()
            .filter(|n| *n > 0)
            .is_none()
        {
            break;
        }
        if header == "\r\n" || header == "\n" {
            continue;
        }
        if !header.to_lowercase().starts_with("content-length:") {
            continue;
        }
        let len: usize = header
            .split(':')
            .nth(1)
            .unwrap_or("0")
            .trim()
            .parse()
            .unwrap_or(0);
        let mut blank = String::new();
        if reader.read_line(&mut blank).is_err() {
            break;
        }
        let mut body = vec![0u8; len];
        if reader.read_exact(&mut body).is_err() {
            break;
        }
        if let Ok(v) = serde_json::from_slice::<Value>(&body)
            && v.get("method").and_then(|m| m.as_str()) == Some("textDocument/publishDiagnostics")
            && let Some(arr) = v.pointer("/params/diagnostics").and_then(|d| d.as_array())
        {
            let mut out = Vec::new();
            for d in arr {
                let line = d
                    .pointer("/range/start/line")
                    .and_then(|n| n.as_u64())
                    .unwrap_or(0) as u32;
                let message = d
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("")
                    .to_string();
                let severity = d.get("severity").and_then(|s| s.as_u64()).map(|s| s as u32);
                out.push(Diagnostic {
                    line,
                    message,
                    severity,
                });
            }
            *diagnostics.lock().unwrap() = out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_diagnostic_shape() {
        let v = json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a.rs","diagnostics":[{"range":{"start":{"line":1,"character":0},"end":{"line":1,"character":1}},"message":"boom","severity":1}]}});
        let arr = v
            .pointer("/params/diagnostics")
            .and_then(|d| d.as_array())
            .unwrap();
        assert_eq!(arr.len(), 1);
    }
}
