use crate::block::Block;
use crate::cursor::Cursor;
use crate::history::History;
use crate::parser::parse_blocks;
use crate::renderer::{render_block_raw, render_block_rendered};
use ropey::Rope;
use std::io;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Viewport {
    pub scroll_offset: usize, // first visible line
    pub height: usize,        // visible lines count
}

impl Viewport {
    pub fn new() -> Self {
        Self {
            scroll_offset: 0,
            height: 24,
        }
    }
}

impl Default for Viewport {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct Document {
    pub rope: Rope,
    pub blocks: Vec<Block>,
    pub cursor: Cursor,
    pub viewport: Viewport,
    pub history: History,
}

impl Document {
    pub fn new(text: &str) -> Self {
        let rope = Rope::from_str(text);
        let blocks = build_blocks(text);
        Self {
            rope,
            blocks,
            cursor: Cursor::new(),
            viewport: Viewport::new(),
            history: History::new(),
        }
    }

    /// Maximum file size: 50 MB.
    const MAX_FILE_SIZE: u64 = 50 * 1024 * 1024;

    pub fn from_file(path: &Path) -> io::Result<Self> {
        let meta = std::fs::metadata(path)?;
        if meta.len() > Self::MAX_FILE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "File too large ({:.1} MB, max 50 MB)",
                    meta.len() as f64 / 1_048_576.0
                ),
            ));
        }
        let text = std::fs::read_to_string(path)?;
        Ok(Self::new(&text))
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let text = self.text();
        std::fs::write(path, text)
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    pub fn insert_char(&mut self, ch: char) {
        if self.cursor.has_selection() {
            self.delete_selection();
        }
        self.push_undo();
        let char_idx = self.cursor_char_idx();
        self.rope.insert_char(char_idx, ch);
        self.cursor.col += 1;
        self.reparse();
    }

    pub fn insert_newline(&mut self) {
        if self.cursor.has_selection() {
            self.delete_selection();
        }
        self.push_undo();

        // Check for list continuation before inserting newline
        let current_line = self.cursor.line;
        let line_text = self.rope.line(current_line).to_string();

        if let Some(continuation) = detect_list_continuation(&line_text) {
            if is_empty_list_item(&line_text) {
                // Empty list item -> remove marker, end list
                let line_start = self.rope.line_to_char(current_line);
                let line_len = self.rope.line(current_line).len_chars();
                // Remove the line content but keep the newline if there is one
                let content_end = if line_len > 0 {
                    let last = self.rope.char(line_start + line_len - 1);
                    if last == '\n' {
                        line_start + line_len - 1
                    } else {
                        line_start + line_len
                    }
                } else {
                    line_start
                };
                if content_end > line_start {
                    self.rope.remove(line_start..content_end);
                }
                self.cursor.col = 0;
                self.reparse();
                return;
            }

            // Insert newline + continuation marker
            let char_idx = self.cursor_char_idx();
            let insert_text = format!("\n{}", continuation);
            self.rope.insert(char_idx, &insert_text);
            self.cursor.line += 1;
            self.cursor.col = continuation.len();
            self.reparse();
            return;
        }

        // Default: just insert newline
        let char_idx = self.cursor_char_idx();
        self.rope.insert_char(char_idx, '\n');
        self.cursor.line += 1;
        self.cursor.col = 0;
        self.reparse();
    }

    pub fn delete_char_back(&mut self) {
        if self.cursor.has_selection() {
            self.delete_selection();
            return;
        }
        let char_idx = self.cursor_char_idx();
        if char_idx == 0 {
            return;
        }
        self.push_undo();
        // Move cursor back first
        self.cursor.move_left(&self.rope);
        self.rope.remove(char_idx - 1..char_idx);
        self.reparse();
    }

    pub fn delete_char_forward(&mut self) {
        if self.cursor.has_selection() {
            self.delete_selection();
            return;
        }
        let char_idx = self.cursor_char_idx();
        if char_idx >= self.rope.len_chars() {
            return;
        }
        self.push_undo();
        self.rope.remove(char_idx..char_idx + 1);
        self.cursor.clamp_to_rope(&self.rope);
        self.reparse();
    }

    pub fn delete_to_end_of_line(&mut self) {
        let line_idx = self.cursor.line;
        if line_idx >= self.rope.len_lines() {
            return;
        }
        let line_start = self.rope.line_to_char(line_idx);
        let line_len = self.rope.line(line_idx).len_chars();
        let cursor_offset = self.cursor.col;

        // Don't delete the trailing newline unless cursor is at end of content
        let line_content_len = if line_len > 0 {
            let last_char = self.rope.char(line_start + line_len - 1);
            if last_char == '\n' {
                line_len - 1
            } else {
                line_len
            }
        } else {
            0
        };

        if cursor_offset >= line_content_len {
            return;
        }

        self.push_undo();
        let from = line_start + cursor_offset;
        let to = line_start + line_content_len;
        self.rope.remove(from..to);
        self.cursor.clamp_to_rope(&self.rope);
        self.reparse();
    }

    pub fn reparse(&mut self) {
        let text = self.text();
        self.blocks = build_blocks(&text);
    }

    pub fn current_block_index(&self) -> Option<usize> {
        let line = self.cursor.line;
        self.blocks
            .iter()
            .position(|b| b.source_lines.contains(&line))
    }

    pub fn scroll_to_cursor(&mut self) {
        if self.cursor.line < self.viewport.scroll_offset {
            self.viewport.scroll_offset = self.cursor.line;
        } else if self.cursor.line >= self.viewport.scroll_offset + self.viewport.height {
            self.viewport.scroll_offset = self.cursor.line + 1 - self.viewport.height;
        }
    }

    pub fn move_cursor_up(&mut self) {
        self.cursor.move_up(&self.rope);
        self.scroll_to_cursor();
    }

    pub fn move_cursor_down(&mut self) {
        self.cursor.move_down(&self.rope);
        self.scroll_to_cursor();
    }

    pub fn move_cursor_left(&mut self) {
        self.cursor.move_left(&self.rope);
        self.scroll_to_cursor();
    }

    pub fn move_cursor_right(&mut self) {
        self.cursor.move_right(&self.rope);
        self.scroll_to_cursor();
    }

    pub fn move_cursor_to_line_start(&mut self) {
        self.cursor.move_to_line_start();
    }

    pub fn move_cursor_to_line_end(&mut self) {
        self.cursor.move_to_line_end(&self.rope);
    }

    pub fn page_up(&mut self) {
        let jump = self.viewport.height.max(1);
        for _ in 0..jump {
            if self.cursor.line == 0 {
                break;
            }
            self.cursor.move_up(&self.rope);
        }
        self.scroll_to_cursor();
    }

    pub fn page_down(&mut self) {
        let jump = self.viewport.height.max(1);
        for _ in 0..jump {
            self.cursor.move_down(&self.rope);
        }
        self.scroll_to_cursor();
    }

    pub fn undo(&mut self) {
        let current = self.text();
        if let Some(prev) = self.history.undo(current) {
            self.rope = Rope::from_str(&prev);
            self.cursor.clamp_to_rope(&self.rope);
            self.reparse();
        }
    }

    pub fn redo(&mut self) {
        let current = self.text();
        if let Some(next) = self.history.redo(current) {
            self.rope = Rope::from_str(&next);
            self.cursor.clamp_to_rope(&self.rope);
            self.reparse();
        }
    }

    // ── Selection & Clipboard ──

    /// Set cursor position directly (for mouse click). Clears selection.
    pub fn set_cursor_position(&mut self, line: usize, col: usize) {
        self.cursor.clear_selection();
        self.cursor.set_position(line, col, &self.rope);
        self.scroll_to_cursor();
    }

    /// Start or continue selection from current position, then move cursor.
    pub fn start_selection(&mut self) {
        self.cursor.start_selection();
    }

    /// Clear selection.
    pub fn clear_selection(&mut self) {
        self.cursor.clear_selection();
    }

    /// Get selected text, if any.
    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.cursor.selection_range()?;
        if start == end {
            return None;
        }
        let start_idx = self.pos_to_char_idx(start.line, start.col);
        let end_idx = self.pos_to_char_idx(end.line, end.col);
        Some(self.rope.slice(start_idx..end_idx).to_string())
    }

    /// Delete the selected text and return it. Cursor moves to selection start.
    pub fn delete_selection(&mut self) -> Option<String> {
        let (start, end) = self.cursor.selection_range()?;
        if start == end {
            self.cursor.clear_selection();
            return None;
        }
        self.push_undo();
        let start_idx = self.pos_to_char_idx(start.line, start.col);
        let end_idx = self.pos_to_char_idx(end.line, end.col);
        let text = self.rope.slice(start_idx..end_idx).to_string();
        self.rope.remove(start_idx..end_idx);
        self.cursor.line = start.line;
        self.cursor.col = start.col;
        self.cursor.clear_selection();
        self.cursor.clamp_to_rope(&self.rope);
        self.reparse();
        Some(text)
    }

    /// Insert text at cursor. If there's a selection, replace it.
    pub fn insert_text(&mut self, text: &str) {
        // If there's a selection, delete it first
        if self.cursor.has_selection() {
            self.delete_selection();
        }
        self.push_undo();
        let char_idx = self.cursor_char_idx();
        self.rope.insert(char_idx, text);
        // Advance cursor past inserted text
        for ch in text.chars() {
            if ch == '\n' {
                self.cursor.line += 1;
                self.cursor.col = 0;
            } else {
                self.cursor.col += 1;
            }
        }
        self.cursor.clamp_to_rope(&self.rope);
        self.reparse();
    }

    /// Select all text.
    pub fn select_all(&mut self) {
        use crate::cursor::Position;
        self.cursor.anchor = Some(Position { line: 0, col: 0 });
        let last_line = self.rope.len_lines().saturating_sub(1);
        let last_col = {
            let line = self.rope.line(last_line);
            let len = line.len_chars();
            if len > 0 && line.char(len - 1) == '\n' {
                len - 1
            } else {
                len
            }
        };
        self.cursor.line = last_line;
        self.cursor.col = last_col;
    }

    fn pos_to_char_idx(&self, line: usize, col: usize) -> usize {
        if self.rope.len_chars() == 0 {
            return 0;
        }
        let line = line.min(self.rope.len_lines().saturating_sub(1));
        let line_start = self.rope.line_to_char(line);
        let line_len = self.rope.line(line).len_chars();
        let col = col.min(line_len);
        line_start + col
    }

    // ── Private helpers ──

    fn cursor_char_idx(&self) -> usize {
        if self.rope.len_chars() == 0 {
            return 0;
        }
        let line = self
            .cursor
            .line
            .min(self.rope.len_lines().saturating_sub(1));
        let line_start = self.rope.line_to_char(line);
        let line_len = self.rope.line(line).len_chars();
        let col = self.cursor.col.min(line_len);
        line_start + col
    }

    fn push_undo(&mut self) {
        let state = self.text();
        self.history.push(state);
    }
}

/// Detect if a line is a list item and return the continuation marker for the next line.
/// Returns None if the line is not a list item.
fn detect_list_continuation(line: &str) -> Option<String> {
    let trimmed = line.trim_end_matches('\n');
    let leading_spaces: String = trimmed.chars().take_while(|c| *c == ' ').collect();
    let content = &trimmed[leading_spaces.len()..];

    // Checkbox: - [ ] or - [x] or * [ ] or * [x]
    if let Some(rest) = content
        .strip_prefix("- [x] ")
        .or_else(|| content.strip_prefix("- [X] "))
        .or_else(|| content.strip_prefix("- [ ] "))
        .or_else(|| content.strip_prefix("* [x] "))
        .or_else(|| content.strip_prefix("* [X] "))
        .or_else(|| content.strip_prefix("* [ ] "))
    {
        let _ = rest;
        return Some(format!("{}- [ ] ", leading_spaces));
    }

    // Unordered list: - item, * item, + item
    if let Some(_rest) = content
        .strip_prefix("- ")
        .or_else(|| content.strip_prefix("* "))
        .or_else(|| content.strip_prefix("+ "))
    {
        let marker = &content[..2];
        return Some(format!("{}{}", leading_spaces, marker));
    }

    // Ordered list: 1. item, 2. item, etc.
    let digits: String = content.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() {
        if let Some(rest) = content[digits.len()..].strip_prefix(". ") {
            let _ = rest;
            if let Ok(num) = digits.parse::<usize>() {
                return Some(format!("{}{}. ", leading_spaces, num + 1));
            }
        }
    }

    None
}

/// Check if a line is an empty list item (just the marker with no content).
fn is_empty_list_item(line: &str) -> bool {
    let trimmed = line.trim_end_matches('\n').trim_start_matches(' ');

    // Check patterns: "- ", "* ", "+ ", "- [ ] ", "- [x] ", "1. ", etc.
    trimmed == "-"
        || trimmed == "*"
        || trimmed == "+"
        || trimmed == "- "
        || trimmed == "* "
        || trimmed == "+ "
        || trimmed == "- [ ] "
        || trimmed == "- [x] "
        || trimmed == "- [X] "
        || trimmed == "* [ ] "
        || trimmed == "* [x] "
        || trimmed == "* [X] "
        || trimmed == "- [ ]"
        || trimmed == "- [x]"
        || trimmed == "- [X]"
        || {
            // Ordered: "1. " or just "1."
            let digits: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                false
            } else {
                let rest = &trimmed[digits.len()..];
                rest == "." || rest == ". "
            }
        }
}

/// Parse text into blocks and populate their rendered/raw caches.
fn build_blocks(text: &str) -> Vec<Block> {
    let mut blocks = parse_blocks(text);
    for block in &mut blocks {
        block.rendered = render_block_rendered(block, text);
        block.raw_lines = render_block_raw(block, text);
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let doc = Document::new("");
        assert_eq!(doc.text(), "");
        assert_eq!(doc.line_count(), 1);
    }

    #[test]
    fn test_insert_char() {
        let mut doc = Document::new("");
        doc.insert_char('a');
        assert_eq!(doc.text(), "a");
        assert_eq!(doc.cursor.col, 1);
    }

    #[test]
    fn test_insert_newline() {
        let mut doc = Document::new("hello");
        doc.cursor.col = 5;
        doc.insert_newline();
        assert_eq!(doc.text(), "hello\n");
        assert_eq!(doc.cursor.line, 1);
        assert_eq!(doc.cursor.col, 0);
    }

    #[test]
    fn test_delete_char_back() {
        let mut doc = Document::new("abc");
        doc.cursor.col = 3;
        doc.delete_char_back();
        assert_eq!(doc.text(), "ab");
    }

    #[test]
    fn test_delete_char_forward() {
        let mut doc = Document::new("abc");
        doc.cursor.col = 0;
        doc.delete_char_forward();
        assert_eq!(doc.text(), "bc");
    }

    #[test]
    fn test_undo_redo() {
        let mut doc = Document::new("hello");
        doc.cursor.col = 5;
        doc.insert_char('!');
        assert_eq!(doc.text(), "hello!");
        doc.undo();
        assert_eq!(doc.text(), "hello");
        doc.redo();
        assert_eq!(doc.text(), "hello!");
    }

    #[test]
    fn test_page_up_down() {
        let mut doc = Document::new("a\nb\nc\nd\ne\nf\ng\nh\ni\nj\n");
        doc.viewport.height = 3;
        doc.page_down();
        assert_eq!(doc.cursor.line, 3);
        doc.page_up();
        assert_eq!(doc.cursor.line, 0);
    }

    #[test]
    fn test_list_continuation_unordered() {
        let mut doc = Document::new("- item1");
        doc.cursor.line = 0;
        doc.cursor.col = 7;
        doc.insert_newline();
        assert_eq!(doc.text(), "- item1\n- ");
        assert_eq!(doc.cursor.line, 1);
        assert_eq!(doc.cursor.col, 2);
    }

    #[test]
    fn test_list_continuation_ordered() {
        let mut doc = Document::new("1. first");
        doc.cursor.line = 0;
        doc.cursor.col = 8;
        doc.insert_newline();
        assert_eq!(doc.text(), "1. first\n2. ");
        assert_eq!(doc.cursor.line, 1);
        assert_eq!(doc.cursor.col, 3);
    }

    #[test]
    fn test_list_continuation_checkbox() {
        let mut doc = Document::new("- [x] done");
        doc.cursor.line = 0;
        doc.cursor.col = 10;
        doc.insert_newline();
        assert_eq!(doc.text(), "- [x] done\n- [ ] ");
        assert_eq!(doc.cursor.line, 1);
        assert_eq!(doc.cursor.col, 6);
    }

    #[test]
    fn test_list_continuation_empty_item_ends_list() {
        let mut doc = Document::new("- item1\n- ");
        doc.cursor.line = 1;
        doc.cursor.col = 2;
        doc.insert_newline();
        // Empty list item should be cleared
        assert_eq!(doc.text(), "- item1\n");
        assert_eq!(doc.cursor.line, 1);
        assert_eq!(doc.cursor.col, 0);
    }

    #[test]
    fn test_list_detect_continuation() {
        assert_eq!(detect_list_continuation("- hello"), Some("- ".to_string()));
        assert_eq!(detect_list_continuation("* world"), Some("* ".to_string()));
        assert_eq!(
            detect_list_continuation("1. first"),
            Some("2. ".to_string())
        );
        assert_eq!(
            detect_list_continuation("10. tenth"),
            Some("11. ".to_string())
        );
        assert_eq!(
            detect_list_continuation("- [x] done"),
            Some("- [ ] ".to_string())
        );
        assert_eq!(
            detect_list_continuation("- [ ] todo"),
            Some("- [ ] ".to_string())
        );
        assert_eq!(
            detect_list_continuation("  - indented"),
            Some("  - ".to_string())
        );
        assert_eq!(detect_list_continuation("just text"), None);
        assert_eq!(detect_list_continuation(""), None);
    }

    #[test]
    fn test_is_empty_list_item() {
        assert!(is_empty_list_item("- "));
        assert!(is_empty_list_item("* "));
        assert!(is_empty_list_item("1. "));
        assert!(is_empty_list_item("- [ ] "));
        assert!(!is_empty_list_item("- hello"));
        assert!(!is_empty_list_item("1. hello"));
    }

    #[test]
    fn test_scroll_to_cursor() {
        let mut doc = Document::new("a\nb\nc\nd\ne\n");
        doc.viewport.height = 2;
        doc.viewport.scroll_offset = 0;
        doc.cursor.line = 3;
        doc.scroll_to_cursor();
        assert!(doc.viewport.scroll_offset > 0);
    }
}
