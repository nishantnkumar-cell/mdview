# mdview — session handoff

Last commit: `7f6a19e` (builds clean, 0 warnings). Resume point at the bottom.

## Fixed and verified this session

- **Preview scrolling** — scroll containers needed `.min_h_0()`: as flex
  children they grew to content height instead of overflowing, so wheel
  events had nothing to scroll. User confirmed scrolling works now.
- **Status bar collapse** — any fixed child placed AFTER the `flex_1` body in
  the root column was squashed to zero height (reproduced with plain divs;
  `flex_none()` did NOT fix it). Fix: nest body + status bar inside an inner
  `div().flex().flex_col().flex_1().min_h_0().overflow_hidden()`. Read-mode
  status text verified visible at the bottom.
- **Tables** — render correctly (frame borders + aligned columns), including
  a table with no blank line before it. Parser is `ParseOptions::gfm()`
  (gpui-base `markdown_ext.rs` parse_options), renderer handles
  `BlockNode::Table` fully. Not an app bug.
- **Font picker selection** — the `open_dialog` builder closure re-runs every
  frame, so `cx.new(FontPicker)` inside it reset state each frame. Entity is
  now created once outside the closure. (Selection not yet re-confirmed by
  user after this fix.)
- Removed all debug tints and the `MDVIEW_TEST_FONT` / `MDVIEW_TEST_FONTVAL` /
  `MDVIEW_TEST_EDIT` env hooks.

## Added

- `docs/full-spec.md` — every supported construct: headings (ATX + setext),
  emphasis, escapes, entities, hard breaks, fenced/indented code, links
  (inline/reference/autolink/titled), images, all list styles + nested +
  task lists, blockquotes (nested, with lists), horizontal rules, tables
  (plain + aligned), footnotes, math (inline + block), inline HTML subset.
- Scrollbar overlay in read + edit preview panes: gpui plain overflow divs
  scroll but NEVER draw a scrollbar. Pattern (from gpui-component
  `diff/mod.rs:815`): wrapper `div().relative()` containing the scroll div
  with `.track_scroll(&handle)` plus an overlay
  `div().absolute().inset_0().child(Scrollbar::vertical(&handle).viewport_from_layout())`.
  Imports: `gpui_kit::ScrollHandle`, `gpui_kit::component::scroll::Scrollbar`.
  NOT yet visually verified (needs a user scroll test).

## Open items (pick up here)

1. ~~Markdown images don't render~~ — RESOLVED as a false alarm: the earlier
   "failure" captures simply had no window mapped on screen (recurring
   KWin glitch). With a verified capture, `![alt](data:image/png;base64,...)`
   renders fine (part2c: yellow 707 / blue 2239 px; also `/tmp/img.md`).
   ALWAYS confirm the window is on screen before trusting a screenshot:
   retry loop checking for toolbar rows `(245,245,245)`, up to ~24s.
2. **Preview wheel scrolling** — root cause found and fixed in `7f6a19e`:
   gpui stores a `track_scroll`'d div's offset INSIDE the ScrollHandle, so a
   fresh `ScrollHandle::default()` per render reset position to zero every
   frame (scrollbar showed a range, wheel dead). Handles now live in
   `MarkdownView` (created once in `new()`), like the editor's persistent
   EditorState. User confirmed scrolling + scrollbars now work.
3. Verify the status bar in EDIT mode (last edit-mode capture showed only
   window-edge rows, inconclusive — possibly another unmapped-window glitch).
4. Re-confirm font picker click-selection after the entity-hoist fix.
5. Optional: README update for toolbar / Preview Font / scrolling.

## Hard-won facts (do not re-derive)

- Scrollable divs: `.flex_1().min_h_0().overflow_y_scroll()` (min_h_0 is
  mandatory or the child grows to content height), plus a persistent
  `ScrollHandle` (store it in view state, NEVER create per render) +
  `Scrollbar::vertical(&handle).viewport_from_layout()` inside an
  `div().absolute().inset_0()` overlay sibling. `Scrollbar::vertical` takes
  `&H where H: ScrollbarHandle + Clone` — pass a reference to the owned
  handle, not a double reference.
- gpui-kit = `gpui-component` + `gpui-base` + `gpui`; use
  `gpui_kit::assets::AllAssets` (default `Assets` lacks save/x/square-pen).
- Never call `window.open_dialog` inside `View::new` (panics at
  gpui-component `root.rs:259`, window state missing). Open from render or a
  handler. Create dialog child entities OUTSIDE the builder closure.
- Editor: `.h_full()` (overrides multiline `h_auto`) + `.appearance(false)`
  for flat panes.
- TitleBar must stay wrapped in a plain div inside the root flex column.
- Markdown support matrix: CommonMark + GFM (tables, strikethrough, task
  lists, footnotes, autolinks) + math (renders as code block) + inline HTML
  subset (`em i strong b del s u sup sub code mark a br img`). Raw HTML blocks
  parsed via gpui-base `format/html.rs`.
- Screenshot loop: `spectacle -b -n -m screen -o /tmp/shot.png` (2560x1440,
  1.5x scale). Window x≈128–2431; titlebar y42–91; toolbar y93–152
  `(245,245,245)`; border `(229,229,229)`; body from y154; status ~y1356.
- `pkill -f "[m]dview /tmp/x.md$"` — ALWAYS anchor with `$`; even a trailing
  space (`[m]dview `) matches the invoking shell's own command line and kills
  your command (exit 143). Happened twice.
- Launch: `(setsid nohup ./target/release/mdview FILE >/tmp/mdview.log 2>&1
  </dev/null & disown)`; wait ~7s before capturing. Exit 124 = timeout no
  panic; 143 = SIGTERM.
- No image viewing on this model: analyze screenshots with PIL only.
- No synthetic input (no xdotool/ydotool); user must test wheel/clicks.

## Platform compatibility audit (done)

- Linux: built + run-tested. Windows: `cargo check --target
  x86_64-pc-windows-msvc` clean; `HOME`->`USERPROFILE` fallback in config
  paths; cmd+ctrl keybindings both registered; CRLF handled upstream by the
  markdown parser (markdown.rs:518/888).
- macOS: cross-check from Linux FAILS inside gpui_platform_apple's build.rs
  (`xcrun` Metal shader stitching, build.rs:204/229) - environmental, not our
  code; no runtime_shaders passthrough feature in gpui-kit. Needs a real Mac
  or CI to build. App code itself is platform-clean (no cfg(unix)/os APIs).

## Scratch (safe to delete)

`/tmp/spec_part{1,2,4}.md`, `/tmp/spec_noblank.md`, `/tmp/main_backup.rs`
(pre-nested-fix snapshot), `/tmp/shot_*.png`, `/tmp/mdview.log`.