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

/// Per-new-line gutter marks: `+` added, `~` changed/deleted at this line.
pub fn gutter_marks(lines: &[DiffLine], new_line_count: usize) -> Vec<char> {
    let mut marks = vec![' '; new_line_count];
    let mut new_line = 0usize;
    for l in lines {
        match l.kind {
            DiffKind::Context => new_line += 1,
            DiffKind::Add => {
                if new_line < marks.len() {
                    marks[new_line] = '+';
                }
                new_line += 1;
            }
            DiffKind::Remove => {
                if new_line < marks.len() {
                    marks[new_line] = '~';
                }
            }
        }
    }
    marks
}

/// Pair lines for a side-by-side view: `(left, right)` per row.
pub fn side_by_side(lines: &[DiffLine]) -> Vec<(Option<DiffLine>, Option<DiffLine>)> {
    let mut rows = Vec::new();
    let mut removes: Vec<DiffLine> = Vec::new();
    let mut adds: Vec<DiffLine> = Vec::new();
    let flush = |removes: &mut Vec<DiffLine>,
                 adds: &mut Vec<DiffLine>,
                 rows: &mut Vec<(Option<DiffLine>, Option<DiffLine>)>| {
        let n = removes.len().max(adds.len());
        for i in 0..n {
            rows.push((removes.get(i).cloned(), adds.get(i).cloned()));
        }
        removes.clear();
        adds.clear();
    };
    for l in lines {
        match l.kind {
            DiffKind::Context => {
                flush(&mut removes, &mut adds, &mut rows);
                rows.push((Some(l.clone()), Some(l.clone())));
            }
            DiffKind::Remove => removes.push(l.clone()),
            DiffKind::Add => adds.push(l.clone()),
        }
    }
    flush(&mut removes, &mut adds, &mut rows);
    rows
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
        let sbs = side_by_side(&d);
        assert!(sbs.iter().any(|(l, r)| {
            l.as_ref().map(|x| x.text.as_str()) == Some("b")
                && r.as_ref().map(|x| x.text.as_str()) == Some("c")
        }));
        let marks = gutter_marks(&d, 2);
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0], ' ');
    }
}
