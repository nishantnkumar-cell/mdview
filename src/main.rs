// mdview - a cross-platform Markdown viewer and editor built with gpui-kit.
// Read mode by default; Edit mode shows source and preview side by side.

use std::path::{Path, PathBuf};

use gpui_kit::{
    actions, px, App, AppContext as _, Context, Entity, Focusable, InteractiveElement as _,
    IntoElement, KeyBinding, Menu, MenuItem, ParentElement as _, PathPromptOptions, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
};
use gpui_kit::component::{
    ActiveTheme as _, TitleBar, WindowExt,
    button::{Button, ButtonVariants as _},
    global_state::GlobalState,
    input::{Editor, EditorState, InputEvent},
    menu::AppMenuBar,
    notification::Notification,
    resizable::{h_resizable, resizable_panel},
    text::TextView,
};

actions!(mdview, [Open, Save, SaveAs, Quit, ToggleEdit, IncreaseFont, DecreaseFont, ResetFont, About]);

const DEFAULT_FONT_SIZE: f32 = 14.0;
const MIN_FONT_SIZE: f32 = 8.0;
const MAX_FONT_SIZE: f32 = 32.0;

fn main() {
    let initial_path: Option<PathBuf> = std::env::args().nth(1).map(PathBuf::from);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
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
    editor: Entity<EditorState>,
    menu_bar: Entity<AppMenuBar>,
    focus_handle: gpui_kit::FocusHandle,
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
            editor,
            menu_bar,
            focus_handle,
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

        let body: gpui_kit::AnyElement = if !has_file {
            empty_state(cx).into_any_element()
        } else {
            match self.mode {
                Mode::Read => read_mode(&self.source).into_any_element(),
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
            .child(TitleBar::new().child(menu_bar))
            .child(div().flex().flex_col().flex_1().overflow_hidden().child(body))
            .child(status_bar(window, cx, self));

        let root = bind_action!(root, cx, Open, on_open);
        let root = bind_action!(root, cx, Save, on_save);
        let root = bind_action!(root, cx, SaveAs, on_save_as);
        let root = bind_action!(root, cx, Quit, on_quit);
        let root = bind_action!(root, cx, ToggleEdit, on_toggle_edit);
        let root = bind_action!(root, cx, IncreaseFont, on_increase_font);
        let root = bind_action!(root, cx, DecreaseFont, on_decrease_font);
        let root = bind_action!(root, cx, ResetFont, on_reset_font);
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

fn read_mode(source: &str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .size_full()
        .overflow_hidden()
        .child(
            div()
                .id("read-scroll")
                .flex_1()
                .overflow_y_scroll()
                .p_6()
                .child(TextView::markdown("md-preview", source.to_string())),
        )
}

fn edit_mode(
    _window: &mut Window,
    cx: &mut Context<MarkdownView>,
    this: &mut MarkdownView,
) -> impl IntoElement {
    let editor_view = Editor::new(&this.editor).text_size(px(this.font_size));
    h_resizable("md-split")
        .child(
            resizable_panel()
                .size(px(480.))
                .child(div().size_full().overflow_hidden().child(editor_view)),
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
                                .id("preview-scroll")
                                .flex_1()
                                .overflow_y_scroll()
                                .p_4()
                                .child(TextView::markdown(
                                    "md-preview",
                                    this.source.clone(),
                                )),
                        ),
                ),
        )
}

fn status_bar(
    window: &mut Window,
    cx: &mut Context<MarkdownView>,
    this: &mut MarkdownView,
) -> impl IntoElement {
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

    let mut right: Vec<gpui_kit::AnyElement> = Vec::new();
    if has_file {
        match this.mode {
            Mode::Read => right.push(
                Button::new("edit")
                    .primary()
                    .label("Edit")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.enter_edit_mode(window, cx);
                    }))
                    .into_any_element(),
            ),
            Mode::Edit => {
                right.push(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .text_color(cx.theme().muted_foreground)
                                .child("Source font:"),
                        )
                        .child(
                            Button::new("font-down")
                                .label("A-")
                                .tooltip("Decrease source font size")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.change_font_size(-1.0);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .w(px(48.))
                                .text_center()
                                .child(format!("{}pt", this.font_size as i32)),
                        )
                        .child(
                            Button::new("font-up")
                                .label("A+")
                                .tooltip("Increase source font size")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.change_font_size(1.0);
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
                right.push(
                    Button::new("cancel")
                        .label("Cancel")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.exit_edit_mode(window, cx);
                        }))
                        .into_any_element(),
                );
                right.push(
                    Button::new("save")
                        .primary()
                        .label("Save")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.save(window, cx);
                        }))
                        .into_any_element(),
                );
            }
        }
    }

    let _ = window;
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_t_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(left),
        )
        .children(right)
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