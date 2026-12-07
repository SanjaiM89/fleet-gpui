use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading(u8, String),
    Paragraph(String),
    Code(String),
    ListItem(String),
    Quote(String),
    Image(String, String),
    Rule,
}

pub fn render_blocks(markdown: &str) -> Vec<Block> {
    let parser = Parser::new(markdown);
    let mut blocks = Vec::new();
    let mut current = String::new();
    let mut heading: Option<u8> = None;
    let mut in_item = false;
    let mut quote_depth = 0usize;
    let mut list_stack: Vec<Option<u64>> = Vec::new();
    let mut item_depth = 0usize;
    let mut link_stack: Vec<String> = Vec::new();
    let mut image: Option<(String, String)> = None;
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
                if !in_item && quote_depth == 0 {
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
                item_depth = list_stack.len();
                current.clear();
            }
            Event::End(TagEnd::Item) => {
                let indent = "  ".repeat(item_depth.saturating_sub(1));
                let marker = match list_stack.last_mut() {
                    Some(Some(n)) => {
                        let m = format!("{n}. ");
                        *n += 1;
                        m
                    }
                    _ => "- ".to_string(),
                };
                blocks.push(Block::ListItem(format!(
                    "{indent}{marker}{}",
                    current.trim()
                )));
                in_item = false;
                current.clear();
            }
            Event::Start(Tag::List(start)) => list_stack.push(start),
            Event::End(TagEnd::List(_)) => {
                list_stack.pop();
            }
            Event::Start(Tag::BlockQuote(_)) => {
                quote_depth += 1;
                current.clear();
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                quote_depth = quote_depth.saturating_sub(1);
                let t = current.trim().to_string();
                if !t.is_empty() {
                    blocks.push(Block::Quote(t));
                }
                current.clear();
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                link_stack.push(dest_url.to_string());
            }
            Event::End(TagEnd::Link) => {
                if let Some(url) = link_stack.pop()
                    && !url.is_empty()
                {
                    current.push_str(&format!(" ({url})"));
                }
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                image = Some((String::new(), dest_url.to_string()));
            }
            Event::End(TagEnd::Image) => {
                if let Some((alt, src)) = image.take() {
                    blocks.push(Block::Image(alt, src));
                }
            }
            Event::Rule => blocks.push(Block::Rule),
            Event::Text(t) | Event::Code(t) => {
                if let Some((alt, _)) = image.as_mut() {
                    alt.push_str(&t);
                } else {
                    current.push_str(&t);
                }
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
                .any(|b| matches!(b, Block::ListItem(s) if s == "- item"))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Code(s) if s=="code"))
        );
    }

    #[test]
    fn renders_links_images_quotes_and_ordered_lists() {
        let md = "> quoted\n\n1. one\n2. two\n\n[site](https://example.com)\n\n![alt](img.png)\n";
        let blocks = render_blocks(md);
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Quote(s) if s == "quoted"))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::ListItem(s) if s.starts_with("1. one")))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::ListItem(s) if s.starts_with("2. two")))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Paragraph(s) if s.contains("https://example.com")))
        );
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, Block::Image(alt, src) if alt == "alt" && src == "img.png"))
        );
    }
}
