# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Inline WYSIWYG editing (cursor block shows raw Markdown, others rendered)
- Heading rendering with visual hierarchy (H1-H6: background, left bar, bold, color)
- Inline styles: bold, italic, strikethrough, inline code
- Code block syntax highlighting via syntect
- Table rendering with box-drawing characters
- Task list checkbox rendering
- Block quote styling
- Link rendering with color and underline
- Undo / Redo (capped at 200 entries)
- Text selection (Shift+Arrow, Ctrl+A)
- Clipboard integration (macOS pbcopy/pbpaste)
- Mouse support (click, drag select, scroll)
- Built-in file picker with filter search
- File size limit (50 MB) to prevent OOM
- GitHub Actions CI (fmt, clippy, test, audit)
