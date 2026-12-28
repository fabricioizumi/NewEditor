use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct Terminal {
    pub output: Arc<Mutex<String>>,
    pub input: String,
    writer: Option<Box<dyn Write + Send>>,
    _reader_thread: Option<thread::JoinHandle<()>>,
}

impl Terminal {
    pub fn new() -> Self {
        let output = Arc::new(Mutex::new(String::from(
            "Tree Editor Interactive Terminal\nShell started.\n\n",
        )));
        let mut terminal = Self {
            output: output.clone(),
            input: String::new(),
            writer: None,
            _reader_thread: None,
        };
        terminal.start_shell();
        terminal
    }

    fn start_shell(&mut self) {
        let pty_system = NativePtySystem::default();
        let pair = match pty_system.openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        }) {
            Ok(p) => p,
            Err(e) => {
                let mut out = self.output.lock().unwrap();
                out.push_str(&format!("Failed to open PTY: {}\n", e));
                return;
            }
        };

        let shell = if cfg!(target_os = "windows") {
            "powershell.exe".to_string()
        } else {
            std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string())
        };

        let mut cmd = CommandBuilder::new(&shell);
        cmd.cwd(std::env::current_dir().unwrap_or_else(|_| ".".into()));

        let child = match pair.slave.spawn_command(cmd) {
            Ok(c) => c,
            Err(e) => {
                let mut out = self.output.lock().unwrap();
                out.push_str(&format!("Failed to spawn shell: {}\n", e));
                return;
            }
        };

        let mut reader: Box<dyn Read + Send> = match pair.master.try_clone_reader() {
            Ok(r) => r,
            Err(_) => return,
        };
        let writer = match pair.master.take_writer() {
            Ok(w) => w,
            Err(_) => return,
        };

        self.writer = Some(writer);

        let output_clone = self.output.clone();
        let handle = thread::spawn(move || {
            let mut buf = [0u8; 1024];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Ok(s) = std::str::from_utf8(&buf[..n]) {
                            let cleaned = strip_ansi(s);
                            let mut out = output_clone.lock().unwrap();
                            out.push_str(&cleaned);
                        }
                    }
                    Err(_) => break,
                }
                thread::sleep(Duration::from_millis(10));
            }
            // Keep child alive
            let _ = child;
        });
        self._reader_thread = Some(handle);
    }

    pub fn send_input(&mut self, text: &str) {
        if let Some(writer) = &mut self.writer {
            let _ = write!(writer, "{}\n", text);
            let _ = writer.flush();
        }
    }

    pub fn clear(&mut self) {
        *self.output.lock().unwrap() = String::from("Terminal cleared.\n\n");
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // Best-effort cleanup
    }
}

/// Remove ANSI escape sequences so the terminal output is readable.
fn strip_ansi(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // ESC sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                // skip until letter (end of CSI)
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else if chars.peek() == Some(&']') {
                // OSC sequence
                chars.next();
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next == '\u{7}' || next == '\u{1b}' {
                        break;
                    }
                }
            }
            // ignore other escapes
        } else {
            result.push(c);
        }
    }
    result
}
