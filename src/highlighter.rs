use crate::theme::Theme;
use egui::Color32;
use std::collections::HashMap;
use tree_sitter_highlight::{HighlightConfiguration, HighlightEvent, Highlighter};

const CAPTURES: &[&str] = &[
    "attribute",
    "boolean",
    "comment",
    "comment.block",
    "comment.block.documentation",
    "comment.documentation",
    "constant",
    "constant.builtin",
    "constant.macro",
    "constructor",
    "conditional",
    "delimiter",
    "embedded",
    "error",
    "escape",
    "exception",
    "function",
    "function.builtin",
    "function.call",
    "function.macro",
    "function.method",
    "function.method.call",
    "function.special",
    "include",
    "keyword",
    "keyword.conditional",
    "keyword.directive",
    "keyword.function",
    "keyword.operator",
    "keyword.repeat",
    "label",
    "module",
    "number",
    "number.float",
    "operator",
    "parameter",
    "property",
    "punctuation.bracket",
    "punctuation.delimiter",
    "punctuation.special",
    "repeat",
    "string",
    "string.escape",
    "string.regex",
    "string.special",
    "string.special.key",
    "string.special.symbol",
    "tag",
    "tag.error",
    "type",
    "type.builtin",
    "type.definition",
    "type.parameter",
    "variable",
    "variable.builtin",
    "variable.parameter",
];

/// Language specific Tree-sitter queries, composed from the queries shipped with each grammar.
pub struct HighlighterRegistry {
    configs: HashMap<String, HighlightConfiguration>,
}

impl HighlighterRegistry {
    pub fn new() -> Self {
        let mut configs = HashMap::new();
        let javascript = include_str!("../queries/javascript.scm");
        let typescript = format!(
            "{javascript}\n{}",
            include_str!("../queries/typescript.scm")
        );
        let tsx = typescript.clone();
        let definitions = [
            (
                "rust",
                tree_sitter_rust::LANGUAGE.into(),
                include_str!("../queries/rust.scm").to_owned(),
            ),
            (
                "c",
                tree_sitter_c::LANGUAGE.into(),
                include_str!("../queries/c.scm").to_owned(),
            ),
            (
                "cpp",
                tree_sitter_cpp::LANGUAGE.into(),
                include_str!("../queries/cpp.scm").to_owned(),
            ),
            (
                "cmake",
                tree_sitter_cmake::LANGUAGE.into(),
                include_str!("../queries/cmake.scm").to_owned(),
            ),
            (
                "dart",
                tree_sitter_dart::LANGUAGE.into(),
                include_str!("../queries/dart.scm").to_owned(),
            ),
            (
                "javascript",
                tree_sitter_javascript::LANGUAGE.into(),
                javascript.to_owned(),
            ),
            (
                "typescript",
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
                typescript,
            ),
            ("tsx", tree_sitter_typescript::LANGUAGE_TSX.into(), tsx),
            (
                "python",
                tree_sitter_python::LANGUAGE.into(),
                include_str!("../queries/python.scm").to_owned(),
            ),
            (
                "html",
                tree_sitter_html::LANGUAGE.into(),
                include_str!("../queries/html.scm").to_owned(),
            ),
            (
                "json",
                tree_sitter_json::LANGUAGE.into(),
                include_str!("../queries/json.scm").to_owned(),
            ),
            (
                "bash",
                tree_sitter_bash::LANGUAGE.into(),
                include_str!("../queries/bash.scm").to_owned(),
            ),
            (
                "go",
                tree_sitter_go::LANGUAGE.into(),
                include_str!("../queries/go.scm").to_owned(),
            ),
            (
                "make",
                tree_sitter_make::LANGUAGE.into(),
                include_str!("../queries/make.scm").to_owned(),
            ),
        ];

        for (name, language, query) in definitions {
            match HighlightConfiguration::new(language, name, &query, "", "") {
                Ok(mut config) => {
                    config.configure(CAPTURES);
                    configs.insert(name.to_owned(), config);
                }
                Err(error) => {
                    log::warn!("Não foi possível carregar os highlights de {name}: {error}")
                }
            }
        }

        Self { configs }
    }

    /// Retorna intervalos de bytes e cores. Cada chamada usa um highlighter próprio.
    pub fn highlight_ranges(
        &self,
        lang: &str,
        source: &str,
        theme: &Theme,
    ) -> Vec<(usize, usize, Color32)> {
        let mut ranges = Vec::new();
        if let Some(config) = self.configs.get(lang) {
            let mut highlighter = Highlighter::new();
            match highlighter.highlight(config, source.as_bytes(), None, |_| None) {
                Ok(events) => {
                    let mut color = theme.text;
                    let mut stack = Vec::new();
                    for event in events.flatten() {
                        match event {
                            HighlightEvent::Source { start, end } if end > start => {
                                ranges.push((start, end, color))
                            }
                            HighlightEvent::HighlightStart(index) => {
                                stack.push(color);
                                color = capture_color(index.0, theme);
                            }
                            HighlightEvent::HighlightEnd => {
                                color = stack.pop().unwrap_or(theme.text)
                            }
                            _ => {}
                        }
                    }
                }
                Err(error) => log::debug!("Erro ao destacar {lang}: {error}"),
            }
        }
        // Catch Rust keywords that a grammar query version does not recognize.
        // Only overlay plain-text spans, preserving strings, comments and other tokens.
        if lang == "rust" {
            const RUST_KEYWORDS: &[&str] = &[
                "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match",
                "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct",
                "super", "trait", "true", "type", "union", "unsafe", "use", "where", "while",
            ];
            let mut keywords = Vec::new();
            for keyword in RUST_KEYWORDS {
                for (start, _) in source.match_indices(keyword) {
                    let end = start + keyword.len();
                    let before_is_word = start > 0
                        && source.as_bytes()[start - 1].is_ascii_alphanumeric()
                        || start > 0 && source.as_bytes()[start - 1] == b'_';
                    let after_is_word = source
                        .as_bytes()
                        .get(end)
                        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_');
                    if !before_is_word && !after_is_word {
                        keywords.push((start, end));
                    }
                }
            }
            keywords.sort_by_key(|range| range.0);
            if ranges.is_empty() && !source.is_empty() {
                ranges.push((0, source.len(), theme.text));
            }
            let mut overlaid = Vec::new();
            for (start, end, color) in ranges {
                if color != theme.text {
                    overlaid.push((start, end, color));
                    continue;
                }
                let mut cursor = start;
                for &(keyword_start, keyword_end) in &keywords {
                    let word_start = keyword_start.max(start);
                    let word_end = keyword_end.min(end);
                    if word_start >= word_end || word_end <= cursor {
                        continue;
                    }
                    if word_start > cursor {
                        overlaid.push((cursor, word_start, theme.text));
                    }
                    overlaid.push((word_start, word_end, theme.keyword));
                    cursor = word_end;
                }
                if cursor < end {
                    overlaid.push((cursor, end, theme.text));
                }
            }
            overlaid.sort_by_key(|range| range.0);
            ranges = overlaid;
        }
        ranges
    }
}

fn capture_color(index: usize, theme: &Theme) -> Color32 {
    match CAPTURES.get(index).copied().unwrap_or("") {
        "keyword"
        | "keyword.conditional"
        | "keyword.directive"
        | "keyword.function"
        | "keyword.operator"
        | "keyword.repeat"
        | "conditional"
        | "repeat"
        | "include" => theme.keyword,
        "string"
        | "string.regex"
        | "string.special"
        | "string.special.key"
        | "string.special.symbol"
        | "string.escape"
        | "escape" => theme.string,
        "comment" | "comment.block" | "comment.documentation" | "comment.block.documentation" => {
            theme.comment
        }
        "number" | "number.float" | "boolean" => theme.number,
        "constant" | "constant.builtin" => theme.constant,
        "function"
        | "function.builtin"
        | "function.call"
        | "function.macro"
        | "function.method"
        | "function.method.call"
        | "function.special" => theme.function,
        "type" | "type.builtin" | "type.definition" | "type.parameter" | "constructor" | "tag"
        | "constant.macro" => theme.type_name,
        "attribute" => theme.attribute,
        "property" => theme.property,
        "parameter" | "variable" | "variable.builtin" | "variable.parameter" => theme.variable,
        "operator" => theme.operator,
        "punctuation.bracket" | "punctuation.delimiter" | "punctuation.special" => theme.text,
        "delimiter" => theme.text,
        "error" => theme.constant,
        "label" | "module" | "embedded" | "tag.error" | "exception" => theme.type_name,
        _ => theme.text,
    }
}
