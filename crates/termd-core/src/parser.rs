use crate::block::{Block, BlockKind};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// Parse markdown text into a flat list of blocks.
pub fn parse_blocks(text: &str) -> Vec<Block> {
    if text.is_empty() {
        return vec![];
    }

    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let parser = Parser::new_ext(text, options).into_offset_iter();

    // Pre-compute line starts for byte-offset-to-line mapping
    let line_starts = compute_line_starts(text);

    let mut blocks: Vec<Block> = Vec::new();
    let mut stack: Vec<(BlockKind, usize)> = Vec::new(); // (kind, start_byte)

    for (event, range) in parser {
        match event {
            Event::Start(tag) => {
                let kind = tag_to_block_kind(&tag);
                if let Some(kind) = kind {
                    // Only track outermost blocks, or specific nested ones
                    if stack.is_empty() || matches!(kind, BlockKind::ListItem) {
                        stack.push((kind, range.start));
                    } else {
                        // Nested block inside another - push to stack but
                        // we'll only emit the outermost
                        stack.push((kind, range.start));
                    }
                }
            }
            Event::End(tag_end) => {
                if is_block_tag_end(&tag_end) {
                    if let Some((kind, start_byte)) = stack.pop() {
                        let end_byte = range.end;
                        // Only emit blocks at the top level (stack empty) or ListItems
                        if stack.is_empty() || matches!(kind, BlockKind::ListItem) {
                            let start_line = byte_to_line(&line_starts, start_byte);
                            let end_line = byte_to_line(&line_starts, end_byte);
                            // end_line is inclusive in the range, so +1 for exclusive
                            let end_line_exclusive = (end_line + 1).min(count_lines(text));
                            // Skip ListItem if parent List is on the stack - we want flat output
                            if matches!(kind, BlockKind::ListItem) && !stack.is_empty() {
                                // Don't emit individual list items when nested in a list
                                continue;
                            }
                            blocks.push(Block::new(kind, start_line..end_line_exclusive));
                        }
                    }
                }
            }
            Event::Rule => {
                let start_line = byte_to_line(&line_starts, range.start);
                let end_line = byte_to_line(&line_starts, range.end);
                let end_line_exclusive = (end_line + 1).min(count_lines(text));
                if stack.is_empty() {
                    blocks.push(Block::new(
                        BlockKind::ThematicBreak,
                        start_line..end_line_exclusive,
                    ));
                }
            }
            Event::Html(html_text) => {
                if stack.is_empty() {
                    let start_line = byte_to_line(&line_starts, range.start);
                    let end_line = byte_to_line(&line_starts, range.end);
                    let end_line_exclusive = (end_line + 1).min(count_lines(text));
                    let _ = html_text; // suppress unused warning
                    blocks.push(Block::new(
                        BlockKind::HtmlBlock,
                        start_line..end_line_exclusive,
                    ));
                }
            }
            _ => {
                // Text, Code, Emphasis, Strong, etc. are inline events, skip
            }
        }
    }

    // If no blocks parsed (e.g. whitespace-only text), produce an empty paragraph
    if blocks.is_empty() && !text.trim().is_empty() {
        blocks.push(Block::new(BlockKind::Paragraph, 0..count_lines(text)));
    }

    blocks
}

fn tag_to_block_kind(tag: &Tag) -> Option<BlockKind> {
    match tag {
        Tag::Heading { level, .. } => {
            let lvl = match level {
                pulldown_cmark::HeadingLevel::H1 => 1,
                pulldown_cmark::HeadingLevel::H2 => 2,
                pulldown_cmark::HeadingLevel::H3 => 3,
                pulldown_cmark::HeadingLevel::H4 => 4,
                pulldown_cmark::HeadingLevel::H5 => 5,
                pulldown_cmark::HeadingLevel::H6 => 6,
            };
            Some(BlockKind::Heading(lvl))
        }
        Tag::Paragraph => Some(BlockKind::Paragraph),
        Tag::CodeBlock(kind) => {
            let lang = match kind {
                CodeBlockKind::Fenced(lang) => lang.to_string(),
                CodeBlockKind::Indented => String::new(),
            };
            Some(BlockKind::CodeBlock(lang))
        }
        Tag::List(first_item) => Some(BlockKind::List(first_item.is_some())),
        Tag::Item => Some(BlockKind::ListItem),
        Tag::BlockQuote(_) => Some(BlockKind::BlockQuote),
        Tag::Table(_) => Some(BlockKind::Table),
        Tag::HtmlBlock => Some(BlockKind::HtmlBlock),
        _ => None,
    }
}

fn is_block_tag_end(tag_end: &TagEnd) -> bool {
    matches!(
        tag_end,
        TagEnd::Heading(_)
            | TagEnd::Paragraph
            | TagEnd::CodeBlock
            | TagEnd::List(_)
            | TagEnd::Item
            | TagEnd::BlockQuote(_)
            | TagEnd::Table
            | TagEnd::HtmlBlock
    )
}

/// Build a list of byte offsets where each line starts.
fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, ch) in text.char_indices() {
        if ch == '\n' {
            starts.push(i + 1);
        }
    }
    starts
}

/// Convert a byte offset to a 0-indexed line number.
fn byte_to_line(line_starts: &[usize], byte_offset: usize) -> usize {
    match line_starts.binary_search(&byte_offset) {
        Ok(line) => line,
        Err(line) => {
            if line > 0 {
                line - 1
            } else {
                0
            }
        }
    }
}

/// Count the number of lines in the text.
fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let count = text.lines().count();
    // If text ends with newline, lines() doesn't count the trailing empty line
    // but for our purposes we consider it
    if text.ends_with('\n') {
        count + 1
    } else {
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_heading() {
        let blocks = parse_blocks("# Hello\n");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Heading(1));
    }

    #[test]
    fn test_parse_paragraph() {
        let blocks = parse_blocks("Hello world\n");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Paragraph);
    }

    #[test]
    fn test_parse_multiple_blocks() {
        let text = "# Title\n\nSome paragraph\n\n## Subtitle\n";
        let blocks = parse_blocks(text);
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[0].kind, BlockKind::Heading(1));
        assert_eq!(blocks[1].kind, BlockKind::Paragraph);
        assert_eq!(blocks[2].kind, BlockKind::Heading(2));
    }

    #[test]
    fn test_parse_code_block() {
        let text = "```rust\nfn main() {}\n```\n";
        let blocks = parse_blocks(text);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::CodeBlock("rust".to_string()));
    }

    #[test]
    fn test_parse_list() {
        let text = "- item 1\n- item 2\n";
        let blocks = parse_blocks(text);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::List(false));
    }

    #[test]
    fn test_parse_empty() {
        let blocks = parse_blocks("");
        assert!(blocks.is_empty());
    }

    #[test]
    fn test_parse_thematic_break() {
        let text = "---\n";
        let blocks = parse_blocks(text);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::ThematicBreak);
    }
}
