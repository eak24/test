//! Persistence behind a trait. The core only knows `Storage`; implementations (in-memory,
//! filesystem, S3, browser localStorage via the JS bridge) live at the edges.
use crate::model::Project;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ProjectMeta {
    pub id: String,
    pub name: String,
    pub rev: u64,
    pub address: String,
}

#[derive(Debug)]
pub enum StoreError {
    NotFound(String),
    /// Optimistic concurrency failure: someone saved a newer revision.
    Conflict { expected: u64, actual: u64 },
    Io(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::NotFound(s) => write!(f, "not found: {s}"),
            StoreError::Conflict { expected, actual } => write!(f, "revision conflict: you have rev {expected}, store has rev {actual}; reload and retry"),
            StoreError::Io(s) => write!(f, "storage error: {s}"),
        }
    }
}
impl std::error::Error for StoreError {}

/// Project and blob storage. Implementations must be safe to share across threads.
pub trait Storage: Send + Sync {
    fn list(&self) -> Result<Vec<ProjectMeta>, StoreError>;
    fn load(&self, id: &str) -> Result<Project, StoreError>;
    /// Save a project. `base_rev` is the revision the caller started from; the store must
    /// reject (Conflict) if the stored revision differs, unless the project is new (None).
    fn save(&self, p: &Project, base_rev: Option<u64>) -> Result<(), StoreError>;
    fn delete(&self, id: &str) -> Result<(), StoreError>;
    fn put_blob(&self, project: &str, key: &str, bytes: &[u8], mime: &str) -> Result<(), StoreError>;
    fn get_blob(&self, project: &str, key: &str) -> Result<(Vec<u8>, String), StoreError>;
}

pub fn meta_of(p: &Project) -> ProjectMeta {
    ProjectMeta { id: p.id.clone(), name: p.name.clone(), rev: p.rev, address: p.address.clone() }
}

#[derive(Default)]
pub struct MemoryStorage {
    projects: Mutex<BTreeMap<String, String>>,
    blobs: Mutex<BTreeMap<String, (Vec<u8>, String)>>,
}

impl MemoryStorage {
    pub fn new() -> Self { Self::default() }
}

impl Storage for MemoryStorage {
    fn list(&self) -> Result<Vec<ProjectMeta>, StoreError> {
        let m = self.projects.lock().unwrap();
        Ok(m.values().filter_map(|s| serde_json::from_str::<Project>(s).ok()).map(|p| meta_of(&p)).collect())
    }
    fn load(&self, id: &str) -> Result<Project, StoreError> {
        let m = self.projects.lock().unwrap();
        let s = m.get(id).ok_or_else(|| StoreError::NotFound(id.into()))?;
        serde_json::from_str(s).map_err(|e| StoreError::Io(e.to_string()))
    }
    fn save(&self, p: &Project, base_rev: Option<u64>) -> Result<(), StoreError> {
        let mut m = self.projects.lock().unwrap();
        if let (Some(base), Some(cur)) = (base_rev, m.get(&p.id)) {
            let actual = serde_json::from_str::<Project>(cur).map(|x| x.rev).unwrap_or(0);
            if actual != base { return Err(StoreError::Conflict { expected: base, actual }); }
        }
        m.insert(p.id.clone(), serde_json::to_string(p).map_err(|e| StoreError::Io(e.to_string()))?);
        Ok(())
    }
    fn delete(&self, id: &str) -> Result<(), StoreError> {
        self.projects.lock().unwrap().remove(id).map(|_| ()).ok_or_else(|| StoreError::NotFound(id.into()))
    }
    fn put_blob(&self, project: &str, key: &str, bytes: &[u8], mime: &str) -> Result<(), StoreError> {
        self.blobs.lock().unwrap().insert(format!("{project}/{key}"), (bytes.to_vec(), mime.into()));
        Ok(())
    }
    fn get_blob(&self, project: &str, key: &str) -> Result<(Vec<u8>, String), StoreError> {
        self.blobs.lock().unwrap().get(&format!("{project}/{key}")).cloned().ok_or_else(|| StoreError::NotFound(key.into()))
    }
}

/// A key that is safe to use as a file name / object key segment.
pub fn safe_key(k: &str) -> bool {
    !k.is_empty() && k.len() < 200 && !k.contains("..") && k.split('/').all(|seg| !seg.is_empty() && seg != ".") && !k.starts_with('/') && k.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
}

/// A project id: lowercase-ish slug, never `.`/`..`, no separators.
pub fn safe_id(k: &str) -> bool {
    let b = k.as_bytes();
    !b.is_empty() && b.len() <= 64 && b[0].is_ascii_alphanumeric() && b.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
