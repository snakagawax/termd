//! Rendering tests: verify draw output via ratatui TestBackend (no TTY needed).

use ratatui::backend::TestBackend;
use ratatui::Terminal;
use termd::app::App;
use termd::ui::draw;

// ─── Helpers ───

fn render(app: &mut App, width: u16, height: u16) -> Terminal<TestBackend> {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, app)).unwrap();
    terminal
}

/// Extract all text from the terminal buffer as a single string.
fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    let buf = terminal.backend().buffer();
    let area = buf.area;
    let mut text = String::new();
    for y in 0..area.height {
        for x in 0..area.width {
            if let Some(cell) = buf.cell(ratatui::layout::Position::new(x, y)) {
                text.push_str(cell.symbol());
            }
        }
        text.push('\n');
    }
    text
}

fn buffer_contains(terminal: &Terminal<TestBackend>, needle: &str) -> bool {
    buffer_text(terminal).contains(needle)
}

// ─── No-Panic Smoke Tests ───

#[test]
fn editing_mode_renders_without_panic() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    render(&mut app, 80, 24);
}

#[test]
fn file_picker_mode_renders_without_panic() {
    let mut app = App::new(None);
    render(&mut app, 80, 24);
}

// ─── Status Bar ───

#[test]
fn status_bar_shows_filename() {
    let mut app = App::new(Some("/tmp/my_notes.md"));
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "my_notes.md"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
}

#[test]
fn status_bar_shows_cursor_position() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "Ln 1"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
    assert!(
        buffer_contains(&terminal, "Col 1"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
}

#[test]
fn status_bar_shows_dirty_indicator() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    app.document.insert_char('x');
    app.dirty = true;
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "[+]"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
}

// ─── Help Bar ───

#[test]
fn help_bar_shows_shortcuts() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "Save"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
    assert!(
        buffer_contains(&terminal, "Quit"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
}

// ─── Editor Content ───

#[test]
fn editor_shows_typed_text() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    app.document.insert_char('H');
    app.document.insert_char('i');
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "Hi"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
}

// ─── Edge Cases: Terminal Size ───

#[test]
fn small_terminal_no_crash() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    render(&mut app, 5, 3);
}

#[test]
fn wide_terminal_no_crash() {
    let mut app = App::new(Some("/tmp/__termd_render_test.md"));
    render(&mut app, 200, 5);
}

#[test]
fn file_picker_small_terminal() {
    let mut app = App::new(None);
    render(&mut app, 10, 5);
}

// ─── Message Display ───

#[test]
fn status_bar_shows_saved_message() {
    let tmp = std::env::temp_dir().join("termd_render_save_test.md");
    let mut app = App::new(Some(tmp.to_str().unwrap()));
    app.document.insert_char('x');
    app.dirty = true;
    // Save
    let action = termd::input::handle_key_event(
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char('s'),
            crossterm::event::KeyModifiers::CONTROL,
        ),
        app.mode,
        app.file_picker.filtering,
        &app.key_map,
    );
    app.apply_action(action);
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "Saved!"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
    let _ = std::fs::remove_file(&tmp);
}

// ─── FilePicker Mode Status ───

#[test]
fn file_picker_help_bar() {
    let mut app = App::new(None);
    let terminal = render(&mut app, 80, 24);
    assert!(
        buffer_contains(&terminal, "Filter"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
    assert!(
        buffer_contains(&terminal, "Open"),
        "buffer:\n{}",
        buffer_text(&terminal)
    );
}
