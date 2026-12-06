//! Storage implementations behind `bpm_core::storage::Storage`: filesystem (default) and S3 (feature `s3`).
use bpm_core::model::Project;
use bpm_core::storage::{meta_of, safe_key, ProjectMeta, Storage, StoreError};
use std::fs;
use std::path::{Path, PathBuf};

pub struct FsStorage {
    root: PathBuf,
}

impl FsStorage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        let _ = fs::create_dir_all(&root);
        FsStorage { root }
    }
    fn dir(&self, id: &str) -> Result<PathBuf, StoreError> {
        if !safe_key(id) || id.contains('/') {
            return Err(StoreError::Io(format!("invalid project id '{id}'")));
        }
        Ok(self.root.join(id))
    }
}

fn io<E: std::fmt::Display>(e: E) -> StoreError { StoreError::Io(e.to_string()) }

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(io)?; }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(io)?;
    fs::rename(&tmp, path).map_err(io)
}

impl Storage for FsStorage {
    fn list(&self) -> Result<Vec<ProjectMeta>, StoreError> {
        let mut out = vec![];
        for e in fs::read_dir(&self.root).map_err(io)? {
            let e = e.map_err(io)?;
            let f = e.path().join("project.json");
            if f.exists() {
                if let Ok(s) = fs::read_to_string(&f) {
                    if let Ok(p) = serde_json::from_str::<Project>(&s) { out.push(meta_of(&p)); }
                }
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }
    fn load(&self, id: &str) -> Result<Project, StoreError> {
        let f = self.dir(id)?.join("project.json");
        let s = fs::read_to_string(&f).map_err(|_| StoreError::NotFound(id.into()))?;
        serde_json::from_str(&s).map_err(io)
    }
    fn save(&self, p: &Project, base_rev: Option<u64>) -> Result<(), StoreError> {
        let d = self.dir(&p.id)?;
        if let Some(base) = base_rev {
            if let Ok(cur) = self.load(&p.id) {
                if cur.rev != base { return Err(StoreError::Conflict { expected: base, actual: cur.rev }); }
            }
        }
        let json = serde_json::to_vec_pretty(p).map_err(io)?;
        write_atomic(&d.join("project.json"), &json)?;
        // immutable snapshot per revision (cheap versioning); prune old ones
        let snaps = d.join("snapshots");
        write_atomic(&snaps.join(format!("{:08}.json", p.rev)), &json)?;
        if let Ok(rd) = fs::read_dir(&snaps) {
            let mut names: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            names.sort();
            if names.len() > 300 { for old in &names[..names.len() - 300] { let _ = fs::remove_file(old); } }
        }
        Ok(())
    }
    fn delete(&self, id: &str) -> Result<(), StoreError> {
        let d = self.dir(id)?;
        if !d.exists() { return Err(StoreError::NotFound(id.into())); }
        fs::remove_dir_all(d).map_err(io)
    }
    fn put_blob(&self, project: &str, key: &str, bytes: &[u8], mime: &str) -> Result<(), StoreError> {
        if !safe_key(key) { return Err(StoreError::Io("invalid blob key".into())); }
        let f = self.dir(project)?.join("blobs").join(key);
        write_atomic(&f, bytes)?;
        write_atomic(&f.with_extension("mime~"), mime.as_bytes())
    }
    fn get_blob(&self, project: &str, key: &str) -> Result<(Vec<u8>, String), StoreError> {
        if !safe_key(key) { return Err(StoreError::Io("invalid blob key".into())); }
        let f = self.dir(project)?.join("blobs").join(key);
        let b = fs::read(&f).map_err(|_| StoreError::NotFound(key.into()))?;
        let m = fs::read_to_string(f.with_extension("mime~")).unwrap_or_else(|_| "application/octet-stream".into());
        Ok((b, m))
    }
}

#[cfg(feature = "s3")]
pub mod s3 {
    use super::*;
    use aws_sdk_s3::primitives::ByteStream;
    use aws_sdk_s3::Client;
    use tokio::runtime::Handle;

    /// S3 layout: `<prefix>/<project>/project.json`, `.../snapshots/<rev>.json`, `.../blobs/<key>`.
    /// Writes are guarded with If-Match on the object's ETag, so two writers cannot silently clobber each other.
    pub struct S3Storage {
        client: Client,
        bucket: String,
        prefix: String,
        handle: Handle,
    }

    impl S3Storage {
        pub async fn new(bucket: &str, prefix: &str) -> S3Storage {
            let cfg = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
            S3Storage { client: Client::new(&cfg), bucket: bucket.into(), prefix: prefix.trim_matches('/').into(), handle: Handle::current() }
        }
        fn key(&self, id: &str, rest: &str) -> String {
            if self.prefix.is_empty() { format!("{id}/{rest}") } else { format!("{}/{id}/{rest}", self.prefix) }
        }
        fn run<F: std::future::Future>(&self, f: F) -> F::Output {
            tokio::task::block_in_place(|| self.handle.block_on(f))
        }
        fn get(&self, key: &str) -> Result<Option<(Vec<u8>, Option<String>, String)>, StoreError> {
            self.run(async {
                match self.client.get_object().bucket(&self.bucket).key(key).send().await {
                    Ok(o) => {
                        let etag = o.e_tag().map(|s| s.to_string());
                        let ct = o.content_type().unwrap_or("application/octet-stream").to_string();
                        let b = o.body.collect().await.map_err(io)?.into_bytes().to_vec();
                        Ok(Some((b, etag, ct)))
                    }
                    Err(e) => {
                        let s = e.to_string();
                        if e.as_service_error().map_or(false, |se| se.is_no_such_key()) { Ok(None) } else { Err(StoreError::Io(s)) }
                    }
                }
            })
        }
    }

    impl Storage for S3Storage {
        fn list(&self) -> Result<Vec<ProjectMeta>, StoreError> {
            let prefix = if self.prefix.is_empty() { String::new() } else { format!("{}/", self.prefix) };
            let ids: Vec<String> = self.run(async {
                let r = self.client.list_objects_v2().bucket(&self.bucket).prefix(&prefix).delimiter("/").send().await.map_err(io)?;
                Ok::<_, StoreError>(r.common_prefixes().iter().filter_map(|c| c.prefix()).map(|p| p.trim_start_matches(prefix.as_str()).trim_end_matches('/').to_string()).collect())
            })?;
            Ok(ids.iter().filter_map(|id| self.load(id).ok()).map(|p| meta_of(&p)).collect())
        }
        fn load(&self, id: &str) -> Result<Project, StoreError> {
            let (b, _, _) = self.get(&self.key(id, "project.json"))?.ok_or_else(|| StoreError::NotFound(id.into()))?;
            serde_json::from_slice(&b).map_err(io)
        }
        fn save(&self, p: &Project, base_rev: Option<u64>) -> Result<(), StoreError> {
            let key = self.key(&p.id, "project.json");
            let current = self.get(&key)?;
            let mut etag = None;
            if let Some((b, e, _)) = current {
                if let Some(base) = base_rev {
                    let actual = serde_json::from_slice::<Project>(&b).map(|x| x.rev).unwrap_or(0);
                    if actual != base { return Err(StoreError::Conflict { expected: base, actual }); }
                }
                etag = e;
            }
            let json = serde_json::to_vec(p).map_err(io)?;
            self.run(async {
                let mut req = self.client.put_object().bucket(&self.bucket).key(&key).content_type("application/json").body(ByteStream::from(json.clone()));
                if let Some(e) = etag { req = req.if_match(e); }
                req.send().await.map_err(|e| StoreError::Io(format!("put project: {e}")))?;
                self.client.put_object().bucket(&self.bucket).key(self.key(&p.id, &format!("snapshots/{:08}.json", p.rev))).content_type("application/json").body(ByteStream::from(json)).send().await.map_err(io)?;
                Ok(())
            })
        }
        fn delete(&self, id: &str) -> Result<(), StoreError> {
            let prefix = self.key(id, "");
            self.run(async {
                let r = self.client.list_objects_v2().bucket(&self.bucket).prefix(&prefix).send().await.map_err(io)?;
                for o in r.contents() { if let Some(k) = o.key() { self.client.delete_object().bucket(&self.bucket).key(k).send().await.map_err(io)?; } }
                Ok(())
            })
        }
        fn put_blob(&self, project: &str, key: &str, bytes: &[u8], mime: &str) -> Result<(), StoreError> {
            if !safe_key(key) { return Err(StoreError::Io("invalid blob key".into())); }
            self.run(async { self.client.put_object().bucket(&self.bucket).key(self.key(project, &format!("blobs/{key}"))).content_type(mime).body(ByteStream::from(bytes.to_vec())).send().await.map(|_| ()).map_err(io) })
        }
        fn get_blob(&self, project: &str, key: &str) -> Result<(Vec<u8>, String), StoreError> {
            if !safe_key(key) { return Err(StoreError::Io("invalid blob key".into())); }
            let (b, _, ct) = self.get(&self.key(project, &format!("blobs/{key}")))?.ok_or_else(|| StoreError::NotFound(key.into()))?;
            Ok((b, ct))
        }
    }
}
