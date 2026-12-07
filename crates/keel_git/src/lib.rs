use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatusEntry {
    pub path: String,
    pub x: char,
    pub y: char,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GitStatus {
    pub branch: Option<String>,
    pub entries: Vec<GitStatusEntry>,
}

pub fn is_repo(dir: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn branch(dir: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["branch", "--show-current"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

pub fn status(dir: &Path) -> GitStatus {
    let branch = branch(dir);
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["status", "--porcelain=v1", "-b"])
        .output();
    let mut entries = Vec::new();
    if let Ok(out) = out
        && out.status.success()
    {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.starts_with("##") {
                continue;
            }
            if line.len() < 3 {
                continue;
            }
            let mut chars = line.chars();
            let x = chars.next().unwrap_or(' ');
            let y = chars.next().unwrap_or(' ');
            let path = line[3..].to_string();
            entries.push(GitStatusEntry { path, x, y });
        }
    }
    GitStatus { branch, entries }
}

pub fn stage(dir: &Path, path: &str) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["add", "--", path])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn unstage(dir: &Path, path: &str) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["restore", "--staged", "--", path])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    // Fallback for repos without HEAD (initial commit not yet created)
    let out2 = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rm", "--cached", "--", path])
        .output()
        .map_err(|e| e.to_string())?;
    if out2.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out2.stderr).trim().to_string())
    }
}

pub fn stage_all(dir: &Path) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["add", "-A"])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn diff_file(dir: &Path, path: &str, staged: bool) -> String {
    let mut args = vec!["diff", "--no-color"];
    if staged {
        args.push("--cached");
    }
    args.push("--");
    args.push(path);
    let out = Command::new("git").arg("-C").arg(dir).args(&args).output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => String::new(),
    }
}

pub fn log_head(dir: &Path, limit: usize) -> Vec<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["log", "--oneline", &format!("-{limit}")])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|l| l.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

pub fn is_conflicted(e: &GitStatusEntry) -> bool {
    matches!((e.x, e.y), ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D'))
}

pub fn accept_ours(dir: &Path, path: &str) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["checkout", "--ours", "--", path])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        mark_resolved(dir, path)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn accept_theirs(dir: &Path, path: &str) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["checkout", "--theirs", "--", path])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        mark_resolved(dir, path)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn mark_resolved(dir: &Path, path: &str) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["add", "--", path])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Split a unified diff into (file header, hunk texts including `@@` line).
pub fn split_patch(patch: &str) -> (String, Vec<String>) {
    let mut header = String::new();
    let mut hunks: Vec<String> = Vec::new();
    for line in patch.lines() {
        if line.starts_with("@@") {
            hunks.push(format!("{line}\n"));
        } else if let Some(h) = hunks.last_mut() {
            h.push_str(line);
            h.push('\n');
        } else {
            header.push_str(line);
            header.push('\n');
        }
    }
    (header, hunks)
}

/// Apply a patch (header + one or more hunks) to the index or worktree.
pub fn apply_patch(
    dir: &Path,
    header: &str,
    hunk: &str,
    cached: bool,
    reverse: bool,
) -> Result<(), String> {
    let mut patch = String::new();
    patch.push_str(header);
    patch.push_str(hunk);
    if !patch.ends_with('\n') {
        patch.push('\n');
    }
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).arg("apply");
    if cached {
        cmd.arg("--cached");
    }
    if reverse {
        cmd.arg("-R");
    }
    cmd.arg("--whitespace=nowarn").arg("-");
    let mut child = cmd
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    {
        use std::io::Write;
        let stdin = child.stdin.as_mut().ok_or("no stdin")?;
        stdin
            .write_all(patch.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn checkout(dir: &Path, branch: &str) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["checkout", branch])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

pub fn branches(dir: &Path) -> Vec<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["branch", "--format=%(refname:short)"])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

pub fn blame_file(dir: &Path, path: &str, max_lines: usize) -> Vec<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["blame", "--max-count=200", "-n", "--", path])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .take(max_lines)
            .map(|l| l.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    #[test]
    fn status_in_temp_repo() {
        let dir = std::env::temp_dir().join(format!("keel-git-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "hi").unwrap();
        let st = status(&dir);
        assert!(is_repo(&dir));
        assert!(st.entries.iter().any(|e| e.path == "a.txt"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn stage_unstage_file() {
        let dir = std::env::temp_dir().join(format!("keel-git-stage-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "hi").unwrap();
        stage(&dir, "a.txt").unwrap();
        let st = status(&dir);
        let e = st.entries.iter().find(|e| e.path == "a.txt").unwrap();
        assert_eq!(e.x, 'A');
        unstage(&dir, "a.txt").unwrap();
        let st2 = status(&dir);
        let e2 = st2.entries.iter().find(|e| e.path == "a.txt").unwrap();
        assert_eq!(e2.x, '?');
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_file_staged() {
        let dir = std::env::temp_dir().join(format!("keel-git-diff-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "a\n").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-m", "init"]);
        fs::write(dir.join("a.txt"), "b\n").unwrap();
        stage(&dir, "a.txt").unwrap();
        let d = diff_file(&dir, "a.txt", true);
        assert!(d.contains("+b"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn log_head_returns_commits() {
        let dir = std::env::temp_dir().join(format!("keel-git-log-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "a").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-m", "init"]);
        let log = log_head(&dir, 10);
        assert!(!log.is_empty());
        assert!(log[0].contains("init"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn split_and_apply_hunk() {
        let dir = std::env::temp_dir().join(format!("keel-git-hunk-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-b", "main"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        let original: Vec<String> = (1..=20).map(|i| format!("line {i}")).collect();
        fs::write(dir.join("a.txt"), original.join("\n") + "\n").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-m", "init"]);
        let mut changed = original.clone();
        changed[1] = "changed 2".to_string();
        changed[17] = "changed 18".to_string();
        fs::write(dir.join("a.txt"), changed.join("\n") + "\n").unwrap();
        let patch = {
            let out = Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["diff", "--no-color", "--", "a.txt"])
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).to_string()
        };
        let (header, hunks) = split_patch(&patch);
        assert_eq!(hunks.len(), 2);
        apply_patch(&dir, &header, &hunks[0], true, false).unwrap();
        let st = status(&dir);
        let e = st.entries.iter().find(|e| e.path == "a.txt").unwrap();
        assert_eq!(e.x, 'M');
        assert_eq!(e.y, 'M');
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn checkout_switches_branch() {
        let dir = std::env::temp_dir().join(format!("keel-git-co-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-b", "main"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "a").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-m", "init"]);
        git(&dir, &["checkout", "-b", "feature"]);
        checkout(&dir, "main").unwrap();
        assert_eq!(branch(&dir).as_deref(), Some("main"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn conflict_detection_and_resolution() {
        let dir = std::env::temp_dir().join(format!("keel-git-conf-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-b", "main"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "base\n").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-m", "base"]);
        git(&dir, &["checkout", "-b", "side"]);
        fs::write(dir.join("a.txt"), "side\n").unwrap();
        git(&dir, &["commit", "-am", "side"]);
        git(&dir, &["checkout", "main"]);
        fs::write(dir.join("a.txt"), "main\n").unwrap();
        git(&dir, &["commit", "-am", "main"]);
        let out = Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["merge", "side"])
            .output()
            .unwrap();
        assert!(!out.status.success());
        let st = status(&dir);
        let e = st.entries.iter().find(|e| e.path == "a.txt").unwrap();
        assert!(is_conflicted(e));
        accept_ours(&dir, "a.txt").unwrap();
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "main\n");
        let st2 = status(&dir);
        assert!(!st2.entries.iter().any(is_conflicted));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn branches_returns_current() {
        let dir = std::env::temp_dir().join(format!("keel-git-br-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init"]);
        git(&dir, &["config", "user.email", "test@test"]);
        git(&dir, &["config", "user.name", "test"]);
        fs::write(dir.join("a.txt"), "a").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-m", "init"]);
        let bs = branches(&dir);
        assert!(!bs.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
