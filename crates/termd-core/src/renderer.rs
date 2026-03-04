use crate::block::{Block, BlockKind};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

/// Render a block in "rendered" mode: hide markdown syntax, apply visual styles.
pub fn render_block_rendered(block: &Block, source: &str) -> Vec<Line<'static>> {
    let block_text = block.source_text(source);
    match &block.kind {
        BlockKind::Heading(level) => render_heading_rendered(block_text, *level),
        BlockKind::Paragraph => render_paragraph_rendered(block_text),
        BlockKind::CodeBlock(lang) => render_code_block_rendered(block_text, lang),
        BlockKind::List(ordered) => render_list_rendered(block_text, *ordered),
        BlockKind::ListItem => render_list_rendered(block_text, false),
        BlockKind::BlockQuote => render_blockquote_rendered(block_text),
        BlockKind::Table => render_table_rendered(block_text),
        BlockKind::ThematicBreak => render_thematic_break_rendered(),
        BlockKind::HtmlBlock => render_html_block_rendered(block_text),
    }
}

/// Render a block in "raw" mode: show source with syntax coloring.
pub fn render_block_raw(block: &Block, source: &str) -> Vec<Line<'static>> {
    let block_text = block.source_text(source);
    match &block.kind {
        BlockKind::Heading(_) => render_heading_raw(block_text),
        BlockKind::Paragraph => render_paragraph_raw(block_text),
        BlockKind::CodeBlock(_) => render_code_block_raw(block_text),
        BlockKind::List(_) | BlockKind::ListItem => render_list_raw(block_text),
        BlockKind::BlockQuote => render_blockquote_raw(block_text),
        BlockKind::Table => render_table_raw(block_text),
        BlockKind::ThematicBreak => render_thematic_break_raw(block_text),
        BlockKind::HtmlBlock => render_html_block_raw(block_text),
    }
}

// ── Rendered mode helpers ──────────────────────────────────────────────

fn render_heading_rendered(text: &str, level: u8) -> Vec<Line<'static>> {
    // Strip leading '#' markers and space
    let content = text
        .lines()
        .map(|l| {
            let trimmed = l.trim_start_matches('#').trim_start();
            trimmed.to_string()
        })
        .collect::<Vec<_>>()
        .join(" ");

    match level {
        1 => {
            // H1: bg + left bar + bold + bright color (full decoration)
            let bar = Span::styled("▌", Style::new().fg(Color::Cyan));
            let text = Span::styled(
                format!(" {} ", content),
                Style::new()
                    .fg(Color::White)
                    .bg(Color::Indexed(236))
                    .add_modifier(Modifier::BOLD),
            );
            vec![Line::from(vec![bar, text])]
        }
        2 => {
            // H2: thick left bar + bold + bright color
            let bar = Span::styled("▌ ", Style::new().fg(Color::LightCyan));
            let text = Span::styled(
                content,
                Style::new()
                    .fg(Color::LightCyan)
                    .add_modifier(Modifier::BOLD),
            );
            vec![Line::from(vec![bar, text])]
        }
        3 => {
            // H3: thin left bar + bold + color
            let bar = Span::styled("▎ ", Style::new().fg(Color::LightGreen));
            let text = Span::styled(
                content,
                Style::new()
                    .fg(Color::LightGreen)
                    .add_modifier(Modifier::BOLD),
            );
            vec![Line::from(vec![bar, text])]
        }
        4 => {
            // H4: bold + color
            vec![Line::from(Span::styled(
                content,
                Style::new()
                    .fg(Color::LightYellow)
                    .add_modifier(Modifier::BOLD),
            ))]
        }
        5 => {
            // H5: color only
            vec![Line::from(Span::styled(
                content,
                Style::new().fg(Color::LightMagenta),
            ))]
        }
        _ => {
            // H6: dim
            vec![Line::from(Span::styled(
                content,
                Style::new().fg(Color::DarkGray),
            ))]
        }
    }
}

fn render_paragraph_rendered(text: &str) -> Vec<Line<'static>> {
    let spans = parse_inline_markdown(text);
    // Group spans into lines
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut current_spans: Vec<Span<'static>> = Vec::new();

    for span in spans {
        let content = span.content.to_string();
        if content.contains('\n') {
            let parts: Vec<&str> = content.split('\n').collect();
            for (i, part) in parts.iter().enumerate() {
                if !part.is_empty() {
                    current_spans.push(Span::styled(part.to_string(), span.style));
                }
                if i < parts.len() - 1 {
                    lines.push(Line::from(std::mem::take(&mut current_spans)));
                }
            }
        } else {
            current_spans.push(span);
        }
    }
    if !current_spans.is_empty() {
        lines.push(Line::from(current_spans));
    }
    if lines.is_empty() {
        lines.push(Line::from(""));
    }
    lines
}

fn render_code_block_rendered(text: &str, lang: &str) -> Vec<Line<'static>> {
    let src_lines: Vec<&str> = text.lines().collect();
    let source_height = src_lines.len();
    let border_style = Style::new().fg(Color::DarkGray);

    let has_opening = src_lines.first().is_some_and(|l| l.starts_with("```"));
    let has_closing = src_lines.last().is_some_and(|l| l.trim() == "```");

    let code_lines: Vec<&str> = if has_opening && has_closing && src_lines.len() >= 2 {
        src_lines[1..src_lines.len() - 1].to_vec()
    } else {
        src_lines.clone()
    };

    let mut lines_out: Vec<Line<'static>> = Vec::with_capacity(source_height);

    // Opening fence → top border with lang label
    if has_opening {
        let mut spans = vec![Span::styled("\u{256d}\u{2500} ", border_style)];
        if !lang.is_empty() {
            spans.push(Span::styled(
                lang.to_string(),
                Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(" \u{2500}", border_style));
        }
        lines_out.push(Line::from(spans));
    }

    // Code content with syntax highlighting
    let code_text = code_lines.join("\n");
    let highlighted = termd_syntax::highlight_code(&code_text, lang);
    for hl_line in highlighted {
        let mut spans = vec![Span::styled("\u{2502} ", border_style)];
        spans.extend(hl_line.spans);
        lines_out.push(Line::from(spans));
    }

    // Closing fence → bottom border
    if has_closing {
        lines_out.push(Line::from(Span::styled(
            "\u{2570}\u{2500}\u{2500}",
            border_style,
        )));
    }

    // Pad or truncate to match source line count exactly
    while lines_out.len() < source_height {
        lines_out.push(Line::from(Span::styled("\u{2502}", border_style)));
    }
    lines_out.truncate(source_height);

    lines_out
}

fn render_list_rendered(text: &str, ordered: bool) -> Vec<Line<'static>> {
    let mut lines_out: Vec<Line<'static>> = Vec::new();
    let mut item_index: usize = 1;

    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
            let content = trimmed[2..].to_string();

            // Check for task list checkbox
            let (checkbox, content) = parse_checkbox(&content);

            let marker = if let Some(checked) = checkbox {
                if checked {
                    "  \u{2611} ".to_string() // ☑
                } else {
                    "  \u{2610} ".to_string() // ☐
                }
            } else if ordered {
                format!("  {}. ", item_index)
            } else {
                "  \u{2022} ".to_string() // bullet
            };

            let marker_style = if checkbox == Some(true) {
                Style::new().fg(Color::Green)
            } else {
                Style::new().fg(Color::Yellow)
            };

            let mut spans = vec![Span::styled(marker, marker_style)];

            if checkbox == Some(true) {
                // Strikethrough for completed items
                spans.extend(parse_inline_markdown(&content).into_iter().map(|s| {
                    Span::styled(s.content.to_string(), s.style.add_modifier(Modifier::DIM))
                }));
            } else {
                spans.extend(parse_inline_markdown(&content));
            }
            lines_out.push(Line::from(spans));
            item_index += 1;
        } else if trimmed.chars().take_while(|c| c.is_ascii_digit()).count() > 0
            && trimmed.find(". ").is_some_and(|pos| {
                trimmed[..pos].chars().all(|c| c.is_ascii_digit())
            })
        {
            let dot_pos = trimmed.find(". ").unwrap();
            let content = trimmed[dot_pos + 2..].to_string();
            let marker = if ordered {
                format!("  {}. ", item_index)
            } else {
                "  \u{2022} ".to_string()
            };
            let mut spans = vec![Span::styled(marker, Style::new().fg(Color::Yellow))];
            spans.extend(parse_inline_markdown(&content));
            lines_out.push(Line::from(spans));
            item_index += 1;
        } else if !trimmed.is_empty() {
            // Continuation line
            let mut spans = vec![Span::raw("    ")];
            spans.extend(parse_inline_markdown(trimmed));
            lines_out.push(Line::from(spans));
        }
    }

    lines_out
}

/// Parse checkbox prefix `[ ] ` or `[x] ` from content.
/// Returns (Some(checked), remaining_content) or (None, original_content).
fn parse_checkbox(content: &str) -> (Option<bool>, String) {
    if let Some(rest) = content.strip_prefix("[ ] ") {
        (Some(false), rest.to_string())
    } else if let Some(rest) = content
        .strip_prefix("[x] ")
        .or_else(|| content.strip_prefix("[X] "))
    {
        (Some(true), rest.to_string())
    } else {
        (None, content.to_string())
    }
}

fn render_blockquote_rendered(text: &str) -> Vec<Line<'static>> {
    let border_style = Style::new().fg(Color::DarkGray);
    let text_style = Style::new().add_modifier(Modifier::DIM);

    text.lines()
        .map(|line| {
            let content = line.strip_prefix('>').unwrap_or(line);
            let content = content.strip_prefix(' ').unwrap_or(content);
            Line::from(vec![
                Span::styled("\u{258c} ", border_style),
                Span::styled(content.to_string(), text_style),
            ])
        })
        .collect()
}

fn render_table_rendered(text: &str) -> Vec<Line<'static>> {
    let src_lines: Vec<&str> = text.lines().collect();
    if src_lines.is_empty() {
        return vec![];
    }

    // First pass: parse all rows and find separator lines
    let mut all_cells: Vec<Vec<String>> = Vec::new();
    let mut is_separator: Vec<bool> = Vec::new();
    let mut first_separator: Option<usize> = None;

    for (i, line) in src_lines.iter().enumerate() {
        let trimmed = line.trim();
        let is_sep = trimmed
            .chars()
            .all(|c| c == '|' || c == '-' || c == ':' || c == ' ')
            && trimmed.contains("---");
        is_separator.push(is_sep);
        if is_sep && first_separator.is_none() {
            first_separator = Some(i);
            all_cells.push(vec![]); // placeholder
        } else {
            let cells: Vec<String> = trimmed
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect();
            all_cells.push(cells);
        }
    }

    // Compute column widths
    let col_count = all_cells.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut col_widths: Vec<usize> = vec![0; col_count];
    for row in &all_cells {
        for (j, cell) in row.iter().enumerate() {
            if j < col_count {
                col_widths[j] = col_widths[j].max(cell.len());
            }
        }
    }

    let border_style = Style::new().fg(Color::DarkGray);
    let header_style = Style::new().add_modifier(Modifier::BOLD);
    let mut output: Vec<Line<'static>> = Vec::new();

    // Render each source line → one output line (1:1 mapping)
    for (i, _line) in src_lines.iter().enumerate() {
        if is_separator[i] {
            let sep = build_table_border(&col_widths, "\u{251c}", "\u{253c}", "\u{2524}");
            output.push(Line::from(Span::styled(sep, border_style)));
        } else {
            let cells = &all_cells[i];
            let mut spans: Vec<Span<'static>> = Vec::new();
            spans.push(Span::styled("\u{2502}", border_style));
            for (j, width) in col_widths.iter().enumerate() {
                let cell = cells.get(j).map(|s| s.as_str()).unwrap_or("");
                let padded = format!(" {:width$} ", cell, width = width);
                let is_header = first_separator.is_some_and(|sep| i < sep);
                let style = if is_header {
                    header_style
                } else {
                    Style::new()
                };
                spans.push(Span::styled(padded, style));
                spans.push(Span::styled("\u{2502}", border_style));
            }
            output.push(Line::from(spans));
        }
    }

    output
}

fn build_table_border(col_widths: &[usize], left: &str, mid: &str, right: &str) -> String {
    let mut s = left.to_string();
    for (i, width) in col_widths.iter().enumerate() {
        // +2 for padding spaces
        s.push_str(&"\u{2500}".repeat(width + 2));
        if i < col_widths.len() - 1 {
            s.push_str(mid);
        }
    }
    s.push_str(right);
    s
}

fn render_thematic_break_rendered() -> Vec<Line<'static>> {
    vec![Line::from(Span::styled(
        "\u{2500}".repeat(40),
        Style::new().fg(Color::DarkGray),
    ))]
}

fn render_html_block_rendered(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            Line::from(Span::styled(
                line.to_string(),
                Style::new().add_modifier(Modifier::DIM),
            ))
        })
        .collect()
}

// ── Inline markdown parser ─────────────────────────────────────────────

fn parse_inline_markdown(text: &str) -> Vec<Span<'static>> {
    let options = Options::ENABLE_STRIKETHROUGH;
    let parser = Parser::new_ext(text, options);

    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut style_stack: Vec<Style> = vec![Style::new()];

    for event in parser {
        match event {
            Event::Text(t) => {
                let style = style_stack.last().copied().unwrap_or_default();
                spans.push(Span::styled(t.to_string(), style));
            }
            Event::Code(code) => {
                spans.push(Span::styled(
                    code.to_string(),
                    Style::new().bg(Color::DarkGray),
                ));
            }
            Event::Start(Tag::Strong) => {
                let base = style_stack.last().copied().unwrap_or_default();
                style_stack.push(base.add_modifier(Modifier::BOLD));
            }
            Event::End(TagEnd::Strong) => {
                style_stack.pop();
            }
            Event::Start(Tag::Emphasis) => {
                let base = style_stack.last().copied().unwrap_or_default();
                style_stack.push(base.add_modifier(Modifier::ITALIC));
            }
            Event::End(TagEnd::Emphasis) => {
                style_stack.pop();
            }
            Event::Start(Tag::Strikethrough) => {
                let base = style_stack.last().copied().unwrap_or_default();
                style_stack.push(base.add_modifier(Modifier::CROSSED_OUT));
            }
            Event::End(TagEnd::Strikethrough) => {
                style_stack.pop();
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                let base = style_stack.last().copied().unwrap_or_default();
                style_stack.push(base.add_modifier(Modifier::UNDERLINED).fg(Color::Cyan));
                let _ = dest_url; // We just style the link text
            }
            Event::End(TagEnd::Link) => {
                style_stack.pop();
            }
            Event::SoftBreak | Event::HardBreak => {
                spans.push(Span::raw("\n"));
            }
            _ => {}
        }
    }

    if spans.is_empty() {
        spans.push(Span::raw(""));
    }

    spans
}

// ── Raw mode helpers ───────────────────────────────────────────────────

fn render_heading_raw(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            let mut spans: Vec<Span<'static>> = Vec::new();
            if let Some(hash_end) = line.find(|c: char| c != '#') {
                let hashes = &line[..hash_end];
                let rest = &line[hash_end..];
                spans.push(Span::styled(
                    hashes.to_string(),
                    Style::new().fg(Color::Yellow),
                ));
                spans.push(Span::raw(rest.to_string()));
            } else {
                spans.push(Span::styled(
                    line.to_string(),
                    Style::new().fg(Color::Yellow),
                ));
            }
            Line::from(spans)
        })
        .collect()
}

fn render_paragraph_raw(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(colorize_inline_syntax)
        .collect()
}

fn render_code_block_raw(text: &str) -> Vec<Line<'static>> {
    let fence_style = Style::new().fg(Color::DarkGray);
    text.lines()
        .map(|line| {
            if line.starts_with("```") {
                Line::from(Span::styled(line.to_string(), fence_style))
            } else {
                Line::from(Span::raw(line.to_string()))
            }
        })
        .collect()
}

fn render_list_raw(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            let indent = &line[..line.len() - trimmed.len()];
            if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
                let marker = &trimmed[..2];
                let rest = &trimmed[2..];

                // Highlight checkbox syntax in raw mode
                if rest.starts_with("[ ] ") {
                    Line::from(vec![
                        Span::raw(indent.to_string()),
                        Span::styled(marker.to_string(), Style::new().fg(Color::Yellow)),
                        Span::styled("[ ]", Style::new().fg(Color::Magenta)),
                        Span::raw(rest[3..].to_string()),
                    ])
                } else if rest.starts_with("[x] ") || rest.starts_with("[X] ") {
                    Line::from(vec![
                        Span::raw(indent.to_string()),
                        Span::styled(marker.to_string(), Style::new().fg(Color::Yellow)),
                        Span::styled(rest[..3].to_string(), Style::new().fg(Color::Green)),
                        Span::raw(rest[3..].to_string()),
                    ])
                } else {
                    Line::from(vec![
                        Span::raw(indent.to_string()),
                        Span::styled(marker.to_string(), Style::new().fg(Color::Yellow)),
                        Span::raw(rest.to_string()),
                    ])
                }
            } else if let Some(dot_pos) = trimmed.find(". ") {
                if trimmed[..dot_pos].chars().all(|c| c.is_ascii_digit()) {
                    let marker = &trimmed[..dot_pos + 2];
                    let rest = &trimmed[dot_pos + 2..];
                    Line::from(vec![
                        Span::raw(indent.to_string()),
                        Span::styled(marker.to_string(), Style::new().fg(Color::Yellow)),
                        Span::raw(rest.to_string()),
                    ])
                } else {
                    colorize_inline_syntax(line)
                }
            } else {
                colorize_inline_syntax(line)
            }
        })
        .collect()
}

fn render_blockquote_raw(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            if line.starts_with('>') {
                let gt_end = if line.starts_with("> ") { 2 } else { 1 };
                let prefix = &line[..gt_end];
                let rest = &line[gt_end..];
                Line::from(vec![
                    Span::styled(prefix.to_string(), Style::new().fg(Color::Green)),
                    Span::raw(rest.to_string()),
                ])
            } else {
                Line::from(Span::raw(line.to_string()))
            }
        })
        .collect()
}

fn render_table_raw(text: &str) -> Vec<Line<'static>> {
    let pipe_style = Style::new().fg(Color::DarkGray);
    text.lines()
        .map(|line| {
            let mut spans: Vec<Span<'static>> = Vec::new();
            let mut current = String::new();
            for ch in line.chars() {
                if ch == '|' {
                    if !current.is_empty() {
                        spans.push(Span::raw(std::mem::take(&mut current)));
                    }
                    spans.push(Span::styled("|", pipe_style));
                } else {
                    current.push(ch);
                }
            }
            if !current.is_empty() {
                spans.push(Span::raw(current));
            }
            Line::from(spans)
        })
        .collect()
}

fn render_thematic_break_raw(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            Line::from(Span::styled(
                line.to_string(),
                Style::new().fg(Color::DarkGray),
            ))
        })
        .collect()
}

fn render_html_block_raw(text: &str) -> Vec<Line<'static>> {
    text.lines()
        .map(|line| {
            Line::from(Span::styled(
                line.to_string(),
                Style::new().add_modifier(Modifier::DIM),
            ))
        })
        .collect()
}

/// Colorize inline markdown syntax characters in raw mode.
#[allow(dead_code)]
fn source_line_count(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}

fn colorize_inline_syntax(line: &str) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut buf = String::new();

    let syntax_style_yellow = Style::new().fg(Color::Yellow);
    let syntax_style_gray = Style::new().fg(Color::DarkGray);
    let syntax_style_cyan = Style::new().fg(Color::Cyan);

    while i < len {
        let ch = chars[i];
        match ch {
            '*' | '_' => {
                if !buf.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut buf)));
                }
                // Collect consecutive * or _
                let start = i;
                while i < len && chars[i] == ch {
                    i += 1;
                }
                let syntax: String = chars[start..i].iter().collect();
                spans.push(Span::styled(syntax, syntax_style_yellow));
            }
            '`' => {
                if !buf.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut buf)));
                }
                let start = i;
                while i < len && chars[i] == '`' {
                    i += 1;
                }
                let syntax: String = chars[start..i].iter().collect();
                spans.push(Span::styled(syntax, syntax_style_gray));
            }
            '[' | ']' | '(' | ')' => {
                if !buf.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut buf)));
                }
                spans.push(Span::styled(ch.to_string(), syntax_style_cyan));
                i += 1;
            }
            '~' => {
                if !buf.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut buf)));
                }
                let start = i;
                while i < len && chars[i] == '~' {
                    i += 1;
                }
                let syntax: String = chars[start..i].iter().collect();
                spans.push(Span::styled(syntax, syntax_style_yellow));
            }
            _ => {
                buf.push(ch);
                i += 1;
            }
        }
    }
    if !buf.is_empty() {
        spans.push(Span::raw(buf));
    }
    if spans.is_empty() {
        spans.push(Span::raw(""));
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Block;

    #[test]
    fn test_code_block_rendered_height_matches_source() {
        let source = "```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n";
        let block = Block::new(BlockKind::CodeBlock("rust".to_string()), 0..5);
        let rendered = render_block_rendered(&block, source);
        let raw = render_block_raw(&block, source);
        let source_lines = source.lines().count();
        assert_eq!(rendered.len(), source_lines, "rendered height mismatch");
        assert_eq!(raw.len(), source_lines, "raw height mismatch");
    }

    #[test]
    fn test_table_rendered_height_matches_source() {
        let source = "| a | b |\n|---|---|\n| 1 | 2 |\n";
        let block = Block::new(BlockKind::Table, 0..3);
        let rendered = render_block_rendered(&block, source);
        let raw = render_block_raw(&block, source);
        let source_lines = source.lines().count();
        assert_eq!(rendered.len(), source_lines, "rendered height mismatch");
        assert_eq!(raw.len(), source_lines, "raw height mismatch");
    }

    #[test]
    fn test_heading_rendered_height() {
        let source = "# Hello World\n";
        let block = Block::new(BlockKind::Heading(1), 0..1);
        let rendered = render_block_rendered(&block, source);
        assert_eq!(rendered.len(), 1);
    }

    #[test]
    fn test_checkbox_rendered() {
        let source = "- [x] Done\n- [ ] Todo\n";
        let block = Block::new(BlockKind::List(false), 0..2);
        let rendered = render_block_rendered(&block, source);
        assert_eq!(rendered.len(), 2);
        // First item should have check mark
        let first_line_text: String = rendered[0]
            .spans
            .iter()
            .map(|s| s.content.to_string())
            .collect();
        assert!(first_line_text.contains('\u{2611}'), "should contain ☑");
        // Second item should have empty box
        let second_line_text: String = rendered[1]
            .spans
            .iter()
            .map(|s| s.content.to_string())
            .collect();
        assert!(second_line_text.contains('\u{2610}'), "should contain ☐");
    }
}
