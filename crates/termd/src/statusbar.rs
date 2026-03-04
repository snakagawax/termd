use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

use crate::app::App;

pub fn render_status_bar(app: &App, width: u16) -> Line<'static> {
    let filename = app
        .file_path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_else(|| "[New]".to_string());

    let modified = if app.dirty { " [+]" } else { "" };
    let left = format!(" {}{}", filename, modified);

    // Word and character count
    let text = app.document.text();
    let word_count = text.split_whitespace().count();
    let char_count = text.chars().filter(|c| !c.is_whitespace()).count();

    let right = format!(
        "{}W {}C  Ln {} Col {} ",
        word_count,
        char_count,
        app.document.cursor.line + 1,
        app.document.cursor.col + 1
    );

    let style = Style::default().fg(Color::White).bg(Color::DarkGray);

    let middle = app
        .message
        .as_deref()
        .map(|m| format!("  {}", m))
        .unwrap_or_default();

    let content_len = left.len() + middle.len() + right.len();
    let padding = if (width as usize) > content_len {
        " ".repeat(width as usize - content_len)
    } else {
        String::new()
    };

    Line::from(vec![
        Span::styled(left, style),
        Span::styled(middle, style),
        Span::styled(padding, style),
        Span::styled(right, style),
    ])
}
