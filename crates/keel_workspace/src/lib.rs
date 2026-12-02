use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("workspace path does not exist: {0}")]
    NotFound(PathBuf),
    #[error("workspace path is not a directory: {0}")]
    NotDirectory(PathBuf),
    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid recents json at {path}: {source}")]
    InvalidJson {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workspace {
    pub root: PathBuf,
    pub name: String,
}

impl Workspace {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(WorkspaceError::NotFound(path.to_path_buf()));
        }
        if !path.is_dir() {
            return Err(WorkspaceError::NotDirectory(path.to_path_buf()));
        }
        let root = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let name = root
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("workspace")
            .to_string();
        Ok(Self { root, name })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentWorkspace {
    pub path: String,
    pub name: String,
    pub last_opened_unix_ms: u64,
    #[serde(default)]
    pub unavailable: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecentWorkspacesFile {
    #[serde(default)]
    pub recents: Vec<RecentWorkspace>,
}

#[derive(Debug, Clone, Default)]
pub struct RecentWorkspaces {
    path: Option<PathBuf>,
    entries: Vec<RecentWorkspace>,
}

impl RecentWorkspaces {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path,
            entries: Vec::new(),
        }
    }

    pub fn load(&mut self) -> Result<(), WorkspaceError> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if !path.exists() {
            self.entries.clear();
            return Ok(());
        }
        let text = fs::read_to_string(path).map_err(|source| WorkspaceError::Io {
            path: path.clone(),
            source,
        })?;
        match serde_json::from_str::<RecentWorkspacesFile>(&text) {
            Ok(file) => {
                self.entries = file.recents;
                self.refresh_availability();
                Ok(())
            }
            Err(_) => {
                // corrupt file: recover with empty
                self.entries.clear();
                Ok(())
            }
        }
    }

    pub fn save(&self) -> Result<(), WorkspaceError> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| WorkspaceError::Io {
                path: path.clone(),
                source,
            })?;
        }
        let file = RecentWorkspacesFile {
            recents: self.entries.clone(),
        };
        let text =
            serde_json::to_string_pretty(&file).map_err(|source| WorkspaceError::InvalidJson {
                path: path.clone(),
                source,
            })?;
        fs::write(path, text).map_err(|source| WorkspaceError::Io {
            path: path.clone(),
            source,
        })
    }

    pub fn add_or_touch(&mut self, workspace: &Workspace) {
        let now = now_ms();
        let path_str = workspace.root.to_string_lossy().to_string();
        self.entries.retain(|e| e.path != path_str);
        self.entries.insert(
            0,
            RecentWorkspace {
                path: path_str,
                name: workspace.name.clone(),
                last_opened_unix_ms: now,
                unavailable: false,
            },
        );
        self.refresh_availability();
    }

    pub fn remove(&mut self, path: &str) {
        self.entries.retain(|e| e.path != path);
    }

    pub fn entries(&self) -> &[RecentWorkspace] {
        &self.entries
    }

    pub fn refresh_availability(&mut self) {
        for e in &mut self.entries {
            e.unavailable = !Path::new(&e.path).is_dir();
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("keel_ws_{name}_{nanos}"));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn open_single_folder_workspace() {
        let dir = tmp_dir("open");
        let ws = Workspace::open(&dir).unwrap();
        assert_eq!(ws.root, dir.canonicalize().unwrap());
        assert!(!ws.name.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn recents_persist_and_dedupe() {
        let dir = tmp_dir("recent");
        let recents_path = dir.join("recents.json");
        let ws = Workspace::open(&dir).unwrap();
        let mut recents = RecentWorkspaces::new(Some(recents_path.clone()));
        recents.add_or_touch(&ws);
        recents.add_or_touch(&ws);
        assert_eq!(recents.entries().len(), 1);
        recents.save().unwrap();
        let mut loaded = RecentWorkspaces::new(Some(recents_path));
        loaded.load().unwrap();
        assert_eq!(loaded.entries().len(), 1);
        assert_eq!(loaded.entries()[0].name, ws.name);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_recent_marked_unavailable() {
        let dir = tmp_dir("missing");
        let recents_path = dir.join("recents.json");
        let gone = dir.join("gone");
        fs::create_dir_all(&gone).unwrap();
        let ws = Workspace::open(&gone).unwrap();
        let mut recents = RecentWorkspaces::new(Some(recents_path));
        recents.add_or_touch(&ws);
        fs::remove_dir_all(&gone).unwrap();
        recents.refresh_availability();
        assert!(recents.entries()[0].unavailable);
        let _ = fs::remove_dir_all(dir);
    }
}
