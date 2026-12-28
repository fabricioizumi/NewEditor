use crate::highlighter::HighlighterRegistry;
use crate::language::LanguageRegistry;
use crate::theme::Theme;
use egui::{Color32, FontId, RichText, Ui};
use ropey::Rope;
use std::path::PathBuf;
use tree_sitter::Parser;

pub struct EditorBuffer {
    pub rope: Rope,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub language: Option<String>,
    parser: Option<Parser>,
}

impl EditorBuffer {
    pub fn new() -> Self {
        Self {
            rope: Rope::new(),
            path: None,
            dirty: false,
            language: None,
            parser: None,
        }
    }

    pub fn load_from_file(&mut self, path: PathBuf, registry: &LanguageRegistry) -> std::io::Result<()> {
        let content = std::fs::read_to_string(&path)?;
        self.rope = Rope::from_str(&content);
        self.path = Some(path.clone());
        self.dirty = false;
        if let Some(lang) = registry.detect_language(path.to_str().unwrap_or("")) {
            let mut parser = Parser::new();
            if parser.set_language(lang).is_ok() {
                self.parser = Some(parser);
                // Detect language key for highlighter
                let key = if path.file_name().and_then(|n| n.to_str()) == Some("CMakeLists.txt")
                    || path.extension().and_then(|e| e.to_str()) == Some("cmake")
                {
                    "cmake".to_string()
                } else if path.file_name().and_then(|n| n.to_str()) == Some("Makefile") {
                    "make".to_string()
                } else {
                    path.extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_string()
                };
                self.language = Some(key);
            }
        }
        Ok(())
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        if let Some(path) = &self.path {
            std::fs::write(path, self.rope.to_string())?;
            self.dirty = false;
        }
        Ok(())
    }

    pub fn content(&self) -> String {
        self.rope.to_string()
    }

    pub fn render_highlighted(&self, ui: &mut Ui, theme: &Theme, highlighter: &HighlighterRegistry) {
        let text = self.content();
        let lang = self.language.as_deref().unwrap_or("");
        let spans = highlighter.highlight(lang, &text, theme);

        ui.horizontal_wrapped(|ui| {
            for (chunk, color) in spans {
                ui.label(
                    RichText::new(chunk)
                        .color(color)
                        .font(FontId::monospace(14.0)),
                );
            }
        });
    }
}

pub struct EditorState {
    pub buffer: EditorBuffer,
    pub theme: Theme,
    pub themes: Vec<Theme>,
    pub registry: LanguageRegistry,
    pub highlighter: HighlighterRegistry,
    pub status_message: String,
    pub show_terminal: bool,
    pub show_preview: bool,
}

impl EditorState {
    pub fn new() -> Self {
        let themes = Theme::all_defaults();
        Self {
            buffer: EditorBuffer::new(),
            theme: themes[0].clone(),
            themes,
            registry: LanguageRegistry::new(),
            highlighter: HighlighterRegistry::new(),
            status_message: "Ready".to_string(),
            show_terminal: true,
            show_preview: false,
        }
    }
}