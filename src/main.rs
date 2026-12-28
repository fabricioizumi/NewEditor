mod autocomplete;
mod editor;
mod explorer;
mod git_plugin;
mod highlighter;
mod language;
mod lsp;
mod plugin;
mod search;
mod terminal;
mod theme;

use autocomplete::Autocomplete;
use editor::EditorState;
use eframe::egui;
use explorer::FileExplorer;
use lsp::LspClient;
use plugin::{GitPluginWrapper, PluginRegistry};
use search::ProjectSearch;
use std::path::PathBuf;
use terminal::Terminal;

fn main() -> eframe::Result<()> {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_title("Tree Editor"),
        ..Default::default()
    };
    eframe::run_native(
        "tree-editor",
        options,
        Box::new(|cc| Ok(Box::new(TreeEditorApp::new(cc)))),
    )
}

struct TreeEditorApp {
    state: EditorState,
    plugins: PluginRegistry,
    open_file_path: String,
    terminal: Terminal,
    explorer: FileExplorer,
    show_explorer: bool,
    search: ProjectSearch,
    show_search: bool,
    lsp: LspClient,
    show_git_window: bool,
    git_repo_path: String,
    git_commit_message: String,
    git_new_branch: String,
}

impl TreeEditorApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut plugins = PluginRegistry::new();
        let git_plugin = GitPluginWrapper {
            inner: git_plugin::GitPlugin::new(),
        };
        plugins.register(Box::new(git_plugin));
        plugins.initialize_all();

        let state = EditorState::new();
        theme::apply_theme(&cc.egui_ctx, &state.theme);

        Self {
            state,
            plugins,
            open_file_path: String::new(),
            terminal: Terminal::new(),
            explorer: FileExplorer::new(),
            show_explorer: true,
            search: ProjectSearch::new(),
            show_search: false,
            lsp: LspClient::new(),
            show_git_window: false,
            git_repo_path: ".".into(),
            git_commit_message: String::new(),
            git_new_branch: String::new(),
        }
    }
}

impl TreeEditorApp {
    fn render_node(
        ui: &mut egui::Ui,
        node: &mut explorer::FileNode,
        filter: &str,
        state: &mut EditorState,
        plugins: &mut PluginRegistry,
    ) {
        let filter_lower = filter.to_lowercase();
        let name_matches = filter.is_empty() || node.name.to_lowercase().contains(&filter_lower);

        // For directories, show if any child matches or itself matches
        let mut show = name_matches;
        if node.is_dir && !filter.is_empty() {
            show = show || node.children.iter().any(|c| Self::node_matches(c, &filter_lower));
        }
        if !show {
            return;
        }

        let icon = node.icon();
        let label = format!("{icon} {}", node.name);

        let response = ui.selectable_label(false, label);
        if response.clicked() {
            if node.is_dir {
                node.expanded = !node.expanded;
            } else {
                match state.buffer.load_from_file(node.path.clone(), &state.registry) {
                    Ok(_) => {
                        state.status_message = format!("Opened {}", node.path.display());
                        plugins.on_file_open_all(node.path.to_str().unwrap_or(""));
                    }
                    Err(e) => state.status_message = format!("Open error: {e}"),
                }
            }
        }

        if node.is_dir && (node.expanded || !filter.is_empty()) {
            ui.indent(node.name.clone(), |ui| {
                for child in &mut node.children {
                    Self::render_node(ui, child, filter, state, plugins);
                }
            });
        }
    }

    fn node_matches(node: &explorer::FileNode, filter_lower: &str) -> bool {
        if node.name.to_lowercase().contains(filter_lower) {
            return true;
        }
        if node.is_dir {
            node.children.iter().any(|c| Self::node_matches(c, filter_lower))
        } else {
            false
        }
    }
}
impl TreeEditorApp {
    fn render_git_window(&mut self, ctx: &egui::Context) {
        if !self.show_git_window { return; }
        let mut open = self.show_git_window;
        egui::Window::new("Git")
            .open(&mut open)
            .default_width(620.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Repository:");
                    ui.text_edit_singleline(&mut self.git_repo_path);
                    if ui.button("Open").clicked() {
                        let result = self.plugins.plugins.iter_mut()
                            .find_map(|p| p.as_any_mut().downcast_mut::<GitPluginWrapper>())
                            .map(|git| git.inner.open_repo(std::path::Path::new(&self.git_repo_path)));
                        self.state.status_message = match result {
                            Some(Ok(())) => "Git repository opened".into(),
                            Some(Err(error)) => format!("Git error: {error}"),
                            None => "Git plugin is unavailable".into(),
                        };
                    }
                });

                let git = self.plugins.plugins.iter_mut()
                    .find_map(|p| p.as_any_mut().downcast_mut::<GitPluginWrapper>());
                let Some(git) = git else {
                    ui.label("Git integration is unavailable.");
                    return;
                };
                let git = &mut git.inner;
                if let Some(path) = git.repository_path() {
                    ui.small(path.display().to_string());
                } else {
                    ui.label("No repository open. Enter a repository path above.");
                    return;
                }
                ui.separator();

                ui.horizontal(|ui| {
                    ui.label(format!("Branch: {}", git.current_branch().unwrap_or_else(|| "(detached)".into())));
                    egui::ComboBox::from_id_salt("git_branch_picker")
                        .selected_text("Switch branch")
                        .show_ui(ui, |ui| {
                            for branch in git.branches() {
                                if ui.selectable_label(false, &branch).clicked() {
                                    match git.checkout_branch(&branch) {
                                        Ok(()) => self.state.status_message = format!("Switched to {branch}"),
                                        Err(error) => self.state.status_message = format!("Git checkout error: {error}"),
                                    }
                                }
                            }
                        });
                    ui.text_edit_singleline(&mut self.git_new_branch);
                    if ui.button("New branch").clicked() {
                        let name = self.git_new_branch.trim().to_owned();
                        if name.is_empty() {
                            self.state.status_message = "Enter a branch name".into();
                        } else {
                            match git.create_branch(&name) {
                                Ok(()) => { self.state.status_message = format!("Created branch {name}"); self.git_new_branch.clear(); }
                                Err(error) => self.state.status_message = format!("Git branch error: {error}"),
                            }
                        }
                    }
                });

                ui.horizontal(|ui| {
                    if ui.button("Stage all").clicked() {
                        self.state.status_message = match git.add_all() {
                            Ok(()) => "All changes staged".into(),
                            Err(error) => format!("Git stage error: {error}"),
                        };
                    }
                    if ui.button("Unstage all").clicked() {
                        let staged: Vec<_> = git.status().into_iter().filter(|(_, code)| code.starts_with(['A', 'M', 'D', 'R', 'C', 'U'])).map(|(path, _)| path).collect();
                        let mut error = None;
                        for path in staged {
                            if let Err(e) = git.unstage_path(&path) { error = Some(e.to_string()); break; }
                        }
                        self.state.status_message = error.map(|e| format!("Git unstage error: {e}")).unwrap_or_else(|| "Staged changes cleared".into());
                    }
                    if ui.button("Pull (fast-forward)").clicked() {
                        self.state.status_message = match git.pull() {
                            Ok(()) => "Pull completed".into(),
                            Err(error) => format!("Git pull error: {error}"),
                        };
                    }
                    if ui.button("Push").clicked() {
                        self.state.status_message = match git.push() {
                            Ok(()) => "Push completed".into(),
                            Err(error) => format!("Git push error: {error}"),
                        };
                    }
                });

                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.git_commit_message);
                    if ui.button("Commit staged").clicked() {
                        self.state.status_message = match git.commit(&self.git_commit_message) {
                            Ok(()) => { self.git_commit_message.clear(); "Commit created".into() },
                            Err(error) => format!("Git commit error: {error}"),
                        };
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong("Changes");
                    ui.label("Index / worktree");
                });
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    let statuses = git.status();
                    if statuses.is_empty() {
                        ui.label("Working tree clean");
                    }
                    for (path, code) in statuses {
                        ui.horizontal(|ui| {
                            ui.monospace(&code);
                            ui.label(&path);
                            if code.chars().next().unwrap_or(' ') == ' ' || code.chars().nth(1).unwrap_or(' ') != ' ' {
                                if ui.small_button("Stage").clicked() {
                                    self.state.status_message = match git.stage_path(&path) {
                                        Ok(()) => format!("Staged {path}"),
                                        Err(error) => format!("Git stage error: {error}"),
                                    };
                                }
                            }
                            if code.chars().next().unwrap_or(' ') != ' ' {
                                if ui.small_button("Unstage").clicked() {
                                    self.state.status_message = match git.unstage_path(&path) {
                                        Ok(()) => format!("Unstaged {path}"),
                                        Err(error) => format!("Git unstage error: {error}"),
                                    };
                                }
                            }
                        });
                    }
                });
            });
        self.show_git_window = open;
    }
}

impl eframe::App for TreeEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply_theme(ctx, &self.state.theme);

        // Top menu bar
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open Folder...").clicked() {
                        self.explorer.open_folder_dialog();
                        if self.explorer.root_path.is_some() {
                            self.state.status_message = "Folder opened".into();
                        }
                        ui.close_menu();
                    }
                    if ui.button("Save").clicked() {
                        match self.state.buffer.save() {
                            Ok(_) => self.state.status_message = "Saved".into(),
                            Err(e) => self.state.status_message = format!("Save error: {e}"),
                        }
                    }
                    if ui.button("Exit").clicked() {
                        std::process::exit(0);
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_explorer, "Explorer");
                    ui.checkbox(&mut self.show_search, "Search");
                    ui.checkbox(&mut self.state.show_terminal, "Terminal");
                    ui.checkbox(&mut self.state.show_preview, "Mobile/Web Preview");
                });
                ui.menu_button("Theme", |ui| {
                    for theme in &self.state.themes {
                        if ui.button(&theme.name).clicked() {
                            self.state.theme = theme.clone();
                            theme::apply_theme(ctx, &self.state.theme);
                            ui.close_menu();
                        }
                    }
                });
                ui.menu_button("Git", |ui| {
                    if ui.button("Open Git window").clicked() {
                        self.show_git_window = true;
                        ui.close_menu();
                    }
                    if let Some(branch) = self.plugins.plugins.iter().find_map(|p| p.as_any().downcast_ref::<GitPluginWrapper>().and_then(|g| g.inner.current_branch())) {
                        ui.label(format!("Branch: {branch}"));
                    } else {
                        ui.label("No repository detected");
                    }
                });
            });
        });

        self.render_git_window(ctx);

        // Bottom status bar
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.state.status_message);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(path) = &self.state.buffer.path {
                        ui.label(path.display().to_string());
                    }
                    if self.state.buffer.dirty {
                        ui.label("Modified");
                    }
                });
            });
        });

        // Optional bottom terminal
        if self.state.show_terminal {
            egui::TopBottomPanel::bottom("terminal_panel")
                .resizable(true)
                .default_height(200.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Terminal");
                        if ui.button("Clear").clicked() {
                            self.terminal.clear();
                        }
                    });
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            let output = self.terminal.output.lock().unwrap();
                            ui.label(egui::RichText::new(output.as_str()).monospace());
                        });
                    ui.horizontal(|ui| {
                        ui.label("$");
                        let response = ui.text_edit_singleline(&mut self.terminal.input);
                        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            let cmd = self.terminal.input.clone();
                            if !cmd.trim().is_empty() {
                                self.terminal.send_input(&cmd);
                                self.terminal.input.clear();
                            }
                        }
                    });
                });
        }

        // Optional side preview for web / mobile testing
        if self.state.show_preview {
            egui::SidePanel::right("preview")
                .resizable(true)
                .default_width(420.0)
                .show(ctx, |ui| {
                    ui.heading("Preview / Emulation");
                    ui.label("Web (HTML / JS / TS):");
                    if ui.button("Open current file in Browser").clicked() {
                        if let Some(path) = &self.state.buffer.path {
                            let _ = open::that(path);
                        }
                    }
                    if ui.button("Open index.html if present").clicked() {
                        let _ = open::that("index.html");
                    }
                    ui.separator();
                    ui.label("Mobile (Flutter / Dart / Kotlin / Android):");
                    ui.small("Requires Flutter SDK and/or Android Emulator installed.");
                    if ui.button("flutter devices").clicked() {
                        self.terminal.send_input("flutter devices");
                    }
                    if ui.button("flutter run").clicked() {
                        self.terminal.send_input("flutter run");
                    }
                    if ui.button("adb devices").clicked() {
                        self.terminal.send_input("adb devices");
                    }
                    if ui.button("adb shell").clicked() {
                        self.terminal.send_input("adb shell");
                    }
                    ui.separator();
                    ui.small("Tip: use the terminal below for full interactive sessions. Device emulation runs externally and can be controlled from here.");
                });
        }

        // Left file explorer (VS Code style)
        if self.show_explorer {
            egui::SidePanel::left("explorer")
                .resizable(true)
                .default_width(260.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Explorer");
                        if ui.button("Open").clicked() {
                            self.explorer.open_folder_dialog();
                        }
                        if ui.button("Refresh").clicked() {
                            if let Some(p) = self.explorer.root_path.clone() {
                                self.explorer.open_folder(p);
                            } else {
                                self.explorer.open_current_dir();
                            }
                        }
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("🔍");
                        ui.text_edit_singleline(&mut self.explorer.filter);
                    });
                    ui.separator();

                    if self.explorer.root.is_none() {
                        if ui.button("Open Current Folder").clicked() {
                            self.explorer.open_current_dir();
                        }
                    }

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if let Some(root) = &mut self.explorer.root {
                            Self::render_node(ui, root, &self.explorer.filter, &mut self.state, &mut self.plugins);
                        }
                    });
                });
        }

        // Search panel (file names + content)
        if self.show_search {
            egui::SidePanel::left("search")
                .resizable(true)
                .default_width(320.0)
                .show(ctx, |ui| {
                    ui.heading("Search");
                    ui.horizontal(|ui| {
                        ui.label("🔍");
                        let changed = ui.text_edit_singleline(&mut self.search.query).changed();
                        if changed && !self.search.query.is_empty() {
                            if let Some(root) = &self.explorer.root_path {
                                self.search.search_files(root);
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Files").clicked() {
                            if let Some(root) = &self.explorer.root_path {
                                self.search.search_files(root);
                            }
                        }
                        if ui.button("Content").clicked() {
                            if let Some(root) = &self.explorer.root_path {
                                self.search.search_content(root);
                            }
                        }
                    });
                    ui.separator();

                    // LSP status
                    let lang = self.state.buffer.language.as_deref().unwrap_or("");
                    ui.small(self.lsp.status_message(lang));

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for result in &self.search.results {
                            let label = if let Some(line) = result.line {
                                format!("{}:{}  {}", result.path.display(), line, result.preview)
                            } else {
                                result.path.display().to_string()
                            };
                            if ui.selectable_label(false, label).clicked() {
                                if let Ok(_) = self.state.buffer.load_from_file(result.path.clone(), &self.state.registry) {
                                    self.state.status_message = format!("Opened {}", result.path.display());
                                    self.plugins.on_file_open_all(result.path.to_str().unwrap_or(""));
                                }
                            }
                        }
                    });
                });
        }

        // Main editor area
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("File:");
                ui.text_edit_singleline(&mut self.open_file_path);
                if ui.button("Open").clicked() && !self.open_file_path.is_empty() {
                    let path = PathBuf::from(&self.open_file_path);
                    match self.state.buffer.load_from_file(path.clone(), &self.state.registry) {
                        Ok(_) => {
                            self.state.status_message = format!("Opened {}", path.display());
                            self.plugins.on_file_open_all(path.to_str().unwrap_or(""));
                        }
                        Err(e) => self.state.status_message = format!("Open error: {e}"),
                    }
                }
            });
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                let editor_response = self.state.buffer.render_editable(ui, &self.state.theme, &self.state.highlighter);

                // Contextual autocomplete
                let lang = self.state.buffer.language.as_deref().unwrap_or("");
                let text = self.state.buffer.content();
                let last_word = text
                    .split_whitespace()
                    .last()
                    .unwrap_or("")
                    .trim_matches(|c: char| !c.is_alphanumeric() && c != '_');
                if editor_response.has_focus() && self.state.buffer.language.is_some() && last_word.len() >= 2 {
                    let mut parser = self.state.registry.get_parser(
                        self.state.buffer.path.as_ref().and_then(|p| p.to_str()).unwrap_or("")
                    );
                    let suggestions = self.state.autocomplete.suggestions(
                        lang,
                        last_word,
                        &text,
                        parser.as_mut(),
                    );
                    if !suggestions.is_empty() {
                        ui.separator();
                        ui.small("Suggestions (click to insert):");
                        ui.horizontal_wrapped(|ui| {
                            for sug in suggestions {
                                if ui.small_button(&sug).clicked() {
                                    let mut current = self.state.buffer.content();
                                    if let Some(pos) = current.rfind(last_word) {
                                        current.replace_range(pos.., &sug);
                                        self.state.buffer.rope = ropey::Rope::from_str(&current);
                                        self.state.buffer.dirty = true;
                                    }
                                }
                            }
                        });
                    }
                }
            });
        });
    }
}
