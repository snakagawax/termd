# termd demo
# Records a GIF showing WYSIWYG Markdown editing in the terminal

Output assets/demo.gif

Set Shell "bash"
Set FontSize 14
Set Width 1200
Set Height 700
Set Padding 20
Set Framerate 30
Set TypingSpeed 80ms
Set Theme "Catppuccin Mocha"

# Launch termd with demo.md
Type "termd demo.md"
Enter
Sleep 2s

# Show the initial WYSIWYG rendering
Sleep 2s

# Move down through headings — cursor block switches to raw Markdown
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 1s

# Navigate into code block
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 1.5s

# Move down to table
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 1.5s

# Move down to task list
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 1.5s

# Move down to blockquote
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 500ms
Down
Sleep 1.5s

# Scroll back up to task list to add a new item
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 200ms
Up
Sleep 1s

# Move to end of line using Right key (enough presses to reach EOL)
Right 50
Sleep 500ms

# Add a new list item
Enter
Sleep 500ms
Type "- [ ] Horizontal rule styling"
Sleep 2s

# Quit
Ctrl+q
Sleep 1s
