use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("failed to read settings file {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid JSON in settings file {path}: {source}")]
    InvalidJson {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("failed to write settings file {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to serialize settings: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Default)]
pub struct SettingsStore {
    user_path: Option<PathBuf>,
    workspace_path: Option<PathBuf>,
    user: Map<String, Value>,
    workspace: Map<String, Value>,
    merged: Map<String, Value>,
}

impl SettingsStore {
    pub fn new(user_path: Option<PathBuf>, workspace_path: Option<PathBuf>) -> Self {
        let mut store = Self {
            user_path,
            workspace_path,
            user: Map::new(),
            workspace: Map::new(),
            merged: Map::new(),
        };
        store.recompute_merged();
        store
    }

    pub fn load(&mut self) -> Result<(), SettingsError> {
        if let Some(path) = self.user_path.clone() {
            match load_map(&path)? {
                Some(map) => self.user = map,
                None => self.user = Map::new(),
            }
        }
        if let Some(path) = self.workspace_path.clone() {
            match load_map(&path)? {
                Some(map) => self.workspace = map,
                None => self.workspace = Map::new(),
            }
        }
        self.recompute_merged();
        Ok(())
    }

    pub fn load_user_keep_last_good(&mut self) -> Result<(), SettingsError> {
        if let Some(path) = self.user_path.clone() {
            match load_map(&path) {
                Ok(Some(map)) => {
                    self.user = map;
                    self.recompute_merged();
                }
                Ok(None) => {
                    self.user = Map::new();
                    self.recompute_merged();
                }
                Err(e) => return Err(e), // keep last good in memory
            }
        }
        Ok(())
    }

    pub fn load_workspace_keep_last_good(&mut self) -> Result<(), SettingsError> {
        if let Some(path) = self.workspace_path.clone() {
            match load_map(&path) {
                Ok(Some(map)) => {
                    self.workspace = map;
                    self.recompute_merged();
                }
                Ok(None) => {
                    self.workspace = Map::new();
                    self.recompute_merged();
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub fn merged(&self) -> &Map<String, Value> {
        &self.merged
    }

    pub fn user(&self) -> &Map<String, Value> {
        &self.user
    }

    pub fn workspace(&self) -> &Map<String, Value> {
        &self.workspace
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.merged.get(key)
    }

    pub fn set_user(&mut self, key: impl Into<String>, value: Value) {
        self.user.insert(key.into(), value);
        self.recompute_merged();
    }

    pub fn set_workspace(&mut self, key: impl Into<String>, value: Value) {
        self.workspace.insert(key.into(), value);
        self.recompute_merged();
    }

    pub fn remove_user(&mut self, key: &str) -> Option<Value> {
        let v = self.user.remove(key);
        self.recompute_merged();
        v
    }

    pub fn save_user(&self) -> Result<(), SettingsError> {
        let Some(path) = &self.user_path else {
            return Ok(());
        };
        save_map(path, &self.user)
    }

    pub fn save_workspace(&self) -> Result<(), SettingsError> {
        let Some(path) = &self.workspace_path else {
            return Ok(());
        };
        save_map(path, &self.workspace)
    }

    fn recompute_merged(&mut self) {
        let mut merged = self.user.clone();
        for (k, v) in &self.workspace {
            let merged_v = match merged.get(k) {
                Some(base) => merge_values(Some(base.clone()), v.clone()),
                None => v.clone(),
            };
            merged.insert(k.clone(), merged_v);
        }
        self.merged = merged;
    }
}

fn merge_values(base: Option<Value>, override_v: Value) -> Value {
    match (base, override_v) {
        (Some(Value::Object(mut b)), Value::Object(o)) => {
            for (k, v) in o {
                let bv = b.remove(&k);
                b.insert(k, merge_values(bv, v));
            }
            Value::Object(b)
        }
        (_, o) => o,
    }
}

fn load_map(path: &Path) -> Result<Option<Map<String, Value>>, SettingsError> {
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|source| SettingsError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let value: Value =
        serde_json::from_str(&text).map_err(|source| SettingsError::InvalidJson {
            path: path.to_path_buf(),
            source,
        })?;
    match value {
        Value::Object(map) => Ok(Some(map)),
        _ => Err(SettingsError::InvalidJson {
            path: path.to_path_buf(),
            source: serde_json::from_str::<Map<String, Value>>("[]").unwrap_err(),
        }),
    }
}

fn save_map(path: &Path, map: &Map<String, Value>) -> Result<(), SettingsError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| SettingsError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let text = serde_json::to_string_pretty(&Value::Object(map.clone()))?;
    fs::write(path, text).map_err(|source| SettingsError::Write {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("keel_settings_{name}_{nanos}.json"))
    }

    #[test]
    fn settings_round_trip_preserves_unknown_keys() {
        let path = tmp("rt");
        let mut store = SettingsStore::new(Some(path.clone()), None);
        store.set_user("known", Value::from("value"));
        store
            .user
            .insert("unknown.custom".to_string(), Value::from(42));
        store.recompute_merged();
        store.save_user().unwrap();

        let mut loaded = SettingsStore::new(Some(path.clone()), None);
        loaded.load().unwrap();
        assert_eq!(loaded.get("known"), Some(&Value::from("value")));
        assert_eq!(loaded.get("unknown.custom"), Some(&Value::from(42)));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn workspace_overrides_user() {
        let user = tmp("user");
        let ws = tmp("ws");
        fs::write(&user, r#"{"theme":"dark","fontSize":14,"extra":true}"#).unwrap();
        fs::write(&ws, r#"{"theme":"light"}"#).unwrap();
        let mut store = SettingsStore::new(Some(user.clone()), Some(ws.clone()));
        store.load().unwrap();
        assert_eq!(store.get("theme"), Some(&Value::from("light")));
        assert_eq!(store.get("fontSize"), Some(&Value::from(14)));
        assert_eq!(store.get("extra"), Some(&Value::from(true)));
        let _ = fs::remove_file(user);
        let _ = fs::remove_file(ws);
    }

    #[test]
    fn invalid_json_returns_error_and_keeps_last_good() {
        let path = tmp("bad");
        fs::write(&path, r#"{"theme":"dark"}"#).unwrap();
        let mut store = SettingsStore::new(Some(path.clone()), None);
        store.load().unwrap();
        assert_eq!(store.get("theme"), Some(&Value::from("dark")));
        fs::write(&path, "{not json").unwrap();
        let err = store.load_user_keep_last_good().unwrap_err();
        assert!(matches!(err, SettingsError::InvalidJson { .. }));
        assert_eq!(store.get("theme"), Some(&Value::from("dark")));
        let _ = fs::remove_file(path);
    }
}
