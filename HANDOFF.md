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

1. **Markdown images don't render**: `![alt](data:image/png;base64,...)` shows
   nothing in the preview, while HTML `<img src="data:...">` DOES render.
   Suspects: gpui-base `text/node.rs:3044 image_source()` /
   `text/utils.rs:49 data_url_image()` / how ImageNode lays out inside
   TextView. Test file section 5 vs section 12 in `docs/full-spec.md`.
2. **Preview wheel scrolling** — root cause found and fixed in `7f6a19e`:
   gpui stores a `track_scroll`'d div's offset INSIDE the ScrollHandle, so a
   fresh `ScrollHandle::default()` per render reset position to zero every
   frame (scrollbar showed a range, wheel dead). Handles now live in
   `MarkdownView` (created once in `new()`), like the editor's persistent
   EditorState. Awaiting user wheel test in read + edit mode.
3. Verify scrollbar visibility and the status bar in EDIT mode (last
   edit-mode capture showed only window-edge rows, inconclusive).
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
- `pkill -f "[m]dview /tmp/x.md$"` — ALWAYS anchor with `$`, unanchored
  patterns match the invoking shell and kill your own command (exit 143).
- Launch: `(setsid nohup ./target/release/mdview FILE >/tmp/mdview.log 2>&1
  </dev/null & disown)`; wait ~7s before capturing. Exit 124 = timeout no
  panic; 143 = SIGTERM.
- No image viewing on this model: analyze screenshots with PIL only.
- No synthetic input (no xdotool/ydotool); user must test wheel/clicks.

## Scratch (safe to delete)

`/tmp/spec_part{1,2,4}.md`, `/tmp/spec_noblank.md`, `/tmp/main_backup.rs`
(pre-nested-fix snapshot), `/tmp/shot_*.png`, `/tmp/mdview.log`.