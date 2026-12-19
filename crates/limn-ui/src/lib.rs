//! Limn UI library — the view types the bin (and tests) render with.
//!
//! Splitting this out of `main.rs` lets tests construct `DocumentView`
//! and `EditorView` directly via `TestAppContext`.

use gpui::{
    div, rgb, App, AppContext as _, Context, Entity, FocusHandle, Focusable, IntoElement,
    KeyBinding, ParentElement, Render, SharedString, Styled, Subscription, Window,
};
use gpui_component::input::{InputEvent, Redo, Textarea, TextareaState};

use limn_core::block::{Block, BlockKind};

pub mod feature_flags;
pub mod shell;

pub use feature_flags::FeatureFlags;

/// Read-only view of a parsed Markdown document.
pub struct DocumentView {
    pub title: SharedString,
    pub blocks: Vec<Block>,
}

impl Render for DocumentView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let bg = rgb(0x00fa_f9f6);
        let fg = rgb(0x001a_1a1a);

        div()
            .size_full()
            .bg(bg)
            .text_color(fg)
            .p_8()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .opacity(0.5)
                    .child(format!("Limn — {}", self.title)),
            )
            .children(self.blocks.iter().map(render_block))
    }
}

/// Key context `gpui_component` gives its text inputs.
const INPUT_KEY_CONTEXT: &str = "Input";

/// Editor key bindings layered on top of the ones `gpui_component::init`
/// registers. `gpui_component` binds redo to `ctrl-y` outside macOS;
/// limn also accepts `ctrl-shift-z` there. Bind these after
/// `gpui_component::init` so they sit alongside its defaults.
#[must_use]
pub fn editor_key_bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new(
        "ctrl-shift-z",
        Redo,
        Some(INPUT_KEY_CONTEXT),
    )]
}

/// Editable view of a document, backed by `gpui_component`'s
/// multi-line `TextareaState`. Text entry, IME, cursor movement,
/// selection, clipboard, and undo/redo all come from `TextareaState` —
/// this view only wires the widget up and keeps its title.
/// Soft wrap is on by default in `TextareaState`.
pub struct EditorView {
    pub title: SharedString,
    input: Entity<TextareaState>,
    _subscriptions: Vec<Subscription>,
}

impl EditorView {
    #[must_use]
    pub fn new(
        title: SharedString,
        initial_text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| TextareaState::new(window, cx).default_value(initial_text));

        let subscriptions = vec![cx.subscribe_in(
            &input,
            window,
            |_view, _input, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            },
        )];

        Self {
            title,
            input,
            _subscriptions: subscriptions,
        }
    }

    /// The editor's current text, read straight from `TextareaState`.
    #[must_use]
    pub fn value(&self, cx: &App) -> SharedString {
        self.input.read(cx).value()
    }
}

impl Focusable for EditorView {
    /// The editor's focus is the input's: focusing the view puts the
    /// caret in the text field.
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let bg = rgb(0x00fa_f9f6);
        let fg = rgb(0x001a_1a1a);

        div()
            .size_full()
            .bg(bg)
            .text_color(fg)
            .p_8()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .opacity(0.5)
                    .child(format!("Limn — {}", self.title)),
            )
            .child(
                // Fill the rest of the window: a textarea is only as tall
                // as its row count unless given a height.
                div()
                    .flex_1()
                    .min_h_0()
                    .child(Textarea::new(&self.input).h_full()),
            )
    }
}

/// Render one block as a `Div`. Public so tests can poke individual
/// blocks if they need to.
#[must_use]
pub fn render_block(block: &Block) -> gpui::Div {
    let text = block.text.clone();
    match block.kind {
        BlockKind::Heading { level } => {
            let inner = match level {
                1 => div().text_2xl(),
                2 => div().text_xl(),
                _ => div().text_lg(),
            };
            div().child(inner.child(text))
        }
        BlockKind::Paragraph => div().child(div().child(text)),
    }
}
