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
    undo: Vec<(String, usize, Option<usize>)>,
    redo: Vec<(String, usize, Option<usize>)>,
}

impl EditorBuffer {
    pub fn new(text: String) -> Self {
        Self {
            text,
            cursor: 0,
            selection_anchor: None,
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
    for (col, ch) in text[off..line_end].chars().enumerate() {
        if col >= character {
            break;
        }
        pos += ch.len_utf8();
    }
    pos.min(text.len())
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
    fn offset_at_positions() {
        use super::offset_at;
        let t = "ab\ncd\nef";
        assert_eq!(offset_at(t, 0, 0), 0);
        assert_eq!(offset_at(t, 0, 2), 2);
        assert_eq!(offset_at(t, 1, 0), 3);
        assert_eq!(offset_at(t, 1, 1), 4);
        assert_eq!(offset_at(t, 2, 2), t.len());
        assert_eq!(offset_at(t, 9, 9), t.len());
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
