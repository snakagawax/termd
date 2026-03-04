use ropey::Rope;

/// A position in the document (line, col).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone)]
pub struct Cursor {
    pub line: usize, // 0-indexed line in the Rope
    pub col: usize,  // 0-indexed column (char index)
    /// Selection anchor. When Some, the selection spans from anchor to (line, col).
    pub anchor: Option<Position>,
}

impl Cursor {
    pub fn new() -> Self {
        Self {
            line: 0,
            col: 0,
            anchor: None,
        }
    }

    /// Current position as a Position.
    pub fn pos(&self) -> Position {
        Position {
            line: self.line,
            col: self.col,
        }
    }

    /// Start selection from the current position (if not already selecting).
    pub fn start_selection(&mut self) {
        if self.anchor.is_none() {
            self.anchor = Some(self.pos());
        }
    }

    /// Clear selection.
    pub fn clear_selection(&mut self) {
        self.anchor = None;
    }

    /// Returns (start, end) positions of the selection, ordered.
    /// Returns None if no selection.
    pub fn selection_range(&self) -> Option<(Position, Position)> {
        let anchor = self.anchor?;
        let head = self.pos();
        if (anchor.line, anchor.col) <= (head.line, head.col) {
            Some((anchor, head))
        } else {
            Some((head, anchor))
        }
    }

    /// Whether there is an active selection.
    pub fn has_selection(&self) -> bool {
        self.anchor.is_some() && self.anchor != Some(self.pos())
    }

    /// Set cursor position directly (for mouse click).
    pub fn set_position(&mut self, line: usize, col: usize, rope: &Rope) {
        self.line = line;
        self.col = col;
        self.clamp_to_rope(rope);
    }

    pub fn clamp_to_rope(&mut self, rope: &Rope) {
        let line_count = rope.len_lines();
        if line_count == 0 {
            self.line = 0;
            self.col = 0;
            return;
        }
        if self.line >= line_count {
            self.line = line_count - 1;
        }
        let line_len = line_char_len(rope, self.line);
        if self.col > line_len {
            self.col = line_len;
        }
    }

    pub fn move_up(&mut self, rope: &Rope) {
        if self.line > 0 {
            self.line -= 1;
            let line_len = line_char_len(rope, self.line);
            if self.col > line_len {
                self.col = line_len;
            }
        }
    }

    pub fn move_down(&mut self, rope: &Rope) {
        let line_count = rope.len_lines();
        if line_count == 0 {
            return;
        }
        if self.line + 1 < line_count {
            self.line += 1;
            let line_len = line_char_len(rope, self.line);
            if self.col > line_len {
                self.col = line_len;
            }
        }
    }

    pub fn move_left(&mut self, rope: &Rope) {
        if self.col > 0 {
            self.col -= 1;
        } else if self.line > 0 {
            self.line -= 1;
            self.col = line_char_len(rope, self.line);
        }
    }

    pub fn move_right(&mut self, rope: &Rope) {
        let line_len = line_char_len(rope, self.line);
        if self.col < line_len {
            self.col += 1;
        } else {
            let line_count = rope.len_lines();
            if self.line + 1 < line_count {
                self.line += 1;
                self.col = 0;
            }
        }
    }

    pub fn move_to_line_start(&mut self) {
        self.col = 0;
    }

    pub fn move_to_line_end(&mut self, rope: &Rope) {
        self.col = line_char_len(rope, self.line);
    }
}

impl Default for Cursor {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns the number of characters in a line, excluding the trailing newline.
fn line_char_len(rope: &Rope, line: usize) -> usize {
    if line >= rope.len_lines() {
        return 0;
    }
    let line_slice = rope.line(line);
    let len = line_slice.len_chars();
    // Strip trailing newline
    if len > 0 {
        let last = line_slice.char(len - 1);
        if last == '\n' {
            return len - 1;
        }
    }
    len
}
