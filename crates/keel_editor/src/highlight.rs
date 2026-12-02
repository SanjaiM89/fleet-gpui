use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

static SS: OnceLock<SyntaxSet> = OnceLock::new();
static TS: OnceLock<ThemeSet> = OnceLock::new();

fn syntax_set() -> &'static SyntaxSet {
    SS.get_or_init(SyntaxSet::load_defaults_newlines)
}
fn theme_set() -> &'static ThemeSet {
    TS.get_or_init(ThemeSet::load_defaults)
}

#[derive(Clone, Copy, Debug)]
pub struct HColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Clone, Debug)]
pub struct HSpan {
    pub text: String,
    pub color: HColor,
}

pub fn highlight(text: &str, path: Option<&std::path::Path>) -> Vec<Vec<HSpan>> {
    let ss = syntax_set();
    let ts = theme_set();
    let theme = &ts.themes["base16-ocean.dark"];
    let ext = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let syntax = ss
        .find_syntax_by_extension(ext)
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    let mut h = HighlightLines::new(syntax, theme);
    let mut out = Vec::new();
    for line in LinesWithEndings::from(text) {
        let ranges: Vec<(Style, &str)> = h.highlight_line(line, ss).unwrap_or_default();
        let mut spans = Vec::new();
        for (style, s) in ranges {
            let mut t = s.to_string();
            if t.ends_with('\n') {
                t.pop();
                if t.ends_with('\r') {
                    t.pop();
                }
            }
            if t.is_empty() {
                continue;
            }
            let c = style.foreground;
            spans.push(HSpan {
                text: t,
                color: HColor {
                    r: c.r,
                    g: c.g,
                    b: c.b,
                    a: c.a,
                },
            });
        }
        if spans.is_empty() {
            spans.push(HSpan {
                text: String::new(),
                color: HColor {
                    r: 200,
                    g: 200,
                    b: 200,
                    a: 255,
                },
            });
        }
        out.push(spans);
    }
    if text.is_empty() || text.ends_with('\n') {
        out.push(vec![HSpan {
            text: String::new(),
            color: HColor {
                r: 200,
                g: 200,
                b: 200,
                a: 255,
            },
        }]);
    }
    out
}
