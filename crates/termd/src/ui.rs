use ratatui::layout::{Constraint, Direction, Layout, Position};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::{App, AppMode};
use crate::statusbar::render_status_bar;

pub fn draw(frame: &mut Frame, app: &mut App) {
    match app.mode {
        AppMode::FilePicker => draw_file_picker(frame, app),
        AppMode::Editing => draw_editor(frame, app),
    }
}

fn draw_file_picker(frame: &mut Frame, app: &mut App) {
    let size = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2), // header (path + blank line)
            Constraint::Min(1),    // file list
            Constraint::Length(1), // separator
            Constraint::Length(1), // status
            Constraint::Length(1), // help
        ])
        .split(size);

    let header_area = chunks[0];
    let list_area = chunks[1];
    let sep_area = chunks[2];
    let status_area = chunks[3];
    let help_area = chunks[4];

    let width = size.width as usize;

    // Header: current directory path
    let cwd_display = format!(
        " ~/{}",
        app.file_picker
            .cwd
            .strip_prefix(dirs_home())
            .unwrap_or(&app.file_picker.cwd)
            .display()
    );
    let header_lines = vec![
        Line::from(Span::styled(
            truncate_str(&cwd_display, width),
            Style::new().fg(Color::Cyan),
        )),
        Line::raw(""),
    ];
    frame.render_widget(Paragraph::new(header_lines), header_area);

    // File list
    let filtered = app.file_picker.filtered_entries();
    let visible_height = list_area.height as usize;

    // Compute scroll offset to keep selected visible
    let scroll = if app.file_picker.selected >= visible_height {
        app.file_picker.selected - visible_height + 1
    } else {
        0
    };

    let mut lines: Vec<Line<'static>> = Vec::with_capacity(visible_height);

    for (view_idx, &(_, entry)) in filtered
        .iter()
        .skip(scroll)
        .take(visible_height)
        .enumerate()
    {
        let is_selected = (scroll + view_idx) == app.file_picker.selected;

        let prefix = if is_selected { " > " } else { "   " };

        let name = if entry.is_dir {
            format!("{}/", entry.name)
        } else {
            entry.name.clone()
        };

        let date_str = entry
            .modified
            .and_then(|t| {
                t.duration_since(std::time::UNIX_EPOCH)
                    .ok()
                    .map(|d| format_date(d.as_secs()))
            })
            .unwrap_or_default();

        // Calculate padding between name and date
        let name_with_prefix = format!("{}{}", prefix, name);
        let right_margin = 1;
        let date_width = date_str.len() + right_margin;
        let padding = if width > name_with_prefix.len() + date_width {
            " ".repeat(width - name_with_prefix.len() - date_width)
        } else {
            " ".to_string()
        };

        let name_style = if is_selected {
            if entry.is_dir {
                Style::new()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED)
            } else {
                Style::new()
                    .fg(Color::White)
                    .add_modifier(Modifier::REVERSED)
            }
        } else if entry.is_dir {
            Style::new().fg(Color::Blue).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(Color::White)
        };

        let date_style = if is_selected {
            Style::new()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::REVERSED)
        } else {
            Style::new().fg(Color::DarkGray)
        };

        let pad_style = if is_selected {
            Style::new().add_modifier(Modifier::REVERSED)
        } else {
            Style::new()
        };

        lines.push(Line::from(vec![
            Span::styled(name_with_prefix, name_style),
            Span::styled(padding, pad_style),
            Span::styled(format!("{} ", date_str), date_style),
        ]));
    }

    // Fill remaining lines
    while lines.len() < visible_height {
        lines.push(Line::raw(""));
    }

    frame.render_widget(Paragraph::new(lines), list_area);

    // Separator
    let sep = "─".repeat(width);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            sep,
            Style::new().fg(Color::DarkGray),
        ))),
        sep_area,
    );

    // Status bar
    let file_count = app.file_picker.file_count();
    let status_left = if app.file_picker.filtering {
        format!(" /{}", app.file_picker.filter)
    } else {
        format!(
            " {} file{}  {}",
            file_count,
            if file_count == 1 { "" } else { "s" },
            cwd_display.trim(),
        )
    };
    let status_padding = if width > status_left.len() {
        " ".repeat(width - status_left.len())
    } else {
        String::new()
    };
    let status_style = Style::new().fg(Color::White).bg(Color::DarkGray);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(status_left, status_style),
            Span::styled(status_padding, status_style),
        ])),
        status_area,
    );

    // Help bar
    let help = render_picker_help_bar(width as u16, app.file_picker.filtering);
    frame.render_widget(Paragraph::new(help), help_area);

    // Hide cursor in picker mode - set it to status bar area
    if app.file_picker.filtering {
        // Show cursor at end of filter text in status bar
        let cursor_x = (1 + 1 + app.file_picker.filter.len()) as u16; // " /" + filter text
        frame.set_cursor_position(Position::new(
            cursor_x.min(status_area.width.saturating_sub(1)),
            status_area.y,
        ));
    }
}

fn draw_editor(frame: &mut Frame, app: &mut App) {
    let size = frame.area();

    // 3-row layout: main editor, status bar, help bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(size);

    let main_area = chunks[0];
    let status_area = chunks[1];
    let help_area = chunks[2];

    // Update document viewport
    app.document.viewport.height = main_area.height as usize;
    app.document.scroll_to_cursor();

    let scroll_offset = app.document.viewport.scroll_offset;
    let visible_height = main_area.height as usize;
    let current_block_idx = app.document.current_block_index();

    // Build visible lines
    let mut visible_lines: Vec<Line<'static>> = Vec::with_capacity(visible_height);

    let line_count = app.document.line_count();
    let end_line = (scroll_offset + visible_height).min(line_count);

    for rope_line in scroll_offset..end_line {
        let block_info = app
            .document
            .blocks
            .iter()
            .enumerate()
            .find(|(_, b)| b.source_lines.contains(&rope_line));

        match block_info {
            Some((block_idx, block)) => {
                let line_in_block = rope_line - block.source_lines.start;
                let is_active = current_block_idx == Some(block_idx);

                if is_active {
                    if line_in_block < block.raw_lines.len() {
                        visible_lines.push(block.raw_lines[line_in_block].clone());
                    } else {
                        visible_lines.push(Line::raw(""));
                    }
                } else if line_in_block < block.rendered.len() {
                    visible_lines.push(block.rendered[line_in_block].clone());
                } else {
                    visible_lines.push(Line::raw(""));
                }
            }
            None => {
                visible_lines.push(Line::raw(""));
            }
        }
    }

    while visible_lines.len() < visible_height {
        visible_lines.push(Line::from(Span::styled(
            "~",
            Style::new().fg(Color::DarkGray),
        )));
    }

    let paragraph = Paragraph::new(visible_lines);
    frame.render_widget(paragraph, main_area);

    // Cursor position
    let cursor_y = app.document.cursor.line.saturating_sub(scroll_offset) as u16;
    let cursor_x = app.document.cursor.col as u16;
    frame.set_cursor_position(Position::new(
        cursor_x.min(main_area.width.saturating_sub(1)),
        cursor_y.min(main_area.height.saturating_sub(1)),
    ));

    // Status bar
    let status_line = render_status_bar(app, status_area.width);
    let status = Paragraph::new(status_line);
    frame.render_widget(status, status_area);

    // Help bar (nano-style)
    let help_line = render_editor_help_bar(help_area.width);
    let help = Paragraph::new(help_line);
    frame.render_widget(help, help_area);
}

fn render_help_bar_from_shortcuts(shortcuts: &[(&str, &str)], width: u16) -> Line<'static> {
    let key_style = Style::new()
        .fg(Color::Black)
        .bg(Color::Gray)
        .add_modifier(Modifier::BOLD);
    let label_style = Style::new().fg(Color::Gray).bg(Color::DarkGray);
    let bg_style = Style::new().bg(Color::DarkGray);

    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut used_width: usize = 0;

    for (key, label) in shortcuts {
        let entry_width = key.len() + label.len();
        if used_width + entry_width > width as usize {
            break;
        }
        spans.push(Span::styled(key.to_string(), key_style));
        spans.push(Span::styled(label.to_string(), label_style));
        used_width += entry_width;
    }

    // Fill remaining width
    if (width as usize) > used_width {
        spans.push(Span::styled(
            " ".repeat(width as usize - used_width),
            bg_style,
        ));
    }

    Line::from(spans)
}

fn render_editor_help_bar(width: u16) -> Line<'static> {
    let shortcuts: &[(&str, &str)] = &[
        ("^S", " Save "),
        ("^O", " Open "),
        ("^Q", " Quit "),
        ("^Z", " Undo "),
        ("^Y", " Redo "),
        ("^C", " Copy "),
        ("^X", " Cut "),
        ("^V", " Paste "),
    ];
    render_help_bar_from_shortcuts(shortcuts, width)
}

fn render_picker_help_bar(width: u16, filtering: bool) -> Line<'static> {
    if filtering {
        let shortcuts: &[(&str, &str)] =
            &[("Esc", " Cancel "), ("Enter", " Open "), ("BS", " Delete ")];
        render_help_bar_from_shortcuts(shortcuts, width)
    } else {
        let shortcuts: &[(&str, &str)] = &[
            ("\u{2191}\u{2193}", " Select "),
            ("Enter", " Open "),
            ("/", " Filter "),
            ("BS", " Parent "),
            ("Esc", " Quit "),
        ];
        render_help_bar_from_shortcuts(shortcuts, width)
    }
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/"))
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let end = max.saturating_sub(3);
        let truncated: String = s.chars().take(end).collect();
        format!("{truncated}...")
    }
}

fn format_date(epoch_secs: u64) -> String {
    // Simple date formatting without external crate
    // Calculate year-month-day from epoch
    let secs_per_day: u64 = 86400;
    let days = epoch_secs / secs_per_day;

    // Days from 1970-01-01
    let (year, month, day) = days_to_date(days);
    format!("{:04}-{:02}-{:02}", year, month, day)
}

fn days_to_date(days: u64) -> (u64, u64, u64) {
    // Adapted from Howard Hinnant's algorithm
    let z = days + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
