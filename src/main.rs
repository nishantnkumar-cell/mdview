// mdview - a cross-platform Markdown viewer and editor built with gpui-kit.
// Read mode by default; Edit mode shows source and preview side by side.

use std::path::{Path, PathBuf};

use gpui_kit::{
    actions, px, App, AppContext as _, Context, Entity, Focusable, InteractiveElement as _,
    IntoElement, KeyBinding, Menu, MenuItem, ParentElement as _, PathPromptOptions, Render,
    ScrollHandle, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, TitleBar, WindowExt,
    button::{Button, ButtonVariants as _},
    global_state::GlobalState,
    input::{Editor, EditorState, Input, InputEvent, InputState},
    menu::AppMenuBar,
    notification::Notification,
    resizable::{h_resizable, resizable_panel},
    scroll::Scrollbar,
    text::TextView,
};

actions!(mdview, [
    Open, Save, SaveAs, Quit, ToggleEdit, IncreaseFont, DecreaseFont, ResetFont, About,
    PreviewFont
]);

const DEFAULT_FONT_SIZE: f32 = 14.0;
const MIN_FONT_SIZE: f32 = 8.0;
const MAX_FONT_SIZE: f32 = 32.0;

fn main() {
    let initial_path: Option<PathBuf> = std::env::args().nth(1).map(PathBuf::from);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            install_menus(cx);
            cx.bind_keys([
                KeyBinding::new("cmd-o", Open, None),
                KeyBinding::new("ctrl-o", Open, None),
                KeyBinding::new("cmd-s", Save, None),
                KeyBinding::new("ctrl-s", Save, None),
                KeyBinding::new("cmd-shift-s", SaveAs, None),
                KeyBinding::new("ctrl-shift-s", SaveAs, None),
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("ctrl-q", Quit, None),
                KeyBinding::new("cmd-=", IncreaseFont, None),
                KeyBinding::new("ctrl-=", IncreaseFont, None),
                KeyBinding::new("cmd--", DecreaseFont, None),
                KeyBinding::new("ctrl--", DecreaseFont, None),
            ]);

            let menu_bar = AppMenuBar::new(cx);

            gpui_kit::open_window(
                TitleBar::window_options(),
                cx,
                move |window, cx| {
                    cx.new(|cx| {
                        MarkdownView::new(window, cx, menu_bar.clone(), initial_path.clone())
                    })
                },
            )
            .detach();
        });
}

fn install_menus(cx: &mut App) {
    let menus = vec![
        Menu::new("File")
            .items([
                MenuItem::action("Open...", Open),
                MenuItem::separator(),
                MenuItem::action("Save", Save),
                MenuItem::action("Save As...", SaveAs),
                MenuItem::separator(),
                MenuItem::action("Quit", Quit),
            ])
            .owned(),
        Menu::new("View")
            .items([
                MenuItem::action("Toggle Edit Mode", ToggleEdit),
                MenuItem::separator(),
                MenuItem::action("Preview Font...", PreviewFont),
                MenuItem::separator(),
                MenuItem::action("Increase Source Font", IncreaseFont),
                MenuItem::action("Decrease Source Font", DecreaseFont),
                MenuItem::action("Reset Font Size", ResetFont),
            ])
            .owned(),
        Menu::new("Help")
            .items([MenuItem::action("About mdview", About)])
            .owned(),
    ];
    GlobalState::global_mut(cx).set_app_menus(menus);
}

enum Mode {
    Read,
    Edit,
}

macro_rules! bind_action {
    ($el:expr, $cx:expr, $Action:ty, $handler:ident) => {{
        $el.on_action($cx.listener(|this, a: &$Action, window, cx| {
            this.$handler(a, window, cx);
        }))
    }};
}

struct MarkdownView {
    mode: Mode,
    path: Option<PathBuf>,
    source: String,
    dirty: bool,
    font_size: f32,
    preview_font: Option<String>,
    editor: Entity<EditorState>,
    menu_bar: Entity<AppMenuBar>,
    focus_handle: gpui_kit::FocusHandle,
    /// Scroll handles must outlive a single render: gpui stores a tracked
    /// div's scroll offset inside the handle, so a fresh handle per render
    /// resets the position to zero every frame (scrollbar shows a range but
    /// wheel scrolling appears dead). The editor avoids this by keeping its
    /// scroll state in the persistent EditorState entity.
    read_scroll_handle: ScrollHandle,
    preview_scroll_handle: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for MarkdownView {
    fn focus_handle(&self, _: &App) -> gpui_kit::FocusHandle {
        self.focus_handle.clone()
    }
}

impl MarkdownView {
    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        menu_bar: Entity<AppMenuBar>,
        initial_path: Option<PathBuf>,
    ) -> Self {
        let editor = cx.new(|cx| EditorState::new(window, cx).line_number(false));
        let focus_handle = cx.focus_handle();
        let mut this = Self {
            mode: Mode::Read,
            path: None,
            source: String::new(),
            dirty: false,
            font_size: load_font_size().unwrap_or(DEFAULT_FONT_SIZE),
            preview_font: load_preview_font(),
            editor,
            menu_bar,
            focus_handle,
            read_scroll_handle: ScrollHandle::default(),
            preview_scroll_handle: ScrollHandle::default(),
            _subscriptions: Vec::new(),
        };
        this._subscriptions.push(cx.subscribe_in(
            &this.editor,
            window,
            |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.source = state.read(cx).value().to_string();
                    this.dirty = true;
                    cx.notify();
                }
            },
        ));
        if let Some(path) = initial_path {
            this.load_file(&path, window, cx);
        }

        this
    }

    fn load_file(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                self.source = text;
                self.path = Some(path.to_path_buf());
                self.dirty = false;
                self.mode = Mode::Read;
                let text = self.source.clone();
                self.editor
                    .update(cx, |state, cx| state.set_value(text, window, cx));
                cx.notify();
            }
            Err(err) => {
                window.push_notification(
                    Notification::error(format!("Could not read {}: {err}", path.display())),
                    cx,
                );
            }
        }
    }

    fn open_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open a Markdown file".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(path) = paths.first() {
                    if let Some(view) = this.upgrade() {
                        let _ = cx.update(|window, cx| {
                            view.update(cx, |this, cx| this.load_file(path, window, cx))
                        });
                    }
                }
            }
        })
        .detach();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            self.save_as(window, cx);
            return;
        };
        self.write_to(&path, window, cx);
    }

    fn save_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let directory = self
            .path
            .as_ref()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&directory, Some("untitled.md"));
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                if let Some(view) = this.upgrade() {
                    let _ = cx.update(|window, cx| {
                        view.update(cx, |this, cx| {
                            this.path = Some(path.clone());
                            this.write_to(&path, window, cx);
                        })
                    });
                }
            }
        })
        .detach();
    }

    fn write_to(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        match std::fs::write(path, self.source.as_str()) {
            Ok(()) => {
                self.path = Some(path.to_path_buf());
                self.dirty = false;
                window.push_notification(Notification::info("Saved."), cx);
                cx.notify();
            }
            Err(err) => {
                window.push_notification(
                    Notification::error(format!("Save failed: {err}")),
                    cx,
                );
            }
        }
    }

    fn enter_edit_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.source.clone();
        self.editor
            .update(cx, |state, cx| state.set_value(text, window, cx));
        self.mode = Mode::Edit;
        cx.notify();
    }

    fn exit_edit_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.source.clone();
        self.editor
            .update(cx, |state, cx| state.set_value(text, window, cx));
        self.mode = Mode::Read;
        self.dirty = false;
        cx.notify();
    }

    fn change_font_size(&mut self, delta: f32) {
        self.font_size = (self.font_size + delta).clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
        save_font_size(self.font_size);
    }

    fn reset_font_size(&mut self) {
        self.font_size = DEFAULT_FONT_SIZE;
        save_font_size(DEFAULT_FONT_SIZE);
    }

    fn on_open(&mut self, _: &Open, window: &mut Window, cx: &mut Context<Self>) {
        self.open_dialog(window, cx);
    }

    fn on_save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        if self.path.is_none() && self.source.is_empty() {
            return;
        }
        self.save(window, cx);
    }

    fn on_save_as(&mut self, _: &SaveAs, window: &mut Window, cx: &mut Context<Self>) {
        self.save_as(window, cx);
    }

    fn on_quit(&mut self, _: &Quit, _: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }

    fn on_toggle_edit(&mut self, _: &ToggleEdit, window: &mut Window, cx: &mut Context<Self>) {
        match self.mode {
            Mode::Read => self.enter_edit_mode(window, cx),
            Mode::Edit => self.exit_edit_mode(window, cx),
        }
    }

    fn on_increase_font(&mut self, _: &IncreaseFont, _: &mut Window, cx: &mut Context<Self>) {
        self.change_font_size(1.0);
        cx.notify();
    }

    fn on_decrease_font(&mut self, _: &DecreaseFont, _: &mut Window, cx: &mut Context<Self>) {
        self.change_font_size(-1.0);
        cx.notify();
    }

    fn on_reset_font(&mut self, _: &ResetFont, _: &mut Window, cx: &mut Context<Self>) {
        self.reset_font_size();
        cx.notify();
    }

    fn on_about(&mut self, _: &About, window: &mut Window, cx: &mut Context<Self>) {
        window.open_dialog(cx, |dialog, _, _| {
            dialog
                .title("About mdview")
                .child("A cross-platform Markdown viewer and editor built with gpui-kit.")
        });
    }

    fn set_preview_font(
        &mut self,
        font: Option<String>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.preview_font = font;
        save_preview_font(self.preview_font.as_deref());
        cx.notify();
    }

    fn on_preview_font(
        &mut self,
        _: &PreviewFont,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = cx.entity().downgrade();
        let current = self.preview_font.clone();
        // Create the picker once: the builder below runs again on every frame
        // while the dialog is open, so creating the entity inside it would
        // reset the search input and re-subscribe each time.
        let picker = cx.new(|cx| FontPicker::new(window, cx, current.clone(), target.clone()));
        window.open_dialog(cx, move |dialog, _window, _cx| {
            dialog.title("Preview Font").child(picker.clone())
        });
    }

    fn toolbar(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = cx.theme().border;
        let bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(border)
            .bg(cx.theme().muted);

        let mut bar = bar
            .child(
                Button::new("tb-open")
                    .icon(IconName::FolderOpen)
                    .on_click(cx.listener(|this, _, window, cx| this.open_dialog(window, cx))),
            )
            .child(
                Button::new("tb-save")
                    .icon(IconName::Save)
                    .on_click(cx.listener(|this, _, window, cx| this.on_save(&Save, window, cx))),
            )
            .child(div().w(px(1.)).h(px(20.)).mx_1().bg(border));

        match self.mode {
            Mode::Read => {
                bar = bar.child(
                    Button::new("tb-edit")
                        .icon(IconName::SquarePen)
                        .label("Edit")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.on_toggle_edit(&ToggleEdit, window, cx);
                        })),
                );
            }
            Mode::Edit => {
                bar = bar
                    .child(
                        Button::new("tb-font-dec")
                            .icon(IconName::Minus)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.change_font_size(-1.);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .px_2()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!("{:.0}pt", self.font_size)),
                    )
                    .child(
                        Button::new("tb-font-inc")
                            .icon(IconName::Plus)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.change_font_size(1.);
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("tb-cancel")
                            .icon(IconName::X)
                            .label("Cancel")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.exit_edit_mode(window, cx);
                            })),
                    )
                    .child(
                        Button::new("tb-save-primary")
                            .primary()
                            .icon(IconName::Save)
                            .label("Save")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.on_save(&Save, window, cx);
                            })),
                    );
            }
        }
        bar
    }
}

impl Render for MarkdownView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match &self.path {
            Some(path) => format!(
                "{}{} - mdview",
                path.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                if self.dirty { " *" } else { "" }
            ),
            None => "mdview".to_string(),
        };
        window.set_window_title(&title);

        let has_file = self.path.is_some() || !self.source.is_empty();

        let menu_bar = div()
            .flex()
            .flex_row()
            .items_center()
            .child(self.menu_bar.clone());

        let toolbar = self.toolbar(window, cx);

        let body: gpui_kit::AnyElement = if !has_file {
            empty_state(cx).into_any_element()
        } else {
            match self.mode {
                Mode::Read => {
                    read_mode(
                        &self.source,
                        self.preview_font.as_deref(),
                        &self.read_scroll_handle,
                    )
                    .into_any_element()
                }
                Mode::Edit => edit_mode(window, cx, self).into_any_element(),
            }
        };

        let root = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .track_focus(&self.focus_handle)
            // The TitleBar must stay wrapped in a plain div: as a direct
            // child of the root flex column it collapses the status bar.
            // flex_shrink_0 keeps every fixed region (titlebar, toolbar,
            // status bar) at its natural height when the window is resized;
            // only the body flexes.
            .child(div().flex_none().child(TitleBar::new().child(menu_bar)))
            .child(div().flex_none().child(toolbar))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(div().flex().flex_col().flex_1().min_h_0().overflow_hidden().child(body))
                    .child(div().flex_none().child(status_bar(cx, self))),
            );

        let root = bind_action!(root, cx, Open, on_open);
        let root = bind_action!(root, cx, Save, on_save);
        let root = bind_action!(root, cx, SaveAs, on_save_as);
        let root = bind_action!(root, cx, Quit, on_quit);
        let root = bind_action!(root, cx, ToggleEdit, on_toggle_edit);
        let root = bind_action!(root, cx, IncreaseFont, on_increase_font);
        let root = bind_action!(root, cx, DecreaseFont, on_decrease_font);
        let root = bind_action!(root, cx, ResetFont, on_reset_font);
        let root = bind_action!(root, cx, PreviewFont, on_preview_font);
        let root = bind_action!(root, cx, About, on_about);
        root
    }
}

fn empty_state(cx: &mut Context<MarkdownView>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size_full()
        .gap_4()
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child("No file open"),
        )
        .child(
            Button::new("open-file")
                .primary()
                .label("Open Markdown File")
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_dialog(window, cx);
                })),
        )
}

fn read_mode(
    source: &str,
    preview_font: Option<&str>,
    scroll_handle: &ScrollHandle,
) -> impl IntoElement {
    let mut preview = TextView::markdown("md-preview", source.to_string());
    if let Some(font) = preview_font {
        preview = preview.font_family(font.to_string());
    }
    // Plain overflow divs scroll but never draw a scrollbar; gpui-base's
    // Scrollbar is an explicit element bound to the handle via track_scroll.
    div()
        .flex()
        .flex_col()
        .size_full()
        .overflow_hidden()
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                // min_h_0: without it the flex child grows to content height
                // instead of overflowing, and wheel scrolling does nothing.
                .min_h_0()
                .overflow_hidden()
                .child(
                    div()
                        .id("read-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p_6()
                        .track_scroll(&scroll_handle)
                        .child(preview),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .child(Scrollbar::vertical(scroll_handle).viewport_from_layout()),
                ),
        )
}

fn edit_mode(
    _window: &mut Window,
    cx: &mut Context<MarkdownView>,
    this: &mut MarkdownView,
) -> impl IntoElement {
    let preview_scroll_handle = this.preview_scroll_handle.clone();
    // `h_full` overrides the multiline default (`h_auto`), so the editor
    // fills the whole pane instead of sizing to its content.
    // `appearance(false)` drops the input-style box (bg + border + rounding)
    // so the source pane stays flat white, matching the preview pane.
    let editor_view = Editor::new(&this.editor)
        .text_size(px(this.font_size))
        .h_full()
        .appearance(false);
    let mut preview = TextView::markdown("md-preview", this.source.clone());
    if let Some(font) = this.preview_font.as_deref() {
        preview = preview.font_family(font.to_string());
    }
    h_resizable("md-split")
        .child(
            resizable_panel()
                .size(px(480.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .size_full()
                        .overflow_hidden()
                        .child(
                            div()
                                .px_3()
                                .py_1()
                                .text_color(cx.theme().muted_foreground)
                                .child("Source"),
                        )
                        .child(div().flex_1().overflow_hidden().child(editor_view)),
                ),
        )
        .child(
            resizable_panel()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .size_full()
                        .overflow_hidden()
                        .border_color(cx.theme().border)
                        .child(
                            div()
                                .px_3()
                                .py_1()
                                .text_color(cx.theme().muted_foreground)
                                .child("Preview"),
                        )
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_h_0()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .id("preview-scroll")
                                        .flex_1()
                                        .min_h_0()
                                        .overflow_y_scroll()
                                        .p_4()
                                        .track_scroll(&preview_scroll_handle)
                                        .child(preview),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .child(
                                            Scrollbar::vertical(&preview_scroll_handle)
                                                .viewport_from_layout(),
                                        ),
                                ),
                        ),
                ),
        )
}

fn status_bar(cx: &mut Context<MarkdownView>, this: &mut MarkdownView) -> impl IntoElement {
    let has_file = this.path.is_some() || !this.source.is_empty();
    let left = if has_file {
        let name = this
            .path
            .as_ref()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "Untitled".into());
        let dirty = if this.dirty { " - unsaved changes" } else { "" };
        format!("{name}{dirty}")
    } else {
        "Ready".to_string()
    };

    // Informational strip only - every control lives in the toolbar or the
    // menus, so buttons here would just replicate them.
    div()
        .flex()
        .flex_row()
        .items_center()
        .px_3()
        .py_2()
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(left),
        )
}

struct FontPicker {
    query: Entity<InputState>,
    all_fonts: Vec<String>,
    current: Option<String>,
    target: WeakEntity<MarkdownView>,
    _subscriptions: Vec<Subscription>,
}

impl FontPicker {
    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        current: Option<String>,
        target: WeakEntity<MarkdownView>,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Search fonts..."));
        let all_fonts = cx.text_system().all_font_names();
        let mut this = Self {
            query,
            all_fonts,
            current,
            target,
            _subscriptions: Vec::new(),
        };
        this._subscriptions.push(cx.subscribe_in(
            &this.query,
            window,
            |_, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        ));
        this
    }
}

impl Render for FontPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query.read(cx).value().to_lowercase();
        let filtered: Vec<String> = if query.is_empty() {
            self.all_fonts.clone()
        } else {
            self.all_fonts
                .iter()
                .filter(|f| f.to_lowercase().contains(&query))
                .cloned()
                .collect()
        };
        let current = self.current.clone();
        let target = self.target.clone();

        let mut list = div()
            .id("font-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .rounded_md()
            .border_1()
            .border_color(cx.theme().border)
            .child(font_row(
                "System default".to_string(),
                None,
                current.is_none(),
                target.clone(),
                cx,
            ));
        for font in filtered {
            let selected = current.as_deref() == Some(font.as_str());
            list = list.child(font_row(font.clone(), Some(font), selected, target.clone(), cx));
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(460.))
            .h(px(520.))
            .child(Input::new(&self.query))
            .child(list)
    }
}

fn font_row(
    label: String,
    value: Option<String>,
    selected: bool,
    target: WeakEntity<MarkdownView>,
    cx: &mut Context<FontPicker>,
) -> impl IntoElement {
    let mut row = div()
        .id(label.clone())
        .flex()
        .items_center()
        .px_3()
        .py_2()
        .cursor_pointer()
        .child(label);
    if selected {
        row = row
            .bg(cx.theme().accent)
            .text_color(cx.theme().accent_foreground);
    }
    row.on_click(move |_, window, cx| {
        if let Some(view) = target.upgrade() {
            view.update(cx, |v, cx| v.set_preview_font(value.clone(), window, cx));
        }
        window.close_dialog(cx);
    })
}

fn config_path() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        Some(PathBuf::from(home).join(".mdview-font-size"))
    } else {
        None
    }
}

fn load_font_size() -> Option<f32> {
    let text = std::fs::read_to_string(config_path()?).ok()?;
    text.trim().parse().ok()
}

fn save_font_size(size: f32) {
    if let Some(path) = config_path() {
        let _ = std::fs::write(path, size.to_string());
    }
}

fn preview_font_path() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        Some(PathBuf::from(home).join(".mdview-preview-font"))
    } else {
        None
    }
}

fn load_preview_font() -> Option<String> {
    let text = std::fs::read_to_string(preview_font_path()?).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed == "default" {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn save_preview_font(font: Option<&str>) {
    if let Some(path) = preview_font_path() {
        let _ = std::fs::write(path, font.unwrap_or("default"));
    }
}