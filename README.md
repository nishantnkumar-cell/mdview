# mdview

A cross-platform (Linux, macOS, Windows) Markdown viewer and editor built with
[Rust](https://rust-lang.org) and [gpui-kit](https://gpui-kit.com).

## Features

- Opens in **read mode** by default: rendered Markdown preview.
- Press **Edit** to switch to a side-by-side **source + live preview** layout
  with a draggable divider.
- Icon toolbar under the menu bar with contextual actions per mode; all
  controls live there or in the menus (File / View / Help).
- Top menu bar: File (Open, Save, Save As, Quit), View (Toggle Edit Mode,
  font size controls, Preview Font), Help (About).
- The preview font is user-selectable (View > Preview Font...) and persists
  in `~/.mdview-preview-font`; the source editor stays monospace.
- Scrollable preview panes with visible scrollbars in both modes; an
  informational status bar shows the current file and dirty state.
- Source window font size can be increased/decreased (`A-` / `A+` buttons or
  Ctrl/Cmd+= and Ctrl/Cmd+-); the choice persists between sessions.
- Native file open/save dialogs on all platforms.
- Renders CommonMark plus GitHub Flavored Markdown (tables, task lists,
  footnotes, strikethrough), math, and an inline HTML subset. See
  `docs/full-spec.md` for a file exercising every supported construct.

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

## Platform compatibility

- **Linux**: built and run-tested (Wayland/X11 via gpui).
- **Windows**: `cargo check --target x86_64-pc-windows-msvc` passes; config
  paths fall back to `%USERPROFILE%`, both Ctrl and Cmd shortcuts are bound,
  and CRLF line endings are handled by the Markdown parser.
- **macOS**: code-audited (Cmd shortcuts bound, no Unix-only APIs); building
  requires a Mac or CI runner because gpui's Metal shader build step needs
  `xcrun`, which is unavailable when cross-compiling from Linux.

## Security

`cargo audit` reports no vulnerabilities (804 dependencies). Five transitive
dependencies are flagged unmaintained with no fixed upgrade available yet
(`zvariant`, `zvariant_derive`, `zbus_names`, `ttf-parser`, `paste`); they
come in through the gpui/gpui-kit stack and clear when upstream updates.