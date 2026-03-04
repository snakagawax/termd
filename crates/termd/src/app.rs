use std::io::{self, Stdout};
use std::path::PathBuf;
use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use termd_core::Document;

use crate::filepicker::FilePicker;
use crate::input::{handle_key_event, handle_mouse_event, KeyMap};
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    FilePicker,
    Editing,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    // Editing actions
    InsertChar(char),
    DeleteBack,
    DeleteForward,
    NewLine,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    SelectAll,
    // Clipboard
    Copy,
    Cut,
    Paste,
    // Mouse
    MouseClick(u16, u16),
    MouseDragStart(u16, u16),
    MouseDrag(u16, u16),
    ScrollUp,
    ScrollDown,
    Save,
    Quit,
    Undo,
    Redo,
    // File picker actions
    PickerUp,
    PickerDown,
    PickerOpen,
    PickerBack,
    PickerStartFilter,
    PickerFilterChar(char),
    PickerFilterDelete,
    PickerCancelFilter,
    PickerScrollUp,
    PickerScrollDown,
    SwitchToFilePicker,
    None,
}

pub struct App {
    pub mode: AppMode,
    pub document: Document,
    pub file_picker: FilePicker,
    pub key_map: KeyMap,
    pub file_path: Option<PathBuf>,
    pub dirty: bool,
    pub quit: bool,
    pub message: Option<String>,
    pub dragging: bool,
}

impl App {
    pub fn new(file_path: Option<&str>) -> Self {
        let (document, path, mode) = match file_path {
            Some(p) => {
                let path = PathBuf::from(p);
                let doc = if path.exists() {
                    Document::from_file(&path).unwrap_or_else(|_| Document::new(""))
                } else {
                    Document::new("")
                };
                (doc, Some(path), AppMode::Editing)
            }
            None => (Document::new(""), None, AppMode::FilePicker),
        };

        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        Self {
            mode,
            document,
            file_picker: FilePicker::new(cwd),
            key_map: KeyMap::default(),
            file_path: path,
            dirty: false,
            quit: false,
            message: None,
            dragging: false,
        }
    }

    pub fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
        while !self.quit {
            terminal.draw(|frame| ui::draw(frame, self))?;

            if event::poll(Duration::from_millis(100))? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        self.message = None;
                        let action = handle_key_event(
                            key,
                            self.mode,
                            self.file_picker.filtering,
                            &self.key_map,
                        );
                        self.apply_action(action);
                    }
                    Event::Mouse(mouse) => {
                        let action = handle_mouse_event(mouse, self.dragging, self.mode);
                        self.apply_action(action);
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    }

    pub fn apply_action(&mut self, action: Action) {
        match action {
            // File picker actions
            Action::PickerUp => self.file_picker.move_up(),
            Action::PickerDown => self.file_picker.move_down(),
            Action::PickerOpen => {
                if let Some(path) = self.file_picker.open_selected() {
                    self.open_file(path);
                }
            }
            Action::PickerBack => self.file_picker.go_parent(),
            Action::PickerStartFilter => self.file_picker.start_filter(),
            Action::PickerFilterChar(ch) => self.file_picker.add_filter_char(ch),
            Action::PickerFilterDelete => self.file_picker.delete_filter_char(),
            Action::PickerCancelFilter => {
                if self.file_picker.filtering {
                    self.file_picker.cancel_filter();
                } else {
                    self.quit = true;
                }
            }
            Action::PickerScrollUp => self.file_picker.move_up(),
            Action::PickerScrollDown => self.file_picker.move_down(),

            Action::SwitchToFilePicker => {
                // Refresh the picker to show current directory
                let cwd = self
                    .file_path
                    .as_ref()
                    .and_then(|p| p.parent())
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| {
                        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
                    });
                self.file_picker = FilePicker::new(cwd);
                self.mode = AppMode::FilePicker;
            }

            // Editing actions
            Action::InsertChar(ch) => {
                self.document.insert_char(ch);
                self.dirty = true;
            }
            Action::DeleteBack => {
                self.document.delete_char_back();
                self.dirty = true;
            }
            Action::DeleteForward => {
                self.document.delete_char_forward();
                self.dirty = true;
            }
            Action::NewLine => {
                self.document.insert_newline();
                self.dirty = true;
            }
            Action::MoveUp => {
                self.document.clear_selection();
                self.document.move_cursor_up();
            }
            Action::MoveDown => {
                self.document.clear_selection();
                self.document.move_cursor_down();
            }
            Action::MoveLeft => {
                self.document.clear_selection();
                self.document.move_cursor_left();
            }
            Action::MoveRight => {
                self.document.clear_selection();
                self.document.move_cursor_right();
            }
            Action::SelectAll => {
                self.document.select_all();
            }
            // Clipboard
            Action::Copy => {
                if let Some(text) = self.document.selected_text() {
                    clipboard_set(&text);
                    self.message = Some("Copied".to_string());
                }
            }
            Action::Cut => {
                if let Some(text) = self.document.delete_selection() {
                    clipboard_set(&text);
                    self.dirty = true;
                    self.message = Some("Cut".to_string());
                }
            }
            Action::Paste => {
                if let Some(text) = clipboard_get() {
                    self.document.insert_text(&text);
                    self.dirty = true;
                }
            }
            // Mouse
            Action::MouseClick(x, y) => {
                self.dragging = false;
                let (line, col) = self.screen_to_doc(x, y);
                self.document.set_cursor_position(line, col);
            }
            Action::MouseDragStart(x, y) => {
                self.dragging = true;
                let (line, col) = self.screen_to_doc(x, y);
                self.document.set_cursor_position(line, col);
                self.document.start_selection();
            }
            Action::MouseDrag(x, y) => {
                let (line, col) = self.screen_to_doc(x, y);
                self.document
                    .cursor
                    .set_position(line, col, &self.document.rope);
                self.document.scroll_to_cursor();
            }
            Action::ScrollUp => {
                if self.document.viewport.scroll_offset > 0 {
                    self.document.viewport.scroll_offset -= 1;
                }
            }
            Action::ScrollDown => {
                let max = self.document.line_count().saturating_sub(1);
                if self.document.viewport.scroll_offset < max {
                    self.document.viewport.scroll_offset += 1;
                }
            }
            Action::Undo => {
                self.document.undo();
            }
            Action::Redo => {
                self.document.redo();
            }
            Action::Save => {
                if let Some(ref path) = self.file_path {
                    match self.document.save(path) {
                        Ok(()) => {
                            self.dirty = false;
                            self.message = Some("Saved!".to_string());
                        }
                        Err(e) => {
                            self.message = Some(format!("Error saving: {}", e));
                        }
                    }
                } else {
                    self.message = Some("No file path specified".to_string());
                }
            }
            Action::Quit => {
                self.quit = true;
            }
            Action::None => {}
        }
    }

    fn open_file(&mut self, path: PathBuf) {
        let doc = if path.exists() {
            Document::from_file(&path).unwrap_or_else(|_| Document::new(""))
        } else {
            Document::new("")
        };
        self.document = doc;
        self.file_path = Some(path);
        self.dirty = false;
        self.mode = AppMode::Editing;
    }

    /// Convert screen coordinates to document (line, col).
    fn screen_to_doc(&self, x: u16, y: u16) -> (usize, usize) {
        let line = self.document.viewport.scroll_offset + y as usize;
        let col = x as usize;
        (line, col)
    }
}

// -- System clipboard via pbcopy/pbpaste (macOS) --

fn clipboard_set(text: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    if let Ok(mut child) = Command::new("pbcopy").stdin(Stdio::piped()).spawn() {
        if let Some(ref mut stdin) = child.stdin {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

fn clipboard_get() -> Option<String> {
    use std::process::Command;
    Command::new("pbpaste")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
}
