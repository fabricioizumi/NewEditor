use std::any::Any;

/// Simple plugin trait. Plugins can register languages, commands, UI panels, etc.
pub trait Plugin: Send {
    fn name(&self) -> &str;
    fn initialize(&mut self);
    fn on_file_open(&mut self, path: &str);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

pub struct PluginRegistry {
    pub plugins: Vec<Box<dyn Plugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn initialize_all(&mut self) {
        for p in &mut self.plugins {
            p.initialize();
        }
    }

    pub fn on_file_open_all(&mut self, path: &str) {
        for p in &mut self.plugins {
            p.on_file_open(path);
        }
    }
}

// Example native plugin wrapper for Git
pub struct GitPluginWrapper {
    pub inner: super::git_plugin::GitPlugin,
}

impl Plugin for GitPluginWrapper {
    fn name(&self) -> &str {
        "Git Integration"
    }

    fn initialize(&mut self) {
        // Try to open repo in current dir
        let _ = self.inner.open_repo(std::path::Path::new("."));
    }

    fn on_file_open(&mut self, path: &str) {
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = self.inner.open_repo(parent);
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
