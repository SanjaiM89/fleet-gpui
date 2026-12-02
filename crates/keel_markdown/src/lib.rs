use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading(u8, String),
    Paragraph(String),
    Code(String),
    ListItem(String),
    Rule,
}

pub fn render_blocks(markdown: &str) -> Vec<Block> {
    let parser = Parser::new(markdown);
    let mut blocks = Vec::new();
    let mut current = String::new();
    let mut heading: Option<u8> = None;
    let mut in_item = false;
    for ev in parser {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                });
                current.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                blocks.push(Block::Heading(
                    heading.unwrap_or(1),
                    current.trim().to_string(),
                ));
                heading = None;
                current.clear();
            }
            Event::Start(Tag::Paragraph) => {
                if !in_item {
                    current.clear();
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if !in_item {
                    let t = current.trim().to_string();
                    if !t.is_empty() {
                        blocks.push(Block::Paragraph(t));
                    }
                    current.clear();
                }
            }
            Event::Start(Tag::CodeBlock(_)) => {
                current.clear();
            }
            Event::End(TagEnd::CodeBlock) => {
                blocks.push(Block::Code(current.trim_end().to_string()));
                current.clear();
            }
            Event::Start(Tag::Item) => {
                in_item = true;
                current.clear();
            }
            Event::End(TagEnd::Item) => {
                blocks.push(Block::ListItem(current.trim().to_string()));
                in_item = false;
                current.clear();
            }
            Event::Rule => blocks.push(Block::Rule),
            Event::Text(t) | Event::Code(t) => {
                current.push_str(&t);
            }
            Event::SoftBreak | Event::HardBreak => {
                current.push('\n');
            }
            _ => {}
        }
    }
    if !current.trim().is_empty() {
        blocks.push(Block::Paragraph(current.trim().to_string()));
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_basic_markdown() {
        let md = "# Title\n\nHello\n\n- item\n\n```\ncode\n```\n";
        let blocks = render_blocks(md);
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Heading(1, s) if s=="Title"))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Paragraph(s) if s=="Hello"))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::ListItem(s) if s=="item"))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Code(s) if s=="code"))
        );
    }
}
