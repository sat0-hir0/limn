//! Editing behaviour of `EditorView`.
//!
//! Drives the editor through gpui's simulated input and keystroke path
//! inside a headless test window: text entry, cursor movement,
//! selection, delete, copy / cut / paste, and undo / redo. IME
//! composition needs a real platform input method and is checked by
//! hand, not here.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{AnyWindowHandle, AppContext as _, Entity, Focusable, TestAppContext};
use gpui_component::Root;

use limn_ui::{editor_key_bindings, EditorView};

/// Open an `EditorView` inside `gpui_component::Root` (the input looks
/// `Root` up while rendering) and put the caret in it.
fn open_editor(cx: &mut TestAppContext, text: &str) -> (AnyWindowHandle, Entity<EditorView>) {
    cx.update(gpui_component::init);
    cx.update(|cx| cx.bind_keys(editor_key_bindings()));

    let text = text.to_string();
    let slot: Rc<RefCell<Option<Entity<EditorView>>>> = Rc::default();
    let captured = slot.clone();
    let window = cx.add_window(move |window, cx| {
        let editor = cx.new(|cx| EditorView::new("note.md".into(), text, window, cx));
        editor.focus_handle(cx).focus(window, cx);
        *captured.borrow_mut() = Some(editor.clone());
        Root::new(editor, window, cx)
    });

    cx.run_until_parked();
    let editor = slot.borrow_mut().take().expect("editor should be created");
    (window.into(), editor)
}

fn value(editor: &Entity<EditorView>, cx: &mut TestAppContext) -> String {
    editor.read_with(cx, |editor, cx| editor.value(cx).to_string())
}

#[gpui::test]
fn typing_inserts_text(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "hello");

    assert_eq!(value(&editor, cx), "hello");
}

#[gpui::test]
fn cursor_movement_changes_where_text_is_inserted(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "ac");
    cx.simulate_keystrokes(window, "left");
    cx.simulate_input(window, "b");

    assert_eq!(value(&editor, cx), "abc");
}

#[gpui::test]
fn backspace_deletes_the_character_before_the_caret(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "abc");
    cx.simulate_keystrokes(window, "backspace");

    assert_eq!(value(&editor, cx), "ab");
}

#[gpui::test]
fn select_all_then_delete_clears_the_text(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "some text");
    cx.simulate_keystrokes(window, "ctrl-a backspace");

    assert_eq!(value(&editor, cx), "");
}

#[gpui::test]
fn shift_arrow_selection_is_replaced_by_typing(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "abc");
    cx.simulate_keystrokes(window, "shift-left shift-left");
    cx.simulate_input(window, "X");

    assert_eq!(value(&editor, cx), "aX");
}

#[gpui::test]
fn cut_and_paste_move_the_selection(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "abc");
    cx.simulate_keystrokes(window, "ctrl-a ctrl-x");
    assert_eq!(value(&editor, cx), "");

    cx.simulate_keystrokes(window, "ctrl-v ctrl-v");
    assert_eq!(value(&editor, cx), "abcabc");
}

#[gpui::test]
fn copy_keeps_the_text_and_paste_duplicates_it(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "");

    cx.simulate_input(window, "abc");
    cx.simulate_keystrokes(window, "ctrl-a ctrl-c");
    assert_eq!(value(&editor, cx), "abc");

    cx.simulate_keystrokes(window, "right ctrl-v");
    assert_eq!(value(&editor, cx), "abcabc");
}

#[gpui::test]
fn undo_reverts_and_redo_reapplies_with_ctrl_shift_z(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "start");

    // Replace the whole text with one keystroke so the change is a
    // single undo step (simulated input records one step per key).
    cx.simulate_keystrokes(window, "ctrl-a");
    cx.simulate_input(window, "x");
    assert_eq!(value(&editor, cx), "x");

    cx.simulate_keystrokes(window, "ctrl-z");
    assert_eq!(value(&editor, cx), "start");

    cx.simulate_keystrokes(window, "ctrl-shift-z");
    assert_eq!(value(&editor, cx), "x");
}

#[gpui::test]
fn redo_also_works_with_ctrl_y(cx: &mut TestAppContext) {
    let (window, editor) = open_editor(cx, "start");

    cx.simulate_keystrokes(window, "ctrl-a");
    cx.simulate_input(window, "x");
    cx.simulate_keystrokes(window, "ctrl-z");
    assert_eq!(value(&editor, cx), "start");

    cx.simulate_keystrokes(window, "ctrl-y");
    assert_eq!(value(&editor, cx), "x");
}
