use git2::{BranchType, Repository, Signature, Status};
use std::path::{Path, PathBuf};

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
                    let s = entry.status();
                    let index = if s.contains(Status::INDEX_NEW) {
                        "A"
                    } else if s.contains(Status::INDEX_MODIFIED) {
                        "M"
                    } else if s.contains(Status::INDEX_DELETED) {
                        "D"
                    } else if s.contains(Status::INDEX_RENAMED) {
                        "R"
                    } else if s.contains(Status::INDEX_TYPECHANGE) {
                        "T"
                    } else {
                        " "
                    };
                    let worktree = if s.contains(Status::WT_NEW) {
                        "?"
                    } else if s.contains(Status::WT_MODIFIED) {
                        "M"
                    } else if s.contains(Status::WT_DELETED) {
                        "D"
                    } else if s.contains(Status::WT_RENAMED) {
                        "R"
                    } else if s.contains(Status::WT_TYPECHANGE) {
                        "T"
                    } else {
                        " "
                    };
                    results.push((path, format!("{index}{worktree}")));
                }
            }
        }
        results
    }

    pub fn current_branch(&self) -> Option<String> {
        self.repo.as_ref().and_then(|repo| {
            repo.head()
                .ok()
                .and_then(|head| head.shorthand().map(|s| s.to_string()))
        })
    }

    pub fn repository_path(&self) -> Option<PathBuf> {
        self.repo
            .as_ref()
            .and_then(|repo| repo.workdir().map(Path::to_path_buf))
    }

    pub fn branches(&self) -> Vec<String> {
        self.repo
            .as_ref()
            .and_then(|repo| repo.branches(Some(BranchType::Local)).ok())
            .map(|branches| {
                branches
                    .filter_map(Result::ok)
                    .filter_map(|(branch, _)| branch.name().ok().flatten().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn stage_path(&self, path: &str) -> Result<(), git2::Error> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| git2::Error::from_str("No Git repository is open"))?;
        let mut index = repo.index()?;
        let file = Path::new(path);
        if repo
            .workdir()
            .map(|root| root.join(file).exists())
            .unwrap_or(false)
        {
            index.add_path(file)?;
        } else {
            index.remove_path(file)?;
        }
        index.write()
    }

    pub fn unstage_path(&self, path: &str) -> Result<(), git2::Error> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| git2::Error::from_str("No Git repository is open"))?;
        let mut index = repo.index()?;
        let file = Path::new(path);
        if repo.head().is_ok() {
            let head = repo.head()?.peel_to_commit()?;
            if head.tree()?.get_path(file).is_ok() {
                repo.reset_default(Some(head.as_object()), [file])?;
            } else {
                index.remove_path(file)?;
                index.write()?;
            }
        } else {
            let _ = index.remove_path(file);
            index.write()?;
        }
        Ok(())
    }

    pub fn add_all(&self) -> Result<(), git2::Error> {
        if let Some(repo) = &self.repo {
            let mut index = repo.index()?;
            index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
            index.write()?;
        }
        Ok(())
    }

    pub fn commit(&self, message: &str) -> Result<(), git2::Error> {
        if message.trim().is_empty() {
            return Err(git2::Error::from_str("Commit message cannot be empty"));
        }
        if let Some(repo) = &self.repo {
            let has_staged_changes = repo.statuses(None)?.iter().any(|entry| {
                let status = entry.status();
                status.intersects(
                    Status::INDEX_NEW
                        | Status::INDEX_MODIFIED
                        | Status::INDEX_DELETED
                        | Status::INDEX_RENAMED
                        | Status::INDEX_TYPECHANGE,
                )
            });
            if !has_staged_changes {
                return Err(git2::Error::from_str(
                    "There are no staged changes to commit",
                ));
            }
            let mut index = repo.index()?;
            let tree_id = index.write_tree()?;
            let tree = repo.find_tree(tree_id)?;
            let sig = repo
                .signature()
                .or_else(|_| Signature::now("Tree Editor", "editor@local"))?;
            let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
            let parents = parent.as_ref().map(|c| vec![c]).unwrap_or_default();
            repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)?;
        }
        Ok(())
    }

    pub fn create_branch(&self, name: &str) -> Result<(), git2::Error> {
        if let Some(repo) = &self.repo {
            let head = repo.head()?.peel_to_commit()?;
            repo.branch(name, &head, false)?;
        }
        Ok(())
    }

    pub fn checkout_branch(&self, name: &str) -> Result<(), git2::Error> {
        if let Some(repo) = &self.repo {
            let obj = repo.revparse_single(&format!("refs/heads/{}", name))?;
            repo.checkout_tree(&obj, Some(git2::build::CheckoutBuilder::default().safe()))?;
            repo.set_head(&format!("refs/heads/{}", name))?;
        }
        Ok(())
    }

    pub fn push(&self) -> Result<(), git2::Error> {
        if let Some(repo) = &self.repo {
            let mut remote = repo.find_remote("origin")?;
            let branch = self
                .current_branch()
                .ok_or_else(|| git2::Error::from_str("No current branch"))?;
            let refspec = format!("refs/heads/{branch}:refs/heads/{branch}");
            remote.push(&[&refspec], None)?;
        }
        Ok(())
    }

    pub fn pull(&self) -> Result<(), git2::Error> {
        if let Some(repo) = &self.repo {
            let branch = self
                .current_branch()
                .ok_or_else(|| git2::Error::from_str("No current branch"))?;
            let mut remote = repo.find_remote("origin")?;
            let refspec = format!("+refs/heads/{branch}:refs/remotes/origin/{branch}");
            remote.fetch(&[&refspec], None, None)?;
            let upstream = repo.find_reference(&format!("refs/remotes/origin/{branch}"))?;
            let upstream_oid = upstream
                .target()
                .ok_or_else(|| git2::Error::from_str("Remote branch has no target"))?;
            let head = repo.head()?;
            let local_oid = head
                .target()
                .ok_or_else(|| git2::Error::from_str("HEAD has no target"))?;
            if repo.graph_descendant_of(local_oid, upstream_oid)? {
                return Ok(());
            }
            if !repo.graph_descendant_of(upstream_oid, local_oid)? {
                return Err(git2::Error::from_str(
                    "Branches diverged; resolve the merge in a terminal",
                ));
            }
            let mut local = repo.find_reference(&format!("refs/heads/{branch}"))?;
            local.set_target(upstream_oid, "Fast-forward after pull")?;
            repo.set_head(&format!("refs/heads/{branch}"))?;
            repo.checkout_head(Some(git2::build::CheckoutBuilder::default().safe()))?;
        }
        Ok(())
    }
}
