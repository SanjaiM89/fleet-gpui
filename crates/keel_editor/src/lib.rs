pub mod highlight;

use gpui::{
    App, Context, FocusHandle, Focusable, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, px,
};
use std::ops::Range;

pub struct EditorBuffer {
    pub text: String,
    pub cursor: usize,
    pub selection_anchor: Option<usize>,
    pub extra_cursors: Vec<usize>,
    undo: Vec<(String, usize, Option<usize>)>,
    redo: Vec<(String, usize, Option<usize>)>,
}

impl EditorBuffer {
    pub fn new(text: String) -> Self {
        Self {
            text,
            cursor: 0,
            selection_anchor: None,
            extra_cursors: Vec::new(),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    fn push_undo(&mut self) {
        self.undo
            .push((self.text.clone(), self.cursor, self.selection_anchor));
        if self.undo.len() > 500 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) {
        if let Some((text, cursor, anchor)) = self.undo.pop() {
            self.redo
                .push((self.text.clone(), self.cursor, self.selection_anchor));
            self.text = text;
            self.cursor = cursor.min(self.text.len());
            self.selection_anchor = anchor.map(|a| a.min(self.text.len()));
        }
    }

    pub fn redo(&mut self) {
        if let Some((text, cursor, anchor)) = self.redo.pop() {
            self.undo
                .push((self.text.clone(), self.cursor, self.selection_anchor));
            self.text = text;
            self.cursor = cursor.min(self.text.len());
            self.selection_anchor = anchor.map(|a| a.min(self.text.len()));
        }
    }

    pub fn selection_range(&self) -> Option<Range<usize>> {
        let a = self.selection_anchor?;
        if a == self.cursor {
            None
        } else {
            Some(a.min(self.cursor)..a.max(self.cursor))
        }
    }

    pub fn insert(&mut self, s: &str) {
        self.push_undo();
        if let Some(r) = self.selection_range() {
            self.text.replace_range(r.clone(), s);
            self.cursor = r.start + s.len();
            self.selection_anchor = None;
        } else {
            self.text.insert_str(self.cursor, s);
            self.cursor += s.len();
        }
    }

    pub fn backspace(&mut self) {
        if let Some(r) = self.selection_range() {
            self.push_undo();
            self.text.replace_range(r.clone(), "");
            self.cursor = r.start;
            self.selection_anchor = None;
            return;
        }
        if self.cursor > 0 {
            self.push_undo();
            let prev = prev_boundary(&self.text, self.cursor);
            self.text.replace_range(prev..self.cursor, "");
            self.cursor = prev;
        }
    }

    pub fn delete(&mut self) {
        if let Some(r) = self.selection_range() {
            self.push_undo();
            self.text.replace_range(r.clone(), "");
            self.cursor = r.start;
            self.selection_anchor = None;
            return;
        }
        if self.cursor < self.text.len() {
            self.push_undo();
            let next = next_boundary(&self.text, self.cursor);
            self.text.replace_range(self.cursor..next, "");
        }
    }

    /// All carets (primary + extras), sorted and deduplicated.
    pub fn all_cursors(&self) -> Vec<usize> {
        let mut v = vec![self.cursor.min(self.text.len())];
        v.extend(self.extra_cursors.iter().map(|c| (*c).min(self.text.len())));
        v.sort_unstable();
        v.dedup();
        v
    }

    pub fn clear_extra_cursors(&mut self) {
        self.extra_cursors.clear();
    }

    fn line_bounds(&self, pos: usize) -> (usize, usize) {
        let pos = pos.min(self.text.len());
        let start = self.text[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let end = self.text[pos..]
            .find('\n')
            .map(|i| pos + i)
            .unwrap_or(self.text.len());
        (start, end)
    }

    pub fn add_cursor_below(&mut self) {
        let c = self.cursor.min(self.text.len());
        let (start, _) = self.line_bounds(c);
        let col = c - start;
        let line_end = self.text[c..]
            .find('\n')
            .map(|i| c + i)
            .unwrap_or(self.text.len());
        if line_end >= self.text.len() {
            return;
        }
        let ns = line_end + 1;
        let (_, ne) = self.line_bounds(ns);
        let pos = (ns + col).min(ne);
        let old = self.cursor;
        if !self.extra_cursors.contains(&old) {
            self.extra_cursors.push(old);
        }
        self.cursor = pos;
        self.selection_anchor = None;
    }

    pub fn add_cursor_above(&mut self) {
        let c = self.cursor.min(self.text.len());
        let (start, _) = self.line_bounds(c);
        let col = c - start;
        if start == 0 {
            return;
        }
        let ps = self.text[..start - 1]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let pe = start - 1;
        let pos = (ps + col).min(pe);
        let old = self.cursor;
        if !self.extra_cursors.contains(&old) {
            self.extra_cursors.push(old);
        }
        self.cursor = pos;
        self.selection_anchor = None;
    }

    /// Insert at every caret.
    pub fn insert_multi(&mut self, s: &str) {
        if self.extra_cursors.is_empty() {
            self.insert(s);
            return;
        }
        self.push_undo();
        let mut positions = self.all_cursors();
        positions.sort_unstable_by(|a, b| b.cmp(a));
        for pos in &positions {
            self.text.insert_str(*pos, s);
        }
        let mut cursors = positions;
        cursors.reverse();
        let mut shift = s.len();
        for c in cursors.iter_mut() {
            *c += shift;
            shift += s.len();
        }
        self.cursor = cursors[0];
        self.extra_cursors = cursors[1..].to_vec();
        self.selection_anchor = None;
    }

    /// Backspace at every caret.
    pub fn backspace_multi(&mut self) {
        if self.extra_cursors.is_empty() {
            self.backspace_pair();
            return;
        }
        let original = self.text.clone();
        let positions = self.all_cursors();
        self.push_undo();
        let mut finals = Vec::new();
        let mut removed_below = 0usize;
        for p in &positions {
            if *p > 0 {
                let prev = prev_boundary(&original, *p);
                finals.push(prev.saturating_sub(removed_below));
                removed_below += *p - prev;
            } else {
                finals.push(0);
            }
        }
        for pos in positions.iter().rev() {
            if *pos > 0 {
                let prev = prev_boundary(&self.text, *pos);
                self.text.replace_range(prev..*pos, "");
            }
        }
        self.cursor = finals[0];
        self.extra_cursors = finals[1..].to_vec();
        self.selection_anchor = None;
    }

    /// Move the current line up one position.
    pub fn move_line_up(&mut self) {
        let c = self.cursor.min(self.text.len());
        let start = self.text[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
        if start == 0 {
            return;
        }
        let prev_start = self.text[..start - 1]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let prev = self.text[prev_start..start - 1].to_string();
        let cur_end = self.text[c..]
            .find('\n')
            .map(|i| c + i)
            .unwrap_or(self.text.len());
        let cur = self.text[start..cur_end].to_string();
        let col = c - start;
        self.push_undo();
        let head = self.text[..prev_start].to_string();
        let rest = self.text[cur_end..].to_string();
        let mut new = head;
        new.push_str(&cur);
        new.push('\n');
        new.push_str(&prev);
        new.push_str(&rest);
        self.text = new;
        let new_start = prev_start;
        self.cursor = (new_start + col).min(self.text.len());
        self.selection_anchor = None;
    }

    /// Move the current line down one position.
    pub fn move_line_down(&mut self) {
        let c = self.cursor.min(self.text.len());
        let start = self.text[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let end = self.text[c..]
            .find('\n')
            .map(|i| c + i)
            .unwrap_or(self.text.len());
        if end == self.text.len() {
            return;
        }
        let next_start = end + 1;
        let next_end = self.text[next_start..]
            .find('\n')
            .map(|i| next_start + i)
            .unwrap_or(self.text.len());
        let cur = self.text[start..end].to_string();
        let next = self.text[next_start..next_end].to_string();
        let col = c - start;
        self.push_undo();
        let head = self.text[..start].to_string();
        let rest = self.text[next_end..].to_string();
        let mut new = head;
        new.push_str(&next);
        new.push('\n');
        new.push_str(&cur);
        new.push_str(&rest);
        self.text = new;
        let new_start = start + next.len() + 1;
        self.cursor = (new_start + col).min(self.text.len());
        self.selection_anchor = None;
    }

    /// Join the current line with the next one.
    pub fn join_lines(&mut self) {
        let c = self.cursor.min(self.text.len());
        let Some(nl) = self.text[c..].find('\n').map(|i| c + i) else {
            return;
        };
        let mut end = nl + 1;
        let bytes = self.text.as_bytes();
        while end < self.text.len() && (bytes[end] == b' ' || bytes[end] == b'\t') {
            end += 1;
        }
        self.push_undo();
        self.text.replace_range(nl..end, " ");
        self.cursor = nl + 1;
        self.selection_anchor = None;
    }

    /// Typing assist: auto-close brackets/quotes, skip over closers, wrap selections.
    pub fn type_char(&mut self, c: char) {
        const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];
        let closers = [')', ']', '}', '"', '\''];
        let is_quote = c == '"' || c == '\'';
        // Wrap selection in pair/quote
        if let Some(r) = self.selection_range() {
            let close = if is_quote {
                Some(c)
            } else {
                PAIRS.iter().find(|(o, _)| *o == c).map(|(_, cl)| *cl)
            };
            if let Some(close) = close {
                let inner = self.text[r.clone()].to_string();
                self.push_undo();
                self.text
                    .replace_range(r.clone(), &format!("{c}{inner}{close}"));
                self.cursor = r.start + c.len_utf8() + inner.len();
                self.selection_anchor = None;
                return;
            }
        }
        // Skip over an identical closer directly after the cursor
        if self.selection_range().is_none()
            && closers.contains(&c)
            && self.text[self.cursor..].starts_with(c)
        {
            self.cursor += c.len_utf8();
            return;
        }
        // Auto-close when the next char is whitespace/closer/end
        let next = self.text[self.cursor..].chars().next();
        let can_close = next
            .map(|n| n.is_whitespace() || ")]}".contains(n))
            .unwrap_or(true);
        let close = if is_quote {
            Some(c)
        } else {
            PAIRS.iter().find(|(o, _)| *o == c).map(|(_, cl)| *cl)
        };
        if can_close && let Some(close) = close {
            self.push_undo();
            self.text.insert(self.cursor, c);
            self.cursor += c.len_utf8();
            self.text.insert(self.cursor, close);
            return;
        }
        let mut buf = [0u8; 4];
        let str_c = c.encode_utf8(&mut buf).to_string();
        self.insert(&str_c);
    }

    /// Enter with auto-indent, keeping the current line's leading whitespace and
    /// adding a level between brackets.
    pub fn newline_auto_indent(&mut self) {
        let c = self.cursor.min(self.text.len());
        let line_start = self.text[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let indent: String = self.text[line_start..c]
            .chars()
            .take_while(|ch| *ch == ' ' || *ch == '\t')
            .collect();
        let prev = self.text[..c].chars().next_back();
        let next = self.text[c..].chars().next();
        let between =
            matches!(prev, Some('{' | '(' | '[')) && matches!(next, Some('}' | ')' | ']'));
        self.push_undo();
        if between {
            self.text.insert_str(c, &format!("\n{indent}  "));
            self.cursor = c + 1 + indent.len() + 2;
            let pos = self.cursor;
            self.text.insert_str(pos, &format!("\n{indent}"));
        } else {
            self.text.insert_str(c, &format!("\n{indent}"));
            self.cursor = c + 1 + indent.len();
        }
        self.selection_anchor = None;
    }

    /// Backspace that removes both halves of an empty pair.
    pub fn backspace_pair(&mut self) {
        if self.selection_range().is_some() {
            self.backspace();
            return;
        }
        let prev = self.text[..self.cursor].chars().next_back();
        let next = self.text[self.cursor..].chars().next();
        if let (Some(a), Some(b)) = (prev, next) {
            let pair = matches!(
                (a, b),
                ('(', ')') | ('[', ']') | ('{', '}') | ('"', '"') | ('\'', '\'')
            );
            if pair {
                self.push_undo();
                let start = self.cursor - a.len_utf8();
                self.text
                    .replace_range(start..self.cursor + b.len_utf8(), "");
                self.cursor = start;
                self.selection_anchor = None;
                return;
            }
        }
        self.backspace();
    }

    pub fn delete_line(&mut self) {
        self.push_undo();
        let c = self.cursor.min(self.text.len());
        let line_start = self.text[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let line_end = self.text[c..]
            .find('\n')
            .map(|i| c + i + 1)
            .unwrap_or(self.text.len());
        if line_start == 0 && line_end == self.text.len() {
            self.text.clear();
            self.cursor = 0;
        } else if line_start == 0 {
            self.text.replace_range(0..line_end, "");
            self.cursor = 0;
        } else if line_end == self.text.len() {
            self.text.replace_range(line_start - 1..line_end, "");
            self.cursor = (line_start - 1).min(self.text.len());
        } else {
            self.text.replace_range(line_start..line_end, "");
            self.cursor = line_start.min(self.text.len());
        }
        self.selection_anchor = None;
    }

    pub fn duplicate_line(&mut self) {
        self.push_undo();
        let c = self.cursor.min(self.text.len());
        let line_start = self.text[..c].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let line_end = self.text[c..]
            .find('\n')
            .map(|i| c + i)
            .unwrap_or(self.text.len());
        let line = self.text[line_start..line_end].to_string();
        self.text.insert_str(line_end, &format!("\n{line}"));
        self.cursor = line_end + 1 + (c - line_start);
        self.selection_anchor = None;
    }
}

pub fn prev_boundary(s: &str, i: usize) -> usize {
    s[..i]
        .char_indices()
        .next_back()
        .map(|(i, _)| i)
        .unwrap_or(0)
}
pub fn next_boundary(s: &str, i: usize) -> usize {
    s[i..]
        .chars()
        .next()
        .map(|c| i + c.len_utf8())
        .unwrap_or(s.len())
}

/// Compute foldable line regions `(start_line, end_line)` for bracket pairs.
/// Zero-based line indices; end is the line containing the closing bracket.
pub fn fold_regions(text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut stack: Vec<(usize, char)> = Vec::new();
    let mut regions = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let mut in_str: Option<char> = None;
        let mut prev = '\0';
        for c in line.chars() {
            if let Some(q) = in_str {
                if c == q && prev != '\\' {
                    in_str = None;
                }
            } else {
                match c {
                    '"' | '\'' => in_str = Some(c),
                    '{' | '(' | '[' => stack.push((i, c)),
                    '}' | ')' | ']' => {
                        if let Some((start, open)) = stack.pop() {
                            let matches = matches!((open, c), ('{', '}') | ('(', ')') | ('[', ']'));
                            if matches && i > start {
                                regions.push((start, i));
                            }
                        }
                    }
                    _ => {}
                }
            }
            prev = c;
        }
    }
    regions.sort();
    regions
}

/// Convert a 0-based (line, character) position into a byte offset.
pub fn offset_at(text: &str, line: usize, character: usize) -> usize {
    let mut cur_line = 0usize;
    let mut off = 0usize;
    for (i, ch) in text.char_indices() {
        if cur_line == line {
            break;
        }
        if ch == '\n' {
            cur_line += 1;
            off = i + 1;
        }
    }
    let line_end = text[off..]
        .find('\n')
        .map(|i| off + i)
        .unwrap_or(text.len());
    let mut pos = off;
    let mut units = 0usize;
    for ch in text[off..line_end].chars() {
        if units >= character {
            break;
        }
        pos += ch.len_utf8();
        units += ch.len_utf16();
    }
    pos.min(text.len())
}

/// Byte offset for a UTF-16 offset.
pub fn byte_from_utf16(text: &str, utf16: usize) -> usize {
    let mut units = 0usize;
    for (i, ch) in text.char_indices() {
        if units >= utf16 {
            return i;
        }
        units += ch.len_utf16();
    }
    text.len()
}

/// UTF-16 offset for a byte offset.
pub fn utf16_from_byte(text: &str, byte: usize) -> usize {
    text[..byte.min(text.len())]
        .chars()
        .map(|c| c.len_utf16())
        .sum()
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Move one word to the left: skip whitespace, then word characters.
pub fn word_left(s: &str, i: usize) -> usize {
    let mut j = i.min(s.len());
    while j > 0 {
        let (k, c) = s[..j].char_indices().next_back().unwrap();
        if c.is_whitespace() {
            j = k;
        } else {
            break;
        }
    }
    while j > 0 {
        let (k, c) = s[..j].char_indices().next_back().unwrap();
        if is_word_char(c) {
            j = k;
        } else {
            break;
        }
    }
    j
}

/// Move one word to the right: skip whitespace, then word characters.
pub fn word_right(s: &str, i: usize) -> usize {
    let mut j = i.min(s.len());
    while j < s.len() {
        let c = s[j..].chars().next().unwrap();
        if c.is_whitespace() {
            j += c.len_utf8();
        } else {
            break;
        }
    }
    while j < s.len() {
        let c = s[j..].chars().next().unwrap();
        if is_word_char(c) {
            j += c.len_utf8();
        } else {
            break;
        }
    }
    j
}

pub struct EditorView {
    pub buffer: EditorBuffer,
    pub path: Option<std::path::PathBuf>,
    focus_handle: FocusHandle,
}

impl EditorView {
    pub fn new(text: String, cx: &mut Context<Self>) -> Self {
        Self {
            buffer: EditorBuffer::new(text),
            path: None,
            focus_handle: cx.focus_handle(),
        }
    }
    pub fn set_text(&mut self, text: String) {
        self.buffer = EditorBuffer::new(text);
    }
}

impl Focusable for EditorView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.buffer.text.clone();
        let cursor = self.buffer.cursor;
        let lines: Vec<&str> = text.split('\n').collect();
        let mut col = div().flex().flex_col().size_full().p(px(8.0)).id("editor");
        for (i, line) in lines.iter().enumerate() {
            let prefix = format!("{:>4} ", i + 1);
            col = col.child(
                div()
                    .flex()
                    .flex_row()
                    .child(prefix)
                    .child((*line).to_string()),
            );
        }
        col = col.child(format!("cursor: {cursor}"));
        col.on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _w, cx| {
            let key = e.keystroke.key.as_str();
            let ch = e.keystroke.key_char.as_deref().unwrap_or("");
            match key {
                "backspace" => this.buffer.backspace(),
                "delete" => this.buffer.delete(),
                "enter" => this.buffer.insert("\n"),
                "left" => this.buffer.cursor = prev_boundary(&this.buffer.text, this.buffer.cursor),
                "right" => {
                    this.buffer.cursor = next_boundary(&this.buffer.text, this.buffer.cursor)
                }
                "z" if e.keystroke.modifiers.control => this.buffer.undo(),
                "y" if e.keystroke.modifiers.control => this.buffer.redo(),
                _ => {
                    if ch.len() == 1 {
                        let c = ch.chars().next().unwrap();
                        if !c.is_control() {
                            this.buffer.insert(ch);
                        }
                    } else if key == "space" {
                        this.buffer.insert(" ");
                    }
                }
            }
            cx.notify();
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::EditorBuffer;

    #[test]
    fn insert_and_backspace() {
        let mut b = EditorBuffer::new(String::new());
        b.insert("abc");
        assert_eq!(b.text, "abc");
        b.backspace();
        assert_eq!(b.text, "ab");
    }

    #[test]
    fn undo_redo() {
        let mut b = EditorBuffer::new(String::new());
        b.insert("a");
        b.insert("b");
        b.undo();
        assert_eq!(b.text, "a");
        b.redo();
        assert_eq!(b.text, "ab");
    }

    #[test]
    fn utf16_helpers() {
        use super::{byte_from_utf16, utf16_from_byte};
        let t = "a\u{1F600}b";
        assert_eq!(byte_from_utf16(t, 0), 0);
        assert_eq!(byte_from_utf16(t, 1), 1);
        assert_eq!(byte_from_utf16(t, 3), 5);
        assert_eq!(byte_from_utf16(t, 4), t.len());
        assert_eq!(utf16_from_byte(t, 0), 0);
        assert_eq!(utf16_from_byte(t, 1), 1);
        assert_eq!(utf16_from_byte(t, 5), 3);
        assert_eq!(utf16_from_byte(t, t.len()), 4);
    }

    #[test]
    fn offset_at_positions() {
        use super::offset_at;
        let t = "ab\ncd\nef";
        assert_eq!(offset_at(t, 0, 0), 0);
        assert_eq!(offset_at(t, 0, 2), 2);
        assert_eq!(offset_at(t, 1, 0), 3);
        assert_eq!(offset_at(t, 1, 1), 4);
        assert_eq!(offset_at(t, 2, 2), t.len());
        assert_eq!(offset_at(t, 9, 9), t.len());
        // astral char counts as 2 UTF-16 units
        let t2 = "a\u{1F600}b";
        assert_eq!(offset_at(t2, 0, 1), 1);
        assert_eq!(offset_at(t2, 0, 3), 5);
    }

    #[test]
    fn move_and_join_lines() {
        use super::EditorBuffer;
        let mut b = EditorBuffer::new("one\ntwo\nthree".to_string());
        b.cursor = 5; // inside "two"
        b.move_line_up();
        assert_eq!(b.text, "two\none\nthree");
        b.move_line_down();
        assert_eq!(b.text, "one\ntwo\nthree");
        b.join_lines();
        assert_eq!(b.text, "one\ntwo three");
    }

    #[test]
    fn multi_cursor_edits() {
        use super::EditorBuffer;
        let mut b = EditorBuffer::new("ab\ncd".to_string());
        b.cursor = 1;
        b.add_cursor_below();
        assert_eq!(b.all_cursors(), vec![1, 4]);
        b.insert_multi("X");
        assert_eq!(b.text, "aXb\ncXd");
        assert_eq!(b.all_cursors(), vec![2, 6]);
        b.backspace_multi();
        assert_eq!(b.text, "ab\ncd");
        assert_eq!(b.all_cursors(), vec![1, 4]);
        b.clear_extra_cursors();
        assert_eq!(b.all_cursors(), vec![1]);
    }

    #[test]
    fn fold_regions_by_brackets() {
        use super::fold_regions;
        let text = "fn a() {\n  if x {\n    y();\n  }\n}\n";
        let regions = fold_regions(text);
        assert!(regions.contains(&(0, 4)));
        assert!(regions.contains(&(1, 3)));
        // braces inside strings are ignored
        let regions2 = fold_regions("let s = \"{\";\n");
        assert!(regions2.is_empty());
    }

    #[test]
    fn typing_assists() {
        use super::EditorBuffer;
        let mut b = EditorBuffer::new(String::new());
        b.type_char('(');
        assert_eq!(b.text, "()");
        assert_eq!(b.cursor, 1);
        b.type_char(')');
        assert_eq!(b.text, "()");
        assert_eq!(b.cursor, 2);
        let mut b = EditorBuffer::new("a".to_string());
        b.selection_anchor = Some(0);
        b.cursor = 1;
        b.type_char('"');
        assert_eq!(b.text, "\"a\"");
        let mut b = EditorBuffer::new(String::new());
        b.type_char('{');
        b.newline_auto_indent();
        assert_eq!(b.text, "{\n  \n}");
        assert_eq!(b.cursor, 4);
        let mut b = EditorBuffer::new("()".to_string());
        b.cursor = 1;
        b.backspace_pair();
        assert_eq!(b.text, "");
    }

    #[test]
    fn word_navigation() {
        use super::{word_left, word_right};
        let s = "let foo_bar = baz;";
        assert_eq!(word_right(s, 0), 3); // "let"
        assert_eq!(word_right(s, 3), 11); // skip space -> "foo_bar"
        assert_eq!(word_left(s, 11), 4); // start of foo_bar
        assert_eq!(word_left(s, 4), 0); // start of let
        assert_eq!(word_right(s, s.len()), s.len());
        assert_eq!(word_left(s, 0), 0);
    }

    #[test]
    fn delete_line_and_duplicate() {
        let mut b = EditorBuffer::new("one\ntwo\nthree".to_string());
        b.cursor = 5; // inside "two"
        b.delete_line();
        assert_eq!(b.text, "one\nthree");
        b.cursor = 0;
        b.duplicate_line();
        assert!(b.text.starts_with("one\none\n"));
    }
}
