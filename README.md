[日本語](README.ja.md) | English

# termd

[![CI](https://github.com/snakagawax/termd/actions/workflows/ci.yml/badge.svg)](https://github.com/snakagawax/termd/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A terminal-based WYSIWYG Markdown editor.

The block under your cursor shows raw Markdown for editing. Everything else is rendered inline with full styling. No preview pane, no mode switching -- just type.

![Demo](assets/demo.gif)

## Install

Requires [Rust](https://www.rust-lang.org/tools/install) 1.70+.

```sh
git clone https://github.com/snakagawax/termd.git
cd termd
cargo build --release
cp target/release/termd ~/.local/bin/
```

## Usage

```sh
termd path/to/file.md   # open a file
termd                    # launch file picker
```

A demo file is included:

```sh
termd demo.md
```

## Features

- Inline WYSIWYG -- focused block shows raw source, the rest stays rendered
- Visual heading hierarchy (H1-H6) with background, left bar, bold, color
- Bold, italic, strikethrough, inline code
- Code blocks with syntax highlighting ([syntect](https://github.com/trevp/syntect))
- Tables rendered with box-drawing characters
- Task lists with checkbox rendering
- Block quotes with styled borders
- Links with color and underline
- Undo / Redo
- Text selection (Shift+Arrow, Ctrl+A)
- Clipboard (macOS pbcopy/pbpaste)
- Mouse support (click, drag, scroll)
- Built-in file picker with fuzzy filter
- Status bar (filename, position, modification state)

## Keybindings

| Key | Action |
|-----|--------|
| Ctrl+S | Save |
| Ctrl+Q / Ctrl+W | Quit |
| Ctrl+Z | Undo |
| Ctrl+Y | Redo |
| Ctrl+D | Delete forward |
| Ctrl+A | Select all |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / Cut / Paste |
| Ctrl+O | Open file picker |
| Arrow keys | Move cursor |

## How It Works

termd parses Markdown into blocks using [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark). Each block has two display modes:

- **Rendered** -- syntax hidden, visual styles applied
- **Raw** -- source Markdown with syntax highlighting

The cursor block is always in raw mode. Switching is instant thanks to [ratatui](https://ratatui.rs/)'s double-buffer diffing. Text is stored in a [Rope](https://github.com/cessen/ropey), keeping insert/delete at O(log n).

## Architecture

```
crates/
├── termd/          # Binary: TUI app, event loop, keybindings, file picker
├── termd-core/     # Document model, parser, renderer, cursor, undo
└── termd-syntax/   # Code block syntax highlighting (syntect)
```

## Contributing

Contributions are welcome. Please open an issue first to discuss what you'd like to change.

This project uses [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add image rendering
fix: handle empty table cells
docs: update keybindings table
refactor: extract clipboard module
```

## License

[MIT](LICENSE)
