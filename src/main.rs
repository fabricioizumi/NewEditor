mod editor;
mod git_plugin;
mod highlighter;
mod language;
mod plugin;
mod terminal;
mod theme;

use editor::EditorState;
use eframe::egui;
use plugin::{GitPluginWrapper, PluginRegistry};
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
        }
    }
}

impl eframe::App for TreeEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply_theme(ctx, &self.state.theme);

        // Top menu bar
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open...").clicked() {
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
                    if let Some(plugin) = self.plugins.plugins.iter().find(|p| p.name() == "Git Integration") {
                        if let Some(wrapper) = plugin.as_any().downcast_ref::<GitPluginWrapper>() {
                            if let Some(branch) = wrapper.inner.current_branch() {
                                ui.label(format!("Branch: {branch}"));
                            }
                            for (path, status) in wrapper.inner.status().iter().take(8) {
                                ui.label(format!("{path}: {status}"));
                            }
                        }
                    }
                });
            });
        });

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
                self.state.buffer.render_highlighted(ui, &self.state.theme, &self.state.highlighter);
            });
        });
    }
}
