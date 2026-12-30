use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use tree_sitter::Parser;

pub struct Autocomplete {
    keywords: HashMap<String, Vec<&'static str>>,
    cached_key: u64,
    cached_result: Vec<String>,
}

impl Autocomplete {
    pub fn new() -> Self {
        let mut keywords = HashMap::new();
        let entries: &[(&str, &[&str])] = &[
            (
                "rust",
                &[
                    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else",
                    "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop",
                    "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
                    "static", "struct", "super", "trait", "true", "type", "union", "unsafe", "use",
                    "where", "while", "Some", "None", "Ok", "Err", "Vec", "String", "Option",
                    "Result", "Box", "Rc", "Arc", "println!", "format!", "vec!",
                ],
            ),
            (
                "c",
                &[
                    "auto", "break", "case", "char", "const", "continue", "default", "do",
                    "double", "else", "enum", "extern", "float", "for", "goto", "if", "inline",
                    "int", "long", "register", "restrict", "return", "short", "signed", "sizeof",
                    "static", "struct", "switch", "typedef", "union", "unsigned", "void",
                    "volatile", "while", "printf", "scanf", "malloc", "free",
                ],
            ),
            (
                "cpp",
                &[
                    "alignas",
                    "auto",
                    "bool",
                    "break",
                    "case",
                    "catch",
                    "char",
                    "class",
                    "const",
                    "constexpr",
                    "continue",
                    "decltype",
                    "delete",
                    "do",
                    "double",
                    "else",
                    "enum",
                    "explicit",
                    "extern",
                    "false",
                    "float",
                    "for",
                    "if",
                    "inline",
                    "int",
                    "long",
                    "namespace",
                    "new",
                    "nullptr",
                    "private",
                    "protected",
                    "public",
                    "return",
                    "short",
                    "signed",
                    "sizeof",
                    "static",
                    "struct",
                    "switch",
                    "template",
                    "this",
                    "throw",
                    "true",
                    "try",
                    "typedef",
                    "typename",
                    "using",
                    "virtual",
                    "void",
                    "while",
                    "std",
                    "cout",
                    "cin",
                    "endl",
                    "vector",
                    "string",
                    "map",
                ],
            ),
            (
                "javascript",
                &[
                    "async",
                    "await",
                    "break",
                    "case",
                    "catch",
                    "class",
                    "const",
                    "continue",
                    "debugger",
                    "default",
                    "delete",
                    "do",
                    "else",
                    "export",
                    "extends",
                    "false",
                    "finally",
                    "for",
                    "function",
                    "if",
                    "import",
                    "in",
                    "instanceof",
                    "let",
                    "new",
                    "null",
                    "of",
                    "return",
                    "static",
                    "super",
                    "switch",
                    "this",
                    "throw",
                    "true",
                    "try",
                    "typeof",
                    "undefined",
                    "var",
                    "void",
                    "while",
                    "yield",
                    "console",
                    "document",
                    "window",
                    "Promise",
                    "fetch",
                ],
            ),
            (
                "typescript",
                &[
                    "abstract",
                    "any",
                    "as",
                    "async",
                    "await",
                    "boolean",
                    "break",
                    "case",
                    "catch",
                    "class",
                    "const",
                    "constructor",
                    "continue",
                    "declare",
                    "default",
                    "enum",
                    "export",
                    "extends",
                    "false",
                    "finally",
                    "for",
                    "from",
                    "function",
                    "if",
                    "implements",
                    "import",
                    "interface",
                    "keyof",
                    "let",
                    "namespace",
                    "never",
                    "new",
                    "null",
                    "number",
                    "of",
                    "private",
                    "protected",
                    "public",
                    "readonly",
                    "return",
                    "static",
                    "string",
                    "super",
                    "switch",
                    "this",
                    "throw",
                    "true",
                    "try",
                    "type",
                    "typeof",
                    "undefined",
                    "unknown",
                    "var",
                    "void",
                    "while",
                ],
            ),
            (
                "tsx",
                &[
                    "abstract",
                    "any",
                    "as",
                    "async",
                    "await",
                    "boolean",
                    "break",
                    "case",
                    "catch",
                    "class",
                    "const",
                    "constructor",
                    "continue",
                    "default",
                    "enum",
                    "export",
                    "extends",
                    "false",
                    "for",
                    "from",
                    "function",
                    "if",
                    "implements",
                    "import",
                    "interface",
                    "let",
                    "namespace",
                    "never",
                    "new",
                    "null",
                    "number",
                    "of",
                    "private",
                    "protected",
                    "public",
                    "readonly",
                    "return",
                    "static",
                    "string",
                    "super",
                    "switch",
                    "this",
                    "throw",
                    "true",
                    "type",
                    "typeof",
                    "undefined",
                    "unknown",
                    "var",
                    "void",
                    "while",
                ],
            ),
            (
                "python",
                &[
                    "and", "as", "assert", "async", "await", "break", "class", "continue", "def",
                    "del", "elif", "else", "except", "False", "finally", "for", "from", "global",
                    "if", "import", "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass",
                    "raise", "return", "True", "try", "while", "with", "yield", "print", "range",
                    "len", "self",
                ],
            ),
            (
                "html",
                &[
                    "html", "head", "body", "title", "meta", "link", "script", "style", "div",
                    "span", "main", "section", "article", "header", "footer", "nav", "button",
                    "input", "form", "label", "img", "a", "p", "h1", "h2", "ul", "li",
                ],
            ),
            ("json", &["true", "false", "null"]),
            (
                "bash",
                &[
                    "alias", "awk", "case", "cd", "chmod", "cp", "do", "done", "echo", "elif",
                    "else", "esac", "exit", "export", "fi", "for", "function", "grep", "if", "in",
                    "local", "mkdir", "printf", "read", "return", "rm", "sed", "set", "shift",
                    "source", "then", "trap", "unset", "until", "while",
                ],
            ),
            (
                "go",
                &[
                    "append",
                    "bool",
                    "break",
                    "byte",
                    "case",
                    "chan",
                    "const",
                    "continue",
                    "defer",
                    "else",
                    "error",
                    "fallthrough",
                    "float32",
                    "float64",
                    "for",
                    "func",
                    "go",
                    "goto",
                    "if",
                    "import",
                    "int",
                    "interface",
                    "iota",
                    "map",
                    "make",
                    "new",
                    "nil",
                    "package",
                    "range",
                    "return",
                    "select",
                    "string",
                    "struct",
                    "switch",
                    "true",
                    "type",
                    "var",
                ],
            ),
            (
                "dart",
                &[
                    "abstract",
                    "as",
                    "assert",
                    "async",
                    "await",
                    "break",
                    "case",
                    "catch",
                    "class",
                    "const",
                    "continue",
                    "default",
                    "do",
                    "dynamic",
                    "else",
                    "enum",
                    "extends",
                    "false",
                    "final",
                    "finally",
                    "for",
                    "if",
                    "implements",
                    "import",
                    "in",
                    "is",
                    "late",
                    "library",
                    "new",
                    "null",
                    "return",
                    "static",
                    "super",
                    "this",
                    "throw",
                    "true",
                    "try",
                    "typedef",
                    "var",
                    "void",
                    "while",
                    "with",
                    "Future",
                    "Stream",
                    "Widget",
                    "print",
                ],
            ),
            (
                "cmake",
                &[
                    "add_executable",
                    "add_library",
                    "cmake_minimum_required",
                    "else",
                    "elseif",
                    "endforeach",
                    "endfunction",
                    "endif",
                    "endmacro",
                    "endwhile",
                    "find_package",
                    "foreach",
                    "function",
                    "if",
                    "include",
                    "macro",
                    "message",
                    "option",
                    "project",
                    "set",
                    "target_include_directories",
                    "target_link_libraries",
                    "target_sources",
                    "while",
                ],
            ),
            (
                "make",
                &[
                    "define", "else", "endef", "endif", "export", "ifeq", "ifneq", "ifdef",
                    "ifndef", "include", "override", "private", "sinclude", "undefine", "unexport",
                    "vpath",
                ],
            ),
        ];
        for (language, words) in entries {
            keywords.insert((*language).to_owned(), words.to_vec());
        }

        Self {
            keywords,
            cached_key: 0,
            cached_result: Vec::new(),
        }
    }

    pub fn suggestions(
        &mut self,
        lang: &str,
        prefix: &str,
        source: &str,
        parser: Option<&mut Parser>,
    ) -> Vec<String> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        lang.hash(&mut hasher);
        prefix.hash(&mut hasher);
        source.hash(&mut hasher);
        let key = hasher.finish();
        if key == self.cached_key {
            return self.cached_result.clone();
        }

        let prefix_lower = prefix.to_lowercase();
        if prefix_lower.is_empty() {
            return Vec::new();
        }
        let mut candidates = HashSet::new();
        if let Some(words) = self.keywords.get(lang) {
            for word in words.iter().copied() {
                if word.to_lowercase().starts_with(&prefix_lower) {
                    candidates.insert(word.to_owned());
                }
            }
        }
        if let Some(parser) = parser {
            if let Some(tree) = parser.parse(source, None) {
                Self::collect_identifiers(tree.root_node(), source, &mut candidates, &prefix_lower);
            }
        }

        let mut result: Vec<_> = candidates.into_iter().collect();
        result.sort_by(|a, b| {
            a.to_lowercase()
                .cmp(&b.to_lowercase())
                .then_with(|| a.cmp(b))
        });
        result.truncate(20);
        self.cached_key = key;
        self.cached_result = result.clone();
        result
    }

    fn collect_identifiers(
        node: tree_sitter::Node<'_>,
        source: &str,
        out: &mut HashSet<String>,
        prefix: &str,
    ) {
        let kind = node.kind();
        let looks_like_identifier = kind.contains("identifier")
            || matches!(
                kind,
                "word" | "type" | "tag_name" | "attribute_name" | "command_name"
            );
        if looks_like_identifier && node.child_count() == 0 {
            if let Ok(text) = node.utf8_text(source.as_bytes()) {
                if text.len() >= 1
                    && text.to_lowercase().starts_with(prefix)
                    && text
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_' || c == '!')
                {
                    out.insert(text.to_owned());
                }
            }
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            Self::collect_identifiers(child, source, out, prefix);
        }
    }
}
