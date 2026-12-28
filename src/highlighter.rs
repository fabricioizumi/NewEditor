use crate::theme::Theme;
use egui::{Color32, RichText, Ui};
use std::collections::HashMap;
use tree_sitter_highlight::{HighlightConfiguration, Highlighter, HighlightEvent};

/// Simplified highlight queries for key languages.
/// In production these come from the grammar's queries/highlights.scm.
pub struct HighlighterRegistry {
    configs: HashMap<String, HighlightConfiguration>,
}

impl HighlighterRegistry {
    pub fn new() -> Self {
        let mut configs = HashMap::new();

        // Basic capture names used across languages
        let highlight_names = &[
            "keyword", "string", "comment", "number", "function", "type", "variable", "operator",
        ];

        // Rust
        if let Ok(cfg) = HighlightConfiguration::new(
            tree_sitter_rust::LANGUAGE.into(),
            "rust",
            include_str!("../queries/rust.scm"),
            "",
            "",
        ) {
            let mut c = cfg;
            c.configure(highlight_names);
            configs.insert("rust".into(), c);
        }

        // C / C++
        if let Ok(cfg) = HighlightConfiguration::new(
            tree_sitter_c::LANGUAGE.into(),
            "c",
            include_str!("../queries/c.scm"),
            "",
            "",
        ) {
            let mut c = cfg;
            c.configure(highlight_names);
            configs.insert("c".into(), c);
        }

        if let Ok(cfg) = HighlightConfiguration::new(
            tree_sitter_cpp::LANGUAGE.into(),
            "cpp",
            include_str!("../queries/cpp.scm"),
            "",
            "",
        ) {
            let mut c = cfg;
            c.configure(highlight_names);
            configs.insert("cpp".into(), c);
        }

        // CMake
        if let Ok(cfg) = HighlightConfiguration::new(
            tree_sitter_cmake::LANGUAGE.into(),
            "cmake",
            include_str!("../queries/cmake.scm"),
            "",
            "",
        ) {
            let mut c = cfg;
            c.configure(highlight_names);
            configs.insert("cmake".into(), c);
        }

        // Dart
        if let Ok(cfg) = HighlightConfiguration::new(
            tree_sitter_dart::LANGUAGE.into(),
            "dart",
            include_str!("../queries/dart.scm"),
            "",
            "",
        ) {
            let mut c = cfg;
            c.configure(highlight_names);
            configs.insert("dart".into(), c);
        }

        Self { configs }
    }

    pub fn highlight(&self, lang: &str, source: &str, theme: &Theme) -> Vec<(String, Color32)> {
        let mut spans = Vec::new();
        if let Some(config) = self.configs.get(lang) {
            let mut highlighter = Highlighter::new();
            if let Ok(events) = highlighter.highlight(config, source.as_bytes(), None, |_| None) {
                let mut current_color = theme.text;
                let mut current_text = String::new();
                for event in events.flatten() {
                    match event {
                        HighlightEvent::Source { start, end } => {
                            if let Ok(text) = std::str::from_utf8(&source.as_bytes()[start..end]) {
                                current_text.push_str(text);
                            }
                        }
                        HighlightEvent::HighlightStart(h) => {
                            if !current_text.is_empty() {
                                spans.push((current_text.clone(), current_color));
                                current_text.clear();
                            }
                            current_color = match h.0 {
                                0 => theme.keyword,   // keyword
                                1 => theme.string,    // string
                                2 => theme.comment,   // comment
                                3 => theme.number,    // number
                                4 => theme.function,  // function
                                5 => theme.type_name, // type
                                _ => theme.text,
                            };
                        }
                        HighlightEvent::HighlightEnd => {
                            if !current_text.is_empty() {
                                spans.push((current_text.clone(), current_color));
                                current_text.clear();
                            }
                            current_color = theme.text;
                        }
                    }
                }
                if !current_text.is_empty() {
                    spans.push((current_text, current_color));
                }
            }
        }
        if spans.is_empty() {
            spans.push((source.to_string(), theme.text));
        }
        spans
    }
}
