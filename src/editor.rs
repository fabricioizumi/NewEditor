use crate::highlighter::HighlighterRegistry;
use crate::language::LanguageRegistry;
use crate::theme::Theme;
use eframe::egui::{self, FontId, Ui, text::LayoutJob, text::TextFormat};
use ropey::Rope;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use tree_sitter::Parser;

pub struct EditorBuffer {
    pub rope: Rope,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub language: Option<String>,
    parser: Option<Parser>,
    cached_ranges: Vec<(usize, usize, egui::Color32)>,
    last_text_hash: u64,
    highlight_rx: Option<Receiver<(u64, Vec<(usize, usize, egui::Color32)>)>>,
}

impl EditorBuffer {
    pub fn new() -> Self {
        Self {
            rope: Rope::new(),
            path: None,
            dirty: false,
            language: None,
            parser: None,
            cached_ranges: Vec::new(),
            last_text_hash: 0,
            highlight_rx: None,
        }
    }

    pub fn load_from_file(
        &mut self,
        path: PathBuf,
        registry: &LanguageRegistry,
    ) -> std::io::Result<()> {
        let content = std::fs::read_to_string(&path)?;
        self.rope = Rope::from_str(&content);
        self.path = Some(path.clone());
        self.dirty = false;
        self.parser = None;
        self.language = language_key(&path);
        if let Some(lang) = registry.detect_language(path.to_str().unwrap_or("")) {
            let mut parser = Parser::new();
            if parser.set_language(lang).is_ok() {
                self.parser = Some(parser);
            }
        }
        self.cached_ranges.clear();
        self.last_text_hash = 0;
        self.highlight_rx = None;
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

    pub fn render_editable(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        _highlighter: &HighlighterRegistry,
        cursor_override: Option<usize>,
    ) -> egui::text_edit::TextEditOutput {
        let mut text = self.content();
        let hash = text_hash(&text, self.language.as_deref(), theme);

        if let Some(rx) = &self.highlight_rx {
            if let Ok((finished_hash, ranges)) = rx.try_recv() {
                self.highlight_rx = None;
                if finished_hash == hash {
                    self.cached_ranges = ranges;
                    self.last_text_hash = hash;
                    ui.ctx().request_repaint();
                }
            }
        }
        if self.last_text_hash != hash && self.highlight_rx.is_none() {
            if let Some(lang) = self.language.clone() {
                let source = text.clone();
                let theme = theme.clone();
                let (tx, rx) = mpsc::channel();
                self.highlight_rx = Some(rx);
                std::thread::Builder::new()
                    .name("syntax-highlight".into())
                    .spawn(move || {
                        let registry = HighlighterRegistry::new();
                        let ranges = registry.highlight_ranges(&lang, &source, &theme);
                        let _ = tx.send((hash, ranges));
                    })
                    .ok();
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(40));
            } else {
                self.cached_ranges.clear();
                self.last_text_hash = hash;
            }
        }

        let ranges = &self.cached_ranges;
        let text_color = theme.text;
        let row_height = ui.text_style_height(&egui::TextStyle::Monospace).max(1.0);
        let desired_rows = (ui.available_height() / row_height).floor().max(1.0) as usize;
        let mut output = egui::TextEdit::multiline(&mut text)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY)
            .desired_rows(desired_rows)
            .code_editor()
            .lock_focus(true)
            .layouter(&mut |ui, string, wrap_width| {
                let mut job = LayoutJob::default();
                job.wrap.max_width = wrap_width;
                let font = FontId::monospace(14.0);
                let mut cursor = 0;
                for &(start, end, color) in ranges {
                    let start = start.min(string.len());
                    let end = end.min(string.len());
                    if start > cursor && string.is_char_boundary(start) {
                        job.append(
                            &string[cursor..start],
                            0.0,
                            TextFormat {
                                font_id: font.clone(),
                                color: text_color,
                                ..Default::default()
                            },
                        );
                        cursor = start;
                    }
                    if end > cursor
                        && string.is_char_boundary(cursor)
                        && string.is_char_boundary(end)
                    {
                        job.append(
                            &string[cursor..end],
                            0.0,
                            TextFormat {
                                font_id: font.clone(),
                                color,
                                ..Default::default()
                            },
                        );
                        cursor = end;
                    }
                }
                if cursor < string.len() {
                    job.append(
                        &string[cursor..],
                        0.0,
                        TextFormat {
                            font_id: font,
                            color: text_color,
                            ..Default::default()
                        },
                    );
                }
                ui.fonts(|fonts| fonts.layout_job(job))
            })
            .show(ui);
        if let Some(cursor_char) = cursor_override {
            output
                .state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::one(
                    egui::text::CCursor::new(cursor_char),
                )));
            output.state.clone().store(ui.ctx(), output.response.id);
        }
        if output.response.changed() {
            self.rope = Rope::from_str(&text);
            self.dirty = true;
        }
        output
    }
}

fn text_hash(text: &str, language: Option<&str>, theme: &Theme) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    language.hash(&mut hasher);
    theme.name.hash(&mut hasher);
    theme.text.hash(&mut hasher);
    theme.keyword.hash(&mut hasher);
    theme.string.hash(&mut hasher);
    theme.comment.hash(&mut hasher);
    theme.number.hash(&mut hasher);
    theme.function.hash(&mut hasher);
    theme.type_name.hash(&mut hasher);
    theme.variable.hash(&mut hasher);
    theme.constant.hash(&mut hasher);
    theme.property.hash(&mut hasher);
    theme.attribute.hash(&mut hasher);
    theme.operator.hash(&mut hasher);
    hasher.finish()
}

fn language_key(path: &std::path::Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    Some(
        if name.eq_ignore_ascii_case("CMakeLists.txt") || ext == "cmake" {
            "cmake"
        } else if name.eq_ignore_ascii_case("Makefile") || ext == "mk" {
            "make"
        } else {
            match ext.as_str() {
                "rs" => "rust",
                "c" | "h" => "c",
                "cpp" | "hpp" | "cc" | "cxx" | "hh" => "cpp",
                "js" | "mjs" => "javascript",
                "ts" => "typescript",
                "tsx" => "tsx",
                "py" => "python",
                "html" | "htm" => "html",
                "json" => "json",
                "sh" | "bash" => "bash",
                "go" => "go",
                "dart" => "dart",
                _ => return None,
            }
        }
        .to_owned(),
    )
}

pub struct EditorState {
    pub buffer: EditorBuffer,
    pub registry: LanguageRegistry,
    pub highlighter: HighlighterRegistry,
    pub theme: Theme,
    pub themes: Vec<Theme>,
    pub status_message: String,
    pub show_terminal: bool,
    pub show_preview: bool,
    pub autocomplete: crate::autocomplete::Autocomplete,
}

impl EditorState {
    pub fn new() -> Self {
        let themes = Theme::all_defaults();
        Self {
            buffer: EditorBuffer::new(),
            registry: LanguageRegistry::new(),
            highlighter: HighlighterRegistry::new(),
            theme: Theme::vs_code_dark(),
            themes,
            status_message: "Ready".into(),
            show_terminal: false,
            show_preview: false,
            autocomplete: crate::autocomplete::Autocomplete::new(),
        }
    }
}
