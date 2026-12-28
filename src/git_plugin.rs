use git2::{Repository, Status};
use std::path::Path;

pub struct GitPlugin {
    repo: Option<Repository>,
}

impl GitPlugin {
    pub fn new() -> Self {
        Self { repo: None }
    }

    pub fn open_repo(&mut self, path: &Path) -> Result<(), git2::Error> {
        match Repository::discover(path) {
            Ok(repo) => {
                self.repo = Some(repo);
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    pub fn status(&self) -> Vec<(String, String)> {
        let mut results = Vec::new();
        if let Some(repo) = &self.repo {
            if let Ok(statuses) = repo.statuses(None) {
                for entry in statuses.iter() {
                    let path = entry.path().unwrap_or("").to_string();
                    let status = match entry.status() {
                        s if s.contains(Status::WT_NEW) => "Untracked",
                        s if s.contains(Status::WT_MODIFIED) => "Modified",
                        s if s.contains(Status::WT_DELETED) => "Deleted",
                        s if s.contains(Status::INDEX_NEW) => "Staged New",
                        s if s.contains(Status::INDEX_MODIFIED) => "Staged Modified",
                        _ => "Unknown",
                    };
                    results.push((path, status.to_string()));
                }
            }
        }
        results
    }

    pub fn current_branch(&self) -> Option<String> {
        self.repo.as_ref().and_then(|repo| {
            repo.head().ok().and_then(|head| {
                head.shorthand().map(|s| s.to_string())
            })
        })
    }
}
