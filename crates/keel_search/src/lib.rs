use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub path: PathBuf,
    pub line: usize,
    pub text: String,
}

pub fn search_in_path(
    root: &Path,
    query: &str,
    limit: usize,
    case_sensitive: bool,
    regex: bool,
    filter: &str,
) -> Vec<SearchHit> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let mut cmd = Command::new("grep");
    cmd.arg("-rnI")
        .arg("--exclude-dir=.git")
        .arg("--exclude-dir=target");
    if !case_sensitive {
        cmd.arg("-i");
    }
    if !regex {
        cmd.arg("-F");
    }
    if !filter.trim().is_empty() {
        cmd.arg(format!("--include={}", filter.trim()));
    }
    let out = cmd.arg("-e").arg(query).arg(root).output();
    let Ok(out) = out else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        // path:line:text
        let Some((p, rest)) = line.split_once(':') else {
            continue;
        };
        let Some((ln, text)) = rest.split_once(':') else {
            continue;
        };
        let Ok(line_no) = ln.parse::<usize>() else {
            continue;
        };
        hits.push(SearchHit {
            path: PathBuf::from(p),
            line: line_no,
            text: text.to_string(),
        });
        if hits.len() >= limit {
            break;
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn finds_text() {
        let dir = std::env::temp_dir().join(format!("keel-search-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.txt"), "hello world\nbye\n").unwrap();
        let hits = search_in_path(&dir, "hello", 10, false, false, "");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
