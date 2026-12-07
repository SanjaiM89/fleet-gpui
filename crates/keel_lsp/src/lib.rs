use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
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
    pub responses: Arc<Mutex<HashMap<i64, Value>>>,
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
        let responses = Arc::new(Mutex::new(HashMap::new()));
        let diag = diagnostics.clone();
        let resp = responses.clone();
        thread::spawn(move || {
            read_loop(stdout, diag, resp);
        });
        Ok(Self {
            stdin: Arc::new(Mutex::new(stdin)),
            next_id: Arc::new(Mutex::new(1)),
            diagnostics,
            responses,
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

    pub fn request(&self, method: &str, params: Value) -> std::io::Result<i64> {
        let id = {
            let mut n = self.next_id.lock().unwrap();
            let id = *n;
            *n += 1;
            id
        };
        let msg = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
        let mut stdin = self.stdin.lock().unwrap();
        Self::send_message(&mut stdin, &msg)?;
        Ok(id)
    }

    pub fn take_response(&self, id: i64) -> Option<Value> {
        self.responses.lock().unwrap().remove(&id)
    }

    /// Ask the server to cancel an in-flight request.
    pub fn cancel(&self, id: i64) {
        let _ = self.notify("$/cancelRequest", json!({"id": id}));
    }

    /// Whether the language server process is still running.
    pub fn is_alive(&self) -> bool {
        let mut child = self._child.lock().unwrap();
        matches!(child.try_wait(), Ok(None))
    }

    pub fn hover(&self, uri: &str, line: u32, character: u32) -> std::io::Result<i64> {
        self.request(
            "textDocument/hover",
            json!({"textDocument":{"uri":uri},"position":{"line":line,"character":character}}),
        )
    }

    pub fn completion(&self, uri: &str, line: u32, character: u32) -> std::io::Result<i64> {
        self.request(
            "textDocument/completion",
            json!({"textDocument":{"uri":uri},"position":{"line":line,"character":character}}),
        )
    }

    pub fn definition(&self, uri: &str, line: u32, character: u32) -> std::io::Result<i64> {
        self.request(
            "textDocument/definition",
            json!({"textDocument":{"uri":uri},"position":{"line":line,"character":character}}),
        )
    }

    pub fn references(
        &self,
        uri: &str,
        line: u32,
        character: u32,
        include_declaration: bool,
    ) -> std::io::Result<i64> {
        self.request(
            "textDocument/references",
            json!({
                "textDocument":{"uri":uri},
                "position":{"line":line,"character":character},
                "context":{"includeDeclaration":include_declaration}
            }),
        )
    }

    pub fn formatting(
        &self,
        uri: &str,
        tab_size: u32,
        insert_spaces: bool,
    ) -> std::io::Result<i64> {
        self.request(
            "textDocument/formatting",
            json!({
                "textDocument":{"uri":uri},
                "options":{"tabSize":tab_size,"insertSpaces":insert_spaces}
            }),
        )
    }

    pub fn rename(
        &self,
        uri: &str,
        line: u32,
        character: u32,
        new_name: &str,
    ) -> std::io::Result<i64> {
        self.request(
            "textDocument/rename",
            json!({
                "textDocument":{"uri":uri},
                "position":{"line":line,"character":character},
                "newName":new_name
            }),
        )
    }

    pub fn document_symbols(&self, uri: &str) -> std::io::Result<i64> {
        self.request(
            "textDocument/documentSymbol",
            json!({"textDocument":{"uri":uri}}),
        )
    }

    pub fn code_actions(
        &self,
        uri: &str,
        line: u32,
        character: u32,
        diagnostics: Value,
    ) -> std::io::Result<i64> {
        self.request(
            "textDocument/codeAction",
            json!({
                "textDocument":{"uri":uri},
                "range":{
                    "start":{"line":line,"character":character},
                    "end":{"line":line,"character":character}
                },
                "context":{"diagnostics":diagnostics}
            }),
        )
    }
}

impl Drop for LspClient {
    fn drop(&mut self) {
        if let Ok(mut child) = self._child.lock() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn read_loop(
    stdout: impl Read,
    diagnostics: Arc<Mutex<Vec<Diagnostic>>>,
    responses: Arc<Mutex<HashMap<i64, Value>>>,
) {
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
        let Ok(v) = serde_json::from_slice::<Value>(&body) else {
            continue;
        };
        if let Some(id) = v.get("id").and_then(|i| i.as_i64())
            && v.get("method").is_none()
        {
            responses.lock().unwrap().insert(id, v);
            continue;
        }
        if v.get("method").and_then(|m| m.as_str()) == Some("textDocument/publishDiagnostics")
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
    fn correlates_response_by_id() {
        let body = r#"{"jsonrpc":"2.0","id":7,"result":{"contents":"hi"}}"#;
        let framed = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
        let diags = Arc::new(Mutex::new(Vec::new()));
        let resp = Arc::new(Mutex::new(HashMap::new()));
        read_loop(std::io::Cursor::new(framed), diags.clone(), resp.clone());
        let map = resp.lock().unwrap();
        assert_eq!(
            map.get(&7).unwrap().pointer("/result/contents").unwrap(),
            "hi"
        );
    }

    #[test]
    fn parses_publish_diagnostics_frames() {
        let body = r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///a.rs","diagnostics":[{"range":{"start":{"line":2,"character":0},"end":{"line":2,"character":1}},"message":"boom","severity":1}]}}"#;
        let framed = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
        let diags = Arc::new(Mutex::new(Vec::new()));
        let resp = Arc::new(Mutex::new(HashMap::new()));
        read_loop(std::io::Cursor::new(framed), diags.clone(), resp);
        let d = diags.lock().unwrap();
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].line, 2);
        assert_eq!(d[0].message, "boom");
    }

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
