# termd demo

Try moving your cursor to each block below. The focused block shows raw Markdown, the rest is rendered.

## Inline Styles

This paragraph has **bold**, *italic*, ~~strikethrough~~, and `inline code`.

You can also combine ***bold and italic*** together.

## Code Block

```rust
fn main() {
    let greeting = "Hello from termd!";
    println!("{greeting}");
}
```

```python
def fibonacci(n: int) -> list[int]:
    a, b = 0, 1
    result = []
    for _ in range(n):
        result.append(a)
        a, b = b, a + b
    return result
```

## Table

| Key       | Action           | Mode     |
|-----------|------------------|----------|
| Ctrl+S    | Save             | Editing  |
| Ctrl+Q    | Quit             | Any      |
| Ctrl+Z    | Undo             | Editing  |
| Ctrl+O    | File picker      | Editing  |

## Task List

- [x] Heading styles with visual hierarchy
- [x] Syntax highlighting for code blocks
- [x] Table rendering with box-drawing
- [ ] Image support

## Blockquote

> The best way to predict the future is to invent it.
>
> -- Alan Kay

## Headings

### H3: Section

#### H4: Subsection

##### H5: Minor heading

###### H6: Smallest heading

## Links

Visit [ratatui](https://ratatui.rs/) and [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) -- the libraries that power termd.

---

That's all. Press Ctrl+Q to quit.
