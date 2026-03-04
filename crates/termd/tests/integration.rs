//! Integration tests: key press → action resolution → app state change.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use termd::app::{App, AppMode};
use termd::input::handle_key_event;

// ─── Helpers ───

fn make_key(code: KeyCode, ctrl: bool, shift: bool) -> KeyEvent {
    let mut modifiers = KeyModifiers::NONE;
    if ctrl {
        modifiers |= KeyModifiers::CONTROL;
    }
    if shift {
        modifiers |= KeyModifiers::SHIFT;
    }
    KeyEvent::new(code, modifiers)
}

/// Simulate a full key-press cycle: key event → action resolution → apply.
fn send_key(app: &mut App, code: KeyCode, ctrl: bool, shift: bool) {
    let key = make_key(code, ctrl, shift);
    let action = handle_key_event(key, app.mode, app.file_picker.filtering, &app.key_map);
    app.apply_action(action);
}

/// Type a plain string character by character.
fn type_str(app: &mut App, s: &str) {
    for ch in s.chars() {
        send_key(app, KeyCode::Char(ch), false, false);
    }
}

/// Create an App in editing mode with an empty document.
fn new_editing_app() -> App {
    App::new(Some("/tmp/termd_test_nonexistent_placeholder.md"))
}

// ─── Text Input / Deletion ───

#[test]
fn text_input() {
    let mut app = new_editing_app();
    type_str(&mut app, "abc");
    assert_eq!(app.document.text(), "abc");
}

#[test]
fn backspace() {
    let mut app = new_editing_app();
    type_str(&mut app, "abc");
    send_key(&mut app, KeyCode::Backspace, false, false);
    assert_eq!(app.document.text(), "ab");
}

#[test]
fn delete_forward_with_delete_key() {
    let mut app = new_editing_app();
    type_str(&mut app, "abc");
    // Move cursor to beginning
    for _ in 0..3 {
        send_key(&mut app, KeyCode::Left, false, false);
    }
    send_key(&mut app, KeyCode::Delete, false, false);
    assert_eq!(app.document.text(), "bc");
}

#[test]
fn delete_forward_with_ctrl_d() {
    let mut app = new_editing_app();
    type_str(&mut app, "abc");
    for _ in 0..3 {
        send_key(&mut app, KeyCode::Left, false, false);
    }
    send_key(&mut app, KeyCode::Char('d'), true, false);
    assert_eq!(app.document.text(), "bc");
}

// ─── Cursor Movement ───

#[test]
fn cursor_arrows() {
    let mut app = new_editing_app();
    type_str(&mut app, "ab");
    send_key(&mut app, KeyCode::Enter, false, false);
    type_str(&mut app, "cd");
    // Cursor at line 1, col 2
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 2);

    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.col, 1);

    send_key(&mut app, KeyCode::Up, false, false);
    assert_eq!(app.document.cursor.line, 0);
    assert_eq!(app.document.cursor.col, 1);

    send_key(&mut app, KeyCode::Right, false, false);
    assert_eq!(app.document.cursor.col, 2);

    send_key(&mut app, KeyCode::Down, false, false);
    assert_eq!(app.document.cursor.line, 1);
}

// ─── Cursor Boundary ───

#[test]
fn cursor_left_at_doc_start() {
    let mut app = new_editing_app();
    // Empty doc, cursor at 0,0
    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.line, 0);
    assert_eq!(app.document.cursor.col, 0);
}

#[test]
fn cursor_right_at_doc_end() {
    let mut app = new_editing_app();
    type_str(&mut app, "a");
    let line = app.document.cursor.line;
    let col = app.document.cursor.col;
    send_key(&mut app, KeyCode::Right, false, false);
    // Single line, no newline, so cursor stays
    assert_eq!(app.document.cursor.line, line);
    assert_eq!(app.document.cursor.col, col);
}

#[test]
fn backspace_on_empty_doc() {
    let mut app = new_editing_app();
    send_key(&mut app, KeyCode::Backspace, false, false);
    assert_eq!(app.document.text(), "");
    assert_eq!(app.document.cursor.line, 0);
    assert_eq!(app.document.cursor.col, 0);
}

// ─── Quit ───

#[test]
fn ctrl_q_quit() {
    let mut app = new_editing_app();
    assert!(!app.quit);
    send_key(&mut app, KeyCode::Char('q'), true, false);
    assert!(app.quit);
}

#[test]
fn ctrl_w_quit() {
    let mut app = new_editing_app();
    assert!(!app.quit);
    send_key(&mut app, KeyCode::Char('w'), true, false);
    assert!(app.quit);
}

// ─── Undo / Redo ───

#[test]
fn undo_single_char() {
    let mut app = new_editing_app();
    type_str(&mut app, "hello");
    assert_eq!(app.document.text(), "hello");
    send_key(&mut app, KeyCode::Char('z'), true, false);
    assert_eq!(app.document.text(), "hell");
}

#[test]
fn redo_after_undo() {
    let mut app = new_editing_app();
    type_str(&mut app, "hello");
    send_key(&mut app, KeyCode::Char('z'), true, false);
    assert_eq!(app.document.text(), "hell");
    send_key(&mut app, KeyCode::Char('y'), true, false);
    assert_eq!(app.document.text(), "hello");
}

#[test]
fn undo_exhausted_is_noop() {
    let mut app = new_editing_app();
    // No edits, undo should be no-op
    send_key(&mut app, KeyCode::Char('z'), true, false);
    assert_eq!(app.document.text(), "");
}

#[test]
fn new_edit_clears_redo_stack() {
    let mut app = new_editing_app();
    type_str(&mut app, "abc");
    send_key(&mut app, KeyCode::Char('z'), true, false); // undo 'c'
    assert_eq!(app.document.text(), "ab");
    type_str(&mut app, "x"); // new edit clears redo
    assert_eq!(app.document.text(), "abx");
    send_key(&mut app, KeyCode::Char('y'), true, false); // redo → nothing
    assert_eq!(app.document.text(), "abx");
}

// ─── Select All ───

#[test]
fn select_all() {
    let mut app = new_editing_app();
    type_str(&mut app, "hello world");
    send_key(&mut app, KeyCode::Char('a'), true, false);
    assert_eq!(
        app.document.selected_text(),
        Some("hello world".to_string())
    );
}

// ─── File Picker Toggle ───

#[test]
fn ctrl_o_switches_to_picker() {
    let mut app = new_editing_app();
    assert_eq!(app.mode, AppMode::Editing);
    send_key(&mut app, KeyCode::Char('o'), true, false);
    assert_eq!(app.mode, AppMode::FilePicker);
}

// ─── Save ───

#[test]
fn save_resets_dirty_flag() {
    let tmp = std::env::temp_dir().join("termd_test_save_integration.md");
    let mut app = App::new(Some(tmp.to_str().unwrap()));
    type_str(&mut app, "content");
    assert!(app.dirty);
    send_key(&mut app, KeyCode::Char('s'), true, false);
    assert!(!app.dirty);
    assert_eq!(app.message, Some("Saved!".to_string()));
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn save_without_path_shows_error() {
    let mut app = App::new(None);
    app.mode = AppMode::Editing;
    type_str(&mut app, "text");
    send_key(&mut app, KeyCode::Char('s'), true, false);
    assert_eq!(app.message, Some("No file path specified".to_string()));
}

// ─── Tab ───

#[test]
fn tab_inserts_tab_char() {
    let mut app = new_editing_app();
    send_key(&mut app, KeyCode::Tab, false, false);
    assert_eq!(app.document.text(), "\t");
}

// ─── List Continuation ───

#[test]
fn list_auto_continuation() {
    let mut app = new_editing_app();
    type_str(&mut app, "- item");
    send_key(&mut app, KeyCode::Enter, false, false);
    assert_eq!(app.document.text(), "- item\n- ");
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 2);
}

// ─── Dirty Flag ───

#[test]
fn dirty_set_on_edit() {
    let mut app = new_editing_app();
    app.dirty = false;
    type_str(&mut app, "x");
    assert!(app.dirty);
}

#[test]
fn dirty_not_set_on_cursor_move() {
    let mut app = new_editing_app();
    type_str(&mut app, "text");
    app.dirty = false;
    send_key(&mut app, KeyCode::Left, false, false);
    assert!(!app.dirty);
    send_key(&mut app, KeyCode::Right, false, false);
    assert!(!app.dirty);
    send_key(&mut app, KeyCode::Up, false, false);
    assert!(!app.dirty);
    send_key(&mut app, KeyCode::Down, false, false);
    assert!(!app.dirty);
}

// ─── Multi-byte Characters ───

#[test]
fn multibyte_input() {
    let mut app = new_editing_app();
    type_str(&mut app, "日本語");
    assert_eq!(app.document.text(), "日本語");
}

#[test]
fn multibyte_backspace() {
    let mut app = new_editing_app();
    type_str(&mut app, "日本語");
    send_key(&mut app, KeyCode::Backspace, false, false);
    assert_eq!(app.document.text(), "日本");
}

#[test]
fn multibyte_cursor_movement() {
    let mut app = new_editing_app();
    type_str(&mut app, "日本語");
    assert_eq!(app.document.cursor.col, 3);
    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.col, 2);
    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.col, 1);
}

// ─── FilePicker Mode ───

#[test]
fn picker_j_k_navigation() {
    let mut app = App::new(None);
    assert_eq!(app.mode, AppMode::FilePicker);
    let initial = app.file_picker.selected;
    send_key(&mut app, KeyCode::Char('j'), false, false);
    if app.file_picker.entries.len() > 1 {
        assert_eq!(app.file_picker.selected, initial + 1);
    }
    send_key(&mut app, KeyCode::Char('k'), false, false);
    assert_eq!(app.file_picker.selected, initial);
}

#[test]
fn picker_filter_mode() {
    let mut app = App::new(None);
    assert!(!app.file_picker.filtering);
    send_key(&mut app, KeyCode::Char('/'), false, false);
    assert!(app.file_picker.filtering);
    send_key(&mut app, KeyCode::Char('a'), false, false);
    assert_eq!(app.file_picker.filter, "a");
    send_key(&mut app, KeyCode::Esc, false, false);
    assert!(!app.file_picker.filtering);
    assert!(app.file_picker.filter.is_empty());
}

#[test]
fn picker_esc_quits_when_not_filtering() {
    let mut app = App::new(None);
    assert!(!app.quit);
    send_key(&mut app, KeyCode::Esc, false, false);
    assert!(app.quit);
}

// ─── Line Splitting / Joining ───

#[test]
fn enter_splits_line_at_cursor() {
    let mut app = new_editing_app();
    type_str(&mut app, "hello");
    // Move cursor to col 3 ("hel|lo")
    send_key(&mut app, KeyCode::Left, false, false);
    send_key(&mut app, KeyCode::Left, false, false);
    send_key(&mut app, KeyCode::Enter, false, false);
    assert_eq!(app.document.text(), "hel\nlo");
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 0);
}

#[test]
fn backspace_joins_lines() {
    let mut app = new_editing_app();
    type_str(&mut app, "ab");
    send_key(&mut app, KeyCode::Enter, false, false);
    type_str(&mut app, "cd");
    // Cursor at line 1, col 2. Move to line 1, col 0.
    send_key(&mut app, KeyCode::Left, false, false);
    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 0);
    // Backspace joins with previous line
    send_key(&mut app, KeyCode::Backspace, false, false);
    assert_eq!(app.document.text(), "abcd");
    assert_eq!(app.document.cursor.line, 0);
    assert_eq!(app.document.cursor.col, 2);
}

// ─── Selection Replace ───

#[test]
fn select_all_then_type_replaces() {
    let mut app = new_editing_app();
    type_str(&mut app, "old text");
    send_key(&mut app, KeyCode::Char('a'), true, false); // select all
    type_str(&mut app, "x");
    assert_eq!(app.document.text(), "x");
}

#[test]
fn select_all_then_backspace_deletes() {
    let mut app = new_editing_app();
    type_str(&mut app, "delete me");
    send_key(&mut app, KeyCode::Char('a'), true, false);
    send_key(&mut app, KeyCode::Backspace, false, false);
    assert_eq!(app.document.text(), "");
}

// ─── Cursor Line Wrapping ───

#[test]
fn cursor_right_wraps_to_next_line() {
    let mut app = new_editing_app();
    type_str(&mut app, "ab");
    send_key(&mut app, KeyCode::Enter, false, false);
    type_str(&mut app, "cd");
    // Go to end of line 0 via Up (col stays at 2, which is end of "ab")
    send_key(&mut app, KeyCode::Up, false, false);
    assert_eq!(app.document.cursor.line, 0);
    assert_eq!(app.document.cursor.col, 2);
    // Right at end of line wraps to next line col 0
    send_key(&mut app, KeyCode::Right, false, false);
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 0);
}

#[test]
fn cursor_left_wraps_to_previous_line() {
    let mut app = new_editing_app();
    type_str(&mut app, "ab");
    send_key(&mut app, KeyCode::Enter, false, false);
    type_str(&mut app, "cd");
    // Move to line 1, col 0
    send_key(&mut app, KeyCode::Left, false, false);
    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 0);
    // Left should wrap to line 0, end
    send_key(&mut app, KeyCode::Left, false, false);
    assert_eq!(app.document.cursor.line, 0);
    assert_eq!(app.document.cursor.col, 2);
}

// ─── Scroll ───

#[test]
fn scroll_offset_updates_on_cursor_move() {
    let mut app = new_editing_app();
    app.document.viewport.height = 3;
    // Type 5 lines
    for i in 0..5 {
        type_str(&mut app, &format!("line{}", i));
        send_key(&mut app, KeyCode::Enter, false, false);
    }
    // insert_newline doesn't trigger scroll; cursor move does.
    // Move up then down to trigger scroll_to_cursor.
    send_key(&mut app, KeyCode::Up, false, false);
    send_key(&mut app, KeyCode::Down, false, false);
    assert!(
        app.document.viewport.scroll_offset > 0,
        "scroll_offset={}, cursor.line={}",
        app.document.viewport.scroll_offset,
        app.document.cursor.line,
    );
}

// ─── Ordered List Continuation ───

#[test]
fn ordered_list_continuation() {
    let mut app = new_editing_app();
    type_str(&mut app, "1. first");
    send_key(&mut app, KeyCode::Enter, false, false);
    assert_eq!(app.document.text(), "1. first\n2. ");
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 3);
}

#[test]
fn empty_list_item_removes_marker() {
    let mut app = new_editing_app();
    type_str(&mut app, "- item");
    send_key(&mut app, KeyCode::Enter, false, false);
    // Now on "- " (empty list item). Enter again should remove marker.
    send_key(&mut app, KeyCode::Enter, false, false);
    assert_eq!(app.document.text(), "- item\n");
    assert_eq!(app.document.cursor.line, 1);
    assert_eq!(app.document.cursor.col, 0);
}

// ─── Clipboard (macOS only) ───

#[cfg(target_os = "macos")]
#[test]
fn copy_paste_roundtrip() {
    let mut app = new_editing_app();
    type_str(&mut app, "hello");
    send_key(&mut app, KeyCode::Char('a'), true, false); // select all
    send_key(&mut app, KeyCode::Char('c'), true, false); // copy
    assert_eq!(app.message, Some("Copied".to_string()));
    // Clear selection, move to end
    send_key(&mut app, KeyCode::Right, false, false);
    send_key(&mut app, KeyCode::Char('v'), true, false); // paste
    assert!(app.document.text().contains("hello"));
}
