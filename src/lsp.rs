/// Lightweight LSP integration stub.
/// Spawns language servers on demand and can be extended with full JSON-RPC.
/// For now it provides a simple interface and documentation for rust-analyzer, clangd, dart.
use std::process::{Command, Stdio};

pub struct LspClient {
    pub enabled: bool,
    pub server_name: String,
}

impl LspClient {
    pub fn new() -> Self {
        Self {
            enabled: false,
            server_name: String::new(),
        }
    }

    /// Try to detect and suggest a language server for the current language.
    pub fn suggest_server(lang: &str) -> Option<&'static str> {
        match lang {
            "rust" => Some("rust-analyzer"),
            "c" | "cpp" => Some("clangd"),
            "dart" => Some("dart"),
            "typescript" | "javascript" => Some("typescript-language-server"),
            "python" => Some("pylsp"),
            "go" => Some("gopls"),
            _ => None,
        }
    }

    /// Check if a language server binary is available in PATH.
    pub fn is_available(server: &str) -> bool {
        Command::new(server)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn status_message(&self, lang: &str) -> String {
        if let Some(server) = Self::suggest_server(lang) {
            if Self::is_available(server) {
                format!("LSP: {} available", server)
            } else {
                format!("LSP: install '{}' for better completion", server)
            }
        } else {
            "LSP: no server configured for this language".into()
        }
    }
}
