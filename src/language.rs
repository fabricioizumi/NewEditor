use std::collections::HashMap;
use tree_sitter::{Language, Parser};

pub struct LanguageRegistry {
    pub languages: HashMap<String, Language>,
}

impl LanguageRegistry {
    pub fn new() -> Self {
        let mut languages = HashMap::new();

        // Core languages with complete Tree-sitter grammars
        languages.insert("rust".to_string(), tree_sitter_rust::LANGUAGE.into());
        languages.insert("c".to_string(), tree_sitter_c::LANGUAGE.into());
        languages.insert("cpp".to_string(), tree_sitter_cpp::LANGUAGE.into());
        languages.insert(
            "javascript".to_string(),
            tree_sitter_javascript::LANGUAGE.into(),
        );
        languages.insert(
            "typescript".to_string(),
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        );
        languages.insert(
            "tsx".to_string(),
            tree_sitter_typescript::LANGUAGE_TSX.into(),
        );
        languages.insert("python".to_string(), tree_sitter_python::LANGUAGE.into());
        languages.insert("html".to_string(), tree_sitter_html::LANGUAGE.into());
        languages.insert("json".to_string(), tree_sitter_json::LANGUAGE.into());
        languages.insert("bash".to_string(), tree_sitter_bash::LANGUAGE.into());
        languages.insert("go".to_string(), tree_sitter_go::LANGUAGE.into());

        // Requested focus languages
        languages.insert("cmake".to_string(), tree_sitter_cmake::LANGUAGE.into());
        languages.insert("make".to_string(), tree_sitter_make::LANGUAGE.into());
        languages.insert("dart".to_string(), tree_sitter_dart::LANGUAGE.into());

        Self { languages }
    }

    pub fn detect_language(&self, filename: &str) -> Option<&Language> {
        let path = std::path::Path::new(filename);
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        let lang_key = if name.eq_ignore_ascii_case("CMakeLists.txt") || ext == "cmake" {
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
        };

        self.languages.get(lang_key)
    }

    pub fn get_parser(&self, filename: &str) -> Option<Parser> {
        self.detect_language(filename).map(|lang| {
            let mut parser = Parser::new();
            let _ = parser.set_language(lang);
            parser
        })
    }
}
