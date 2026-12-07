use similar::{ChangeTag, TextDiff};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffKind {
    Add,
    Remove,
    Context,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffKind,
    pub text: String,
}

pub fn diff_lines(old: &str, new: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old, new);
    let mut out = Vec::new();
    for change in diff.iter_all_changes() {
        let kind = match change.tag() {
            ChangeTag::Delete => DiffKind::Remove,
            ChangeTag::Insert => DiffKind::Add,
            ChangeTag::Equal => DiffKind::Context,
        };
        let mut text = change.value().to_string();
        if text.ends_with('\n') {
            text.pop();
            if text.ends_with('\r') {
                text.pop();
            }
        }
        out.push(DiffLine { kind, text });
    }
    out
}

/// Return changed-line runs as `(start, end)` half-open index ranges.
pub fn hunks(lines: &[DiffLine]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, l) in lines.iter().enumerate() {
        match l.kind {
            DiffKind::Context => {
                if let Some(s) = start.take() {
                    out.push((s, i));
                }
            }
            _ => {
                if start.is_none() {
                    start = Some(i);
                }
            }
        }
    }
    if let Some(s) = start {
        out.push((s, lines.len()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic_diff() {
        let d = diff_lines("a\nb\n", "a\nc\n");
        assert!(
            d.iter()
                .any(|l| l.kind == DiffKind::Remove && l.text == "b")
        );
        assert!(d.iter().any(|l| l.kind == DiffKind::Add && l.text == "c"));
        assert!(
            d.iter()
                .any(|l| l.kind == DiffKind::Context && l.text == "a")
        );
        let hs = hunks(&d);
        assert!(!hs.is_empty());
    }
}
