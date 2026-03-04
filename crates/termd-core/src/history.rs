const MAX_UNDO: usize = 200;

#[derive(Debug, Clone)]
pub struct History {
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Save current state before a modification. Clears the redo stack.
    pub fn push(&mut self, state: String) {
        if self.undo_stack.len() >= MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(state);
        self.redo_stack.clear();
    }

    /// Undo: pop from undo stack, push current state to redo stack.
    /// Returns the previous state, or None if nothing to undo.
    pub fn undo(&mut self, current: String) -> Option<String> {
        let prev = self.undo_stack.pop()?;
        self.redo_stack.push(current);
        Some(prev)
    }

    /// Redo: pop from redo stack, push current state to undo stack.
    /// Returns the next state, or None if nothing to redo.
    pub fn redo(&mut self, current: String) -> Option<String> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current);
        Some(next)
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
