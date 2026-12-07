use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub path: PathBuf,
    pub timestamp_ms: u128,
}

fn hash_path(p: &Path) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    p.to_string_lossy().hash(&mut h);
    format!("{:x}", h.finish())
}

pub fn history_dir(base: &Path, workspace_root: &Path, file_path: &Path) -> PathBuf {
    let ws = hash_path(workspace_root);
    let fp = hash_path(file_path);
    base.join("keel").join("history").join(ws).join(fp)
}

pub fn record_snapshot(
    base: &Path,
    workspace_root: &Path,
    file_path: &Path,
    content: &[u8],
) -> std::io::Result<Snapshot> {
    let dir = history_dir(base, workspace_root, file_path);
    fs::create_dir_all(&dir)?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let mut n = 0u32;
    let mut path = dir.join(format!("{ts}-{n}.snap"));
    while path.exists() {
        n += 1;
        path = dir.join(format!("{ts}-{n}.snap"));
    }
    fs::write(&path, content)?;
    prune_dir(&dir, SNAPSHOT_RETENTION)?;
    Ok(Snapshot {
        path,
        timestamp_ms: ts,
    })
}

/// Maximum snapshots kept per file.
pub const SNAPSHOT_RETENTION: usize = 50;

fn snapshot_sort_key(p: &Path) -> Vec<u128> {
    p.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.split('-').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_default()
}

fn prune_dir(dir: &Path, keep: usize) -> std::io::Result<()> {
    let mut snaps: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("snap"))
        .collect();
    snaps.sort_by_key(|p| snapshot_sort_key(p));
    let excess = snaps.len().saturating_sub(keep);
    for p in snaps.into_iter().take(excess) {
        let _ = fs::remove_file(p);
    }
    Ok(())
}

pub fn list_snapshots(
    base: &Path,
    workspace_root: &Path,
    file_path: &Path,
) -> std::io::Result<Vec<Snapshot>> {
    let dir = history_dir(base, workspace_root, file_path);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for e in fs::read_dir(dir)? {
        let e = e?;
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) != Some("snap") {
            continue;
        }
        let ts = p
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.parse::<u128>().ok())
            .unwrap_or(0);
        out.push(Snapshot {
            path: p,
            timestamp_ms: ts,
        });
    }
    out.sort_by_key(|s| snapshot_sort_key(&s.path));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retention_prunes_oldest() {
        let base = std::env::temp_dir().join(format!("keel-hist-ret-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let ws = PathBuf::from("/tmp/ws");
        let file = PathBuf::from("/tmp/ws/a.txt");
        for i in 0..(SNAPSHOT_RETENTION + 5) {
            record_snapshot(&base, &ws, &file, format!("v{i}").as_bytes()).unwrap();
        }
        let snaps = list_snapshots(&base, &ws, &file).unwrap();
        assert_eq!(snaps.len(), SNAPSHOT_RETENTION);
        assert_eq!(fs::read(&snaps[0].path).unwrap(), b"v5");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn record_and_list() {
        let base = std::env::temp_dir().join(format!("keel-hist-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let ws = PathBuf::from("/tmp/ws");
        let file = PathBuf::from("/tmp/ws/a.txt");
        let s1 = record_snapshot(&base, &ws, &file, b"one").unwrap();
        let s2 = record_snapshot(&base, &ws, &file, b"two").unwrap();
        let snaps = list_snapshots(&base, &ws, &file).unwrap();
        assert_eq!(snaps.len(), 2);
        assert_eq!(fs::read(&snaps[0].path).unwrap(), b"one");
        assert_eq!(fs::read(&snaps[1].path).unwrap(), b"two");
        let _ = fs::remove_dir_all(&base);
        let _ = (s1, s2);
    }
}
