use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct FileNode {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub children: Vec<FileNode>,
    pub expanded: bool,
}

impl FileNode {
    pub fn from_path(path: &Path, depth: usize) -> Option<Self> {
        if depth > 8 {
            return None;
        }
        let name = path.file_name()?.to_str()?.to_string();
        if name.starts_with('.') && name != ".git" {
            return None;
        }
        if matches!(name.as_str(), "target" | "node_modules" | ".git") {
            return None;
        }

        let is_dir = path.is_dir();
        let mut children = Vec::new();
        if is_dir {
            if let Ok(entries) = fs::read_dir(path) {
                let mut dirs = Vec::new();
                let mut files = Vec::new();
                for entry in entries.flatten() {
                    let p = entry.path();
                    if let Some(node) = FileNode::from_path(&p, depth + 1) {
                        if node.is_dir {
                            dirs.push(node);
                        } else {
                            files.push(node);
                        }
                    }
                }
                dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
                children.extend(dirs);
                children.extend(files);
            }
        }

        Some(FileNode {
            path: path.to_path_buf(),
            name,
            is_dir,
            children,
            expanded: depth < 1,
        })
    }

    pub fn icon(&self) -> &'static str {
        if self.is_dir {
            return if self.expanded { "📂" } else { "📁" };
        }
        match self.path.extension().and_then(|e| e.to_str()).unwrap_or("") {
            "rs" => "🦀",
            "c" | "h" => "©️",
            "cpp" | "hpp" | "cc" | "cxx" => "➕",
            "dart" => "🎯",
            "kt" | "kts" => "🟪",
            "js" | "mjs" | "ts" | "tsx" => "🟨",
            "html" | "htm" => "🌐",
            "css" => "🎨",
            "json" => "📋",
            "toml" | "yaml" | "yml" => "⚙️",
            "md" => "📝",
            "py" => "🐍",
            "go" => "🐹",
            "sh" | "bash" => "🐚",
            "cmake" => "🔧",
            _ => {
                if self.name == "Makefile" || self.name == "CMakeLists.txt" {
                    "🔧"
                } else {
                    "📄"
                }
            }
        }
    }
}

pub struct FileExplorer {
    pub root: Option<FileNode>,
    pub root_path: Option<PathBuf>,
    pub filter: String,
}

impl FileExplorer {
    pub fn new() -> Self {
        Self {
            root: None,
            root_path: None,
            filter: String::new(),
        }
    }

    pub fn open_folder(&mut self, path: PathBuf) {
        if path.is_dir() {
            self.root = FileNode::from_path(&path, 0);
            self.root_path = Some(path);
            self.filter.clear();
        }
    }

    pub fn open_current_dir(&mut self) {
        if let Ok(cwd) = std::env::current_dir() {
            self.open_folder(cwd);
        }
    }

    pub fn open_folder_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.open_folder(path);
        }
    }
}
