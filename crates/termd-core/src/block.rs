use ratatui::text::Line;
use std::ops::Range;

#[derive(Debug, Clone, PartialEq)]
pub enum BlockKind {
    Heading(u8), // level 1-6
    Paragraph,
    CodeBlock(String), // language
    List(bool),        // ordered?
    ListItem,
    BlockQuote,
    Table,
    ThematicBreak,
    HtmlBlock,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub kind: BlockKind,
    pub source_lines: Range<usize>, // line range in rope
    pub rendered: Vec<Line<'static>>,
    pub raw_lines: Vec<Line<'static>>,
}

impl Block {
    pub fn new(kind: BlockKind, source_lines: Range<usize>) -> Self {
        Self {
            kind,
            source_lines,
            rendered: Vec::new(),
            raw_lines: Vec::new(),
        }
    }

    /// Extract source text for this block from the full document text.
    pub fn source_text<'a>(&self, source: &'a str) -> &'a str {
        // Compute byte offset for each line start by scanning for '\n'
        let mut line_starts: Vec<usize> = vec![0];
        for (i, b) in source.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        let total_lines = line_starts.len();
        if self.source_lines.start >= total_lines {
            return "";
        }
        let end_line = self.source_lines.end.min(total_lines);
        if self.source_lines.start >= end_line {
            return "";
        }
        let start_byte = line_starts[self.source_lines.start];
        let end_byte = if end_line < total_lines {
            line_starts[end_line]
        } else {
            source.len()
        };
        let end_byte = end_byte.min(source.len());
        &source[start_byte..end_byte]
    }
}
