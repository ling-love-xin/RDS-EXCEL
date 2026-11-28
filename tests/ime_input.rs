//! Headless tests for the IME / platform-text-input path (batch 18).
//!
//! The platform layer (gpui-fast-windows) turns `WM_IME_COMPOSITION` into
//! `InputHandler::replace_and_mark_text_in_range` / `replace_text_in_range`,
//! and `WM_CHAR` into `replace_text_in_range`. These tests drive exactly that
//! protocol through `TestInput`, against the real `EntityInputHandler` impl on
//! `AppView`, without a native IME.
//!
//! Layout: A1 top-left is (324, 148) and its centre (369, 160.5), with the
//! 232 px sidebar (batch 13) included. A2 centre is (369, 185.5).
//!
//! Run: cargo test --test ime_input

use gpui_kit::test::TestInput;
use gpui_kit::{
    px, point, size, Bounds, ElementInputHandler, InputEvent, MouseButton, MouseDownEvent,
    MouseUpEvent, TestAppContext,
};
use rds_excel::app::AppView;

fn handler_bounds() -> Bounds<gpui_kit::Pixels> {
    Bounds::new(point(px(324.0), px(148.0)), size(px(90.0), px(25.0)))
}

#[gpui_kit::test]
fn ime_composition_previews_then_commits_cjk(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let pos = point(px(369.0), px(160.5)); // A1

    cx.update(|window, app| {
        let modifiers = window.modifiers();
        // Double click on A1 opens the in-cell editor (same shape as
        // tests/double_click.rs, which needs click_count = 2 explicitly).
        for click_count in [1usize, 2usize] {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers,
                    click_count,
                    first_mouse: false,
                }
                .to_platform_input(),
                app,
            );
            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers,
                    click_count,
                }
                .to_platform_input(),
                app,
            );
        }
    });

    let opened = view.read_with(&*cx, |v, _| {
        v.wb.editing.as_ref().map(|e| e.text.clone())
    });
    assert_eq!(opened.as_deref(), Some(""), "A1 editor must open empty");

    cx.update(|window, app| {
        let handler = ElementInputHandler::new(handler_bounds(), view.clone());
        let mut input = TestInput::new(handler, window);
        // Pre-edit: pinyin being composed, caret at its end.
        input.compose_text(None, "zhong", Some(5..5), app);
        assert_eq!(input.marked_text_range(app), Some(0..5));
        assert_eq!(
            view.read(app).wb.editing.as_ref().unwrap().text,
            "zhong",
            "pre-edit text is visible in the cell while composing"
        );
        // The IME replaces the pre-edit with the chosen candidate.
        input.commit_text("中", app);
        assert_eq!(
            input.marked_text_range(app),
            None,
            "a commit ends the composition"
        );
        assert_eq!(input.selected_text_range(app).unwrap().range, 1..1);
    });

    let text = view.read_with(&*cx, |v, _| v.wb.editing.as_ref().map(|e| e.text.clone()));
    assert_eq!(text.as_deref(), Some("中"));

    // Enter commits the editor into the engine.
    cx.update(|window, app| {
        window.dispatch_event(
            gpui_kit::KeyDownEvent {
                keystroke: gpui_kit::Keystroke {
                    modifiers: Default::default(),
                    key: "enter".into(),
                    key_char: None,
                },
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            app,
        );
    });
    let a1 = view.read_with(&*cx, |v, _| v.wb.cell_input(1, 1));
    assert_eq!(a1, "中", "Enter must commit the composed text into A1");
}

#[gpui_kit::test]
fn ime_preedit_updates_in_place_and_cancel_drops_it(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let pos = point(px(369.0), px(160.5)); // A1

    cx.update(|window, app| {
        let modifiers = window.modifiers();
        for click_count in [1usize, 2usize] {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers,
                    click_count,
                    first_mouse: false,
                }
                .to_platform_input(),
                app,
            );
            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers,
                    click_count,
                }
                .to_platform_input(),
                app,
            );
        }
    });

    cx.update(|window, app| {
        let handler = ElementInputHandler::new(handler_bounds(), view.clone());
        let mut input = TestInput::new(handler, window);
        input.compose_text(None, "zho", Some(3..3), app);
        assert_eq!(input.marked_text_range(app), Some(0..3));
        // A shorter pre-edit must replace, not append to, the previous one.
        input.compose_text(None, "zh", Some(2..2), app);
        assert_eq!(input.marked_text_range(app), Some(0..2));
        assert_eq!(view.read(app).wb.editing.as_ref().unwrap().text, "zh");
        // Empty pre-edit = composition cancelled.
        input.compose_text(None, "", None, app);
        assert_eq!(input.marked_text_range(app), None);
        drop(input);
    });

    let text = view.read_with(&*cx, |v, _| v.wb.editing.as_ref().map(|e| e.text.clone()));
    assert_eq!(text.as_deref(), Some(""));
}

#[gpui_kit::test]
fn ascii_wm_char_lands_once_and_cjk_commit_applies(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let pos = point(px(369.0), px(160.5)); // A1

    cx.update(|window, app| {
        let modifiers = window.modifiers();
        for click_count in [1usize, 2usize] {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers,
                    click_count,
                    first_mouse: false,
                }
                .to_platform_input(),
                app,
            );
            window.dispatch_event(
                MouseUpEvent {
                    button: MouseButton::Left,
                    position: pos,
                    modifiers,
                    click_count,
                }
                .to_platform_input(),
                app,
            );
        }
    });

    cx.update(|window, app| {
        let handler = ElementInputHandler::new(handler_bounds(), view.clone());
        let mut input = TestInput::new(handler, window);
        // While editing, printable text comes from the platform (WM_CHAR
        // translation), never from the key_char path: an IME swallows those
        // keydowns, so a key_char insert would corrupt the composition.
        input.commit_text("a", app);
        assert_eq!(view.read(app).wb.editing.as_ref().unwrap().text, "a");
        input.commit_text("bc", app);
        assert_eq!(view.read(app).wb.editing.as_ref().unwrap().text, "abc");
        // A CJK commit has no keydown equivalent and must land too.
        input.commit_text("中", app);
        assert_eq!(view.read(app).wb.editing.as_ref().unwrap().text, "abc中");
        drop(input);
    });

    // The key_char path no longer inserts while editing.
    cx.update(|window, app| {
        window.dispatch_event(
            gpui_kit::KeyDownEvent {
                keystroke: gpui_kit::Keystroke {
                    modifiers: Default::default(),
                    key: "z".into(),
                    key_char: Some("z".into()),
                },
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            app,
        );
    });
    let text = view.read_with(&*cx, |v, _| v.wb.editing.as_ref().map(|e| e.text.clone()));
    assert_eq!(text.as_deref(), Some("abc中"));
}

#[gpui_kit::test]
fn typing_on_selected_cell_opens_editor_without_duplicating(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let pos = point(px(369.0), px(185.5)); // A2

    // Single click selects A2; no editor yet.
    cx.update(|window, app| {
        let modifiers = window.modifiers();
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: pos,
                modifiers,
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            app,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: pos,
                modifiers,
                click_count: 1,
            }
            .to_platform_input(),
            app,
        );
    });
    let opened = view.read_with(&*cx, |v, _| v.wb.editing.is_some());
    assert!(!opened, "a single click must not open the editor");

    // Typing on the selected cell opens the editor from the keydown path.
    cx.update(|window, app| {
        window.dispatch_event(
            gpui_kit::KeyDownEvent {
                keystroke: gpui_kit::Keystroke {
                    modifiers: Default::default(),
                    key: "x".into(),
                    key_char: Some("x".into()),
                },
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            app,
        );
    });
    let text = view.read_with(&*cx, |v, _| v.wb.editing.as_ref().map(|e| e.text.clone()));
    assert_eq!(text.as_deref(), Some("x"), "the first key starts the edit");

    cx.update(|window, app| {
        let handler = ElementInputHandler::new(handler_bounds(), view.clone());
        let mut input = TestInput::new(handler, window);
        // The platform re-delivers that first character as WM_CHAR.
        input.commit_text("x", app);
        assert_eq!(
            view.read(app).wb.editing.as_ref().unwrap().text,
            "x",
            "the WM_CHAR echo of the opening key must be dropped"
        );
        // Later characters have no keydown copy and land normally.
        input.commit_text("y", app);
        assert_eq!(view.read(app).wb.editing.as_ref().unwrap().text, "xy");
        drop(input);
    });

    cx.update(|window, app| {
        window.dispatch_event(
            gpui_kit::KeyDownEvent {
                keystroke: gpui_kit::Keystroke {
                    modifiers: Default::default(),
                    key: "enter".into(),
                    key_char: None,
                },
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            app,
        );
    });
    let a2 = view.read_with(&*cx, |v, _| v.wb.cell_input(2, 1));
    assert_eq!(a2, "xy");
}
