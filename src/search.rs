use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct SearchResult {
    pub path: PathBuf,
    pub line: Option<usize>,
    pub preview: String,
}

pub struct ProjectSearch {
    pub query: String,
    pub results: Vec<SearchResult>,
    pub searching: bool,
}

impl ProjectSearch {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            results: Vec::new(),
            searching: false,
        }
    }

    /// Fast file-name search in the project root.
    pub fn search_files(&mut self, root: &Path) {
        self.results.clear();
        if self.query.len() < 2 || !root.is_dir() {
            return;
        }
        let q = self.query.to_lowercase();
        for entry in WalkDir::new(root)
            .max_depth(6)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.to_lowercase().contains(&q) {
                    self.results.push(SearchResult {
                        path: path.to_path_buf(),
                        line: None,
                        preview: name.to_string(),
                    });
                    if self.results.len() >= 50 {
                        break;
                    }
                }
            }
        }
    }

    /// Simple content search (text match) in source files.
    pub fn search_content(&mut self, root: &Path) {
        self.results.clear();
        if self.query.len() < 3 || !root.is_dir() {
            return;
        }
        let q = self.query.to_lowercase();
        for entry in WalkDir::new(root)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !matches!(
                ext,
                "rs" | "c"
                    | "cpp"
                    | "h"
                    | "hpp"
                    | "dart"
                    | "kt"
                    | "js"
                    | "ts"
                    | "py"
                    | "go"
                    | "cmake"
                    | "txt"
                    | "md"
            ) {
                continue;
            }
            if let Ok(content) = fs::read_to_string(path) {
                for (i, line) in content.lines().enumerate() {
                    if line.to_lowercase().contains(&q) {
                        self.results.push(SearchResult {
                            path: path.to_path_buf(),
                            line: Some(i + 1),
                            preview: line.trim().chars().take(80).collect(),
                        });
                        if self.results.len() >= 40 {
                            return;
                        }
                    }
                }
            }
        }
    }
}
