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

/// Subsequence fuzzy match with a simple relevance score.
/// Returns `None` when `query` is not a subsequence of `candidate`.
pub fn fuzzy_match(query: &str, candidate: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_lowercase().chars().collect();
    let c: Vec<char> = candidate.to_lowercase().chars().collect();
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut last: Option<usize> = None;
    for (i, ch) in c.iter().enumerate() {
        if qi < q.len() && *ch == q[qi] {
            if let Some(l) = last
                && i == l + 1
            {
                score += 5;
            } else {
                score += 1;
            }
            let boundary = i == 0
                || c[i - 1] == '/'
                || c[i - 1] == '_'
                || c[i - 1] == '-'
                || c[i - 1] == '.'
                || c[i - 1].is_whitespace();
            if boundary {
                score += 3;
            }
            last = Some(i);
            qi += 1;
        }
    }
    if qi == q.len() { Some(score) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn fuzzy_matching() {
        assert!(super::fuzzy_match("mn", "main.rs").is_some());
        assert!(super::fuzzy_match("", "anything").is_some());
        assert!(super::fuzzy_match("zz", "main.rs").is_none());
        let exact = super::fuzzy_match("main", "main.rs").unwrap();
        let scattered = super::fuzzy_match("main", "m_a_i_n_long_name.rs").unwrap();
        assert!(exact >= scattered);
        assert!(super::fuzzy_match("FT", "file_tree.rs").is_some());
    }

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
