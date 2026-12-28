use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use tree_sitter::{Node, Parser};

pub struct Autocomplete {
    keywords: HashMap<String, Vec<&'static str>>,
    cached_key: u64,
    cached_result: Vec<String>,
}

impl Autocomplete {
    pub fn new() -> Self {
        let mut keywords = HashMap::new();

        keywords.insert(
            "rust".into(),
            vec![
                "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "mod", "use",
                "if", "else", "for", "while", "loop", "match", "return", "async", "await",
                "true", "false", "Some", "None", "Ok", "Err", "Vec", "String", "Option",
                "Result", "Box", "Rc", "Arc", "println!", "format!", "vec!", "self", "Self",
            ],
        );

        keywords.insert(
            "c".into(),
            vec![
                "if", "else", "for", "while", "do", "switch", "case", "return", "break",
                "continue", "struct", "typedef", "static", "const", "int", "char", "void",
                "float", "double", "printf", "scanf", "malloc", "free", "sizeof",
            ],
        );

        keywords.insert(
            "cpp".into(),
            vec![
                "class", "namespace", "template", "public", "private", "protected",
                "virtual", "override", "if", "else", "for", "while", "return",
                "std", "cout", "cin", "endl", "vector", "string", "map", "auto",
                "nullptr", "new", "delete", "include", "this",
            ],
        );

        keywords.insert(
            "dart".into(),
            vec![
                "class", "void", "var", "final", "const", "if", "else", "for", "while",
                "return", "import", "export", "async", "await", "Future", "Stream",
                "Widget", "build", "State", "setState", "print", "this",
            ],
        );

        keywords.insert(
            "cmake".into(),
            vec![
                "cmake_minimum_required", "project", "set", "add_executable",
                "add_library", "target_link_libraries", "if", "else", "endif",
                "foreach", "endforeach", "function", "endfunction", "macro",
                "endmacro", "message", "find_package", "include",
            ],
        );

        keywords.insert(
            "javascript".into(),
            vec![
                "function", "const", "let", "var", "if", "else", "for", "while",
                "return", "class", "import", "export", "async", "await", "console",
                "log", "document", "window", "Promise", "fetch", "this",
            ],
        );

        keywords.insert(
            "typescript".into(),
            vec![
                "function", "const", "let", "var", "if", "else", "for", "while",
                "return", "class", "interface", "type", "import", "export",
                "async", "await", "string", "number", "boolean", "any", "void", "this",
            ],
        );

        Self { keywords, cached_key: 0, cached_result: Vec::new() }
    }

    /// Contextual suggestions: language keywords + identifiers found in the current source via Tree-sitter.
    pub fn suggestions(&mut self, lang: &str, prefix: &str, source: &str, parser: Option<&mut Parser>) -> Vec<String> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        lang.hash(&mut hasher);
        prefix.hash(&mut hasher);
        source.hash(&mut hasher);
        let key = hasher.finish();
        if key == self.cached_key { return self.cached_result.clone(); }
        let prefix_lower = prefix.to_lowercase();
        if prefix_lower.len() < 1 {
            return Vec::new();
        }

        let mut candidates = HashSet::new();

        // 1. Keywords
        if let Some(kws) = self.keywords.get(lang) {
            for kw in kws {
                if kw.to_lowercase().starts_with(&prefix_lower) {
                    candidates.insert(kw.to_string());
                }
            }
        }

        // 2. Identifiers from current file (Tree-sitter)
        if let Some(parser) = parser {
            if let Some(tree) = parser.parse(source, None) {
                let mut cursor = tree.walk();
                Self::collect_identifiers(&mut cursor, source, &mut candidates, &prefix_lower);
            }
        }

        let mut result: Vec<String> = candidates.into_iter().collect();
        result.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
        result.truncate(15);
        self.cached_key = key;
        self.cached_result = result.clone();
        result
    }

    fn collect_identifiers(cursor: &mut tree_sitter::TreeCursor, source: &str, out: &mut HashSet<String>, prefix: &str) {
        let node = cursor.node();
        if node.kind() == "identifier" || node.kind() == "type_identifier" || node.kind() == "field_identifier" {
            if let Ok(text) = node.utf8_text(source.as_bytes()) {
                if text.len() >= 2 && text.to_lowercase().starts_with(prefix) && text.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    out.insert(text.to_string());
                }
            }
        }

        if cursor.goto_first_child() {
            loop {
                Self::collect_identifiers(cursor, source, out, prefix);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }
}
