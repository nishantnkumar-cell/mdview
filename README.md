# mdview

A cross-platform (Linux, macOS, Windows) Markdown viewer and editor built with
[Rust](https://rust-lang.org) and [gpui-kit](https://gpui-kit.com).

## Features

- Opens in **read mode** by default: rendered Markdown preview.
- Press **Edit** to switch to a side-by-side **source + live preview** layout
  with a draggable divider.
- Top menu bar: File (Open, Save, Save As, Quit), View (Toggle Edit Mode,
  font size controls), Help (About).
- Source window font size can be increased/decreased (`A-` / `A+` buttons or
  Ctrl/Cmd+= and Ctrl/Cmd+-); the choice persists between sessions.
- Native file open/save dialogs on all platforms.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| Open | Ctrl/Cmd+O |
| Save | Ctrl/Cmd+S |
| Save As | Ctrl/Cmd+Shift+S |
| Quit | Ctrl/Cmd+Q |
| Increase source font | Ctrl/Cmd+= |
| Decrease source font | Ctrl/Cmd+- |

## Build and run

```sh
cargo run            # debug
cargo run --release  # release
cargo run -- file.md # open a file directly
```

Font size preference is stored in `~/.mdview-font-size`.