use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct LspCompletion {
    pub query_key: u64,
    pub items: Vec<String>,
}

struct CompletionRequest {
    query_key: u64,
    path: PathBuf,
    source: String,
    cursor_byte: usize,
    prefix: String,
    repaint: egui::Context,
}

struct RunningServer {
    key: (String, PathBuf),
    request_tx: Sender<CompletionRequest>,
    completion_rx: Receiver<LspCompletion>,
}

pub struct LspClient {
    running: Option<RunningServer>,
}

impl LspClient {
    pub fn new() -> Self {
        Self { running: None }
    }

    pub fn suggest_server(lang: &str) -> Option<&'static str> {
        match lang {
            "rust" => Some("rust-analyzer"),
            "c" | "cpp" => Some("clangd"),
            "dart" => Some("dart"),
            "typescript" | "tsx" | "javascript" => Some("typescript-language-server"),
            "python" => Some("pylsp"),
            "go" => Some("gopls"),
            _ => None,
        }
    }

    pub fn request_completion(
        &mut self,
        lang: &str,
        path: &Path,
        source: &str,
        cursor_byte: usize,
        prefix: &str,
        query_key: u64,
        repaint: egui::Context,
    ) -> bool {
        let Some(server_name) = Self::suggest_server(lang) else {
            return false;
        };
        let root = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let root = root.canonicalize().unwrap_or_else(|_| {
            if root.is_absolute() {
                root.to_path_buf()
            } else {
                std::env::current_dir().unwrap_or_default().join(root)
            }
        });
        let key = (server_name.to_owned(), root.to_path_buf());
        let needs_server = self
            .running
            .as_ref()
            .is_none_or(|running| running.key != key);
        if needs_server {
            let Some(args) = server_args(server_name) else {
                return false;
            };
            let (request_tx, request_rx) = mpsc::channel();
            let (completion_tx, completion_rx) = mpsc::channel();
            let root = root.clone();
            let server = server_name.to_owned();
            if thread::Builder::new()
                .name(format!("lsp-{server}"))
                .spawn(move || lsp_worker(server, args, root, request_rx, completion_tx))
                .is_err()
            {
                return false;
            }
            self.running = Some(RunningServer {
                key,
                request_tx,
                completion_rx,
            });
        }

        let sent = self.running.as_ref().is_some_and(|running| {
            running
                .request_tx
                .send(CompletionRequest {
                    query_key,
                    path: path.to_path_buf(),
                    source: source.to_owned(),
                    cursor_byte: cursor_byte.min(source.len()),
                    prefix: prefix.to_owned(),
                    repaint,
                })
                .is_ok()
        });
        if !sent {
            self.running = None;
        }
        sent
    }

    pub fn take_completions(&mut self) -> Vec<LspCompletion> {
        self.running
            .as_ref()
            .map(|running| running.completion_rx.try_iter().collect())
            .unwrap_or_default()
    }

    pub fn status_message(&self, lang: &str) -> String {
        match Self::suggest_server(lang) {
            Some(server)
                if self
                    .running
                    .as_ref()
                    .is_some_and(|running| running.key.0 == server) =>
            {
                format!("LSP completion: {server}")
            }
            Some(server) => format!("LSP completion: {server} with local fallback"),
            None => "LSP: no configured server; using local suggestions".into(),
        }
    }
}

fn server_args(server: &str) -> Option<Vec<String>> {
    Some(match server {
        "clangd" => vec!["--background-index=false".into(), "--log=error".into()],
        "rust-analyzer" => vec![],
        "typescript-language-server" => vec!["--stdio".into()],
        "pylsp" => vec![],
        "gopls" => vec!["serve".into()],
        "dart" => vec!["language-server".into(), "--protocol=lsp".into()],
        _ => return None,
    })
}

fn lsp_worker(
    server: String,
    args: Vec<String>,
    root: PathBuf,
    request_rx: Receiver<CompletionRequest>,
    completion_tx: Sender<LspCompletion>,
) {
    let Ok(mut child) = Command::new(&server)
        .args(args)
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        return;
    };
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        return;
    };
    let (message_tx, message_rx) = mpsc::channel();
    thread::spawn(move || read_messages(stdout, message_tx));

    let root_uri = file_uri(&root);
    let initialize_id = 1;
    let initialize = json!({
        "jsonrpc": "2.0",
        "id": initialize_id,
        "method": "initialize",
        "params": {
            "processId": std::process::id(),
            "rootUri": root_uri,
            "workspaceFolders": [{ "uri": root_uri, "name": root.file_name().and_then(|n| n.to_str()).unwrap_or("workspace") }],
            "capabilities": {
                "textDocument": {
                    "completion": {
                        "completionItem": { "snippetSupport": false, "documentationFormat": ["plaintext"] }
                    }
                }
            }
        }
    });
    if write_message(&mut stdin, &initialize).is_err() {
        stop_child(&mut child);
        return;
    }

    let initialization_deadline = std::time::Instant::now() + Duration::from_secs(8);
    let initialized = loop {
        let Some(remaining) =
            initialization_deadline.checked_duration_since(std::time::Instant::now())
        else {
            break false;
        };
        match message_rx.recv_timeout(remaining) {
            Ok(message) if message.get("id") == Some(&json!(initialize_id)) => {
                break message.get("error").is_none();
            }
            Ok(_) => continue,
            Err(_) => break false,
        }
    };
    if !initialized
        || write_message(
            &mut stdin,
            &json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }),
        )
        .is_err()
    {
        stop_child(&mut child);
        return;
    }

    let mut document_versions: HashMap<String, i64> = HashMap::new();
    let mut next_id = 2_i64;
    let mut pending = HashMap::<i64, (u64, String, egui::Context)>::new();
    loop {
        let request = match request_rx.recv_timeout(Duration::from_millis(10)) {
            Ok(mut request) => {
                while let Ok(next) = request_rx.try_recv() {
                    request = next;
                }
                Some(request)
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => None,
        };
        if let Some(request) = request {
            let uri = file_uri(&request.path);
            let version = document_versions.entry(uri.clone()).or_insert(1);
            if *version == 1 {
                let _ = write_message(
                    &mut stdin,
                    &json!({
                        "jsonrpc": "2.0", "method": "textDocument/didOpen",
                        "params": { "textDocument": {
                            "uri": uri, "languageId": lsp_language_id(&server),
                            "version": *version, "text": &request.source
                        }}
                    }),
                );
                *version = 2;
            } else {
                *version += 1;
                let _ = write_message(
                    &mut stdin,
                    &json!({
                        "jsonrpc": "2.0", "method": "textDocument/didChange",
                        "params": { "textDocument": { "uri": uri, "version": *version },
                            "contentChanges": [{ "text": &request.source }] }
                    }),
                );
            }

            let (line, character) = line_character(&request.source, request.cursor_byte);
            let id = next_id;
            next_id += 1;
            pending.insert(id, (request.query_key, request.prefix, request.repaint));
            if write_message(
                &mut stdin,
                &json!({
                    "jsonrpc": "2.0", "id": id, "method": "textDocument/completion",
                    "params": {
                        "textDocument": { "uri": uri },
                        "position": { "line": line, "character": character },
                        "context": { "triggerKind": 1 }
                    }
                }),
            )
            .is_err()
            {
                break;
            }
        }

        while let Ok(message) = message_rx.try_recv() {
            let Some(id) = message.get("id").and_then(Value::as_i64) else {
                continue;
            };
            let Some((query_key, prefix, repaint)) = pending.remove(&id) else {
                continue;
            };
            let items = parse_completion_items(message.get("result"), &prefix);
            let _ = completion_tx.send(LspCompletion { query_key, items });
            repaint.request_repaint();
        }
    }

    for (uri, version) in document_versions {
        let _ = write_message(
            &mut stdin,
            &json!({
                "jsonrpc": "2.0", "method": "textDocument/didClose",
                "params": { "textDocument": { "uri": uri, "version": version } }
            }),
        );
    }
    stop_child(&mut child);
}

fn write_message(stdin: &mut ChildStdin, value: &Value) -> std::io::Result<()> {
    let body = serde_json::to_vec(value)?;
    write!(stdin, "Content-Length: {}\r\n\r\n", body.len())?;
    stdin.write_all(&body)?;
    stdin.flush()
}

fn read_messages(stdout: impl Read, tx: Sender<Value>) {
    let mut reader = BufReader::new(stdout);
    loop {
        let mut content_length = None;
        loop {
            let mut header = String::new();
            if reader
                .read_line(&mut header)
                .ok()
                .filter(|n| *n > 0)
                .is_none()
            {
                return;
            }
            if header == "\r\n" || header == "\n" {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                if name.eq_ignore_ascii_case("Content-Length") {
                    content_length = value.trim().parse::<usize>().ok();
                }
            }
        }
        let Some(length) = content_length else {
            continue;
        };
        let mut body = vec![0; length];
        if reader.read_exact(&mut body).is_err() {
            return;
        }
        if let Ok(message) = serde_json::from_slice::<Value>(&body)
            && tx.send(message).is_err()
        {
            return;
        }
    }
}

fn parse_completion_items(result: Option<&Value>, prefix: &str) -> Vec<String> {
    let values = match result {
        Some(Value::Array(items)) => items.as_slice(),
        Some(Value::Object(object)) => object
            .get("items")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[]),
        _ => &[],
    };
    let prefix = prefix.to_lowercase();
    let mut items = Vec::new();
    for item in values {
        let label = item.get("label").and_then(Value::as_str).unwrap_or("");
        let insertion = item
            .get("textEdit")
            .and_then(|edit| edit.get("newText"))
            .and_then(Value::as_str)
            .or_else(|| item.get("insertText").and_then(Value::as_str))
            .unwrap_or(label);
        if !insertion.is_empty()
            && (label.to_lowercase().starts_with(&prefix)
                || insertion.to_lowercase().starts_with(&prefix))
            && !items.iter().any(|existing| existing == insertion)
        {
            items.push(insertion.to_owned());
        }
    }
    items.truncate(60);
    items
}

fn line_character(source: &str, cursor_byte: usize) -> (usize, usize) {
    let before_cursor = &source[..source.floor_char_boundary(cursor_byte)];
    let line = before_cursor.bytes().filter(|byte| *byte == b'\n').count();
    let current_line = before_cursor.rsplit('\n').next().unwrap_or("");
    (line, current_line.encode_utf16().count())
}

fn lsp_language_id(server: &str) -> &'static str {
    match server {
        "clangd" => "cpp",
        "rust-analyzer" => "rust",
        "typescript-language-server" => "typescript",
        "pylsp" => "python",
        "gopls" => "go",
        "dart" => "dart",
        _ => "plaintext",
    }
}

fn file_uri(path: &Path) -> String {
    let absolute = path.canonicalize().unwrap_or_else(|_| {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        }
    });
    let mut encoded = String::new();
    for byte in absolute.to_string_lossy().bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~:".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("file://{encoded}")
}

fn stop_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}
