//! Headless UI integration tests for IronCalc-parity interactions:
//! double-click must start cell editing (batch 12 follow-up).
//!
//! gpui_kit's TestEventExt::pointer_down hard-codes click_count=1, so this
//! test dispatches MouseDownEvent directly with click_count=2 to exercise
//! the real cell on_mouse_down path (`ev.click_count >= 2 -> begin_edit`).
//!
//! Layout (same as drag_select.rs): B3 center = (459, 210.5) with the 232 px
//! workbook sidebar on the left (batch 13).
//!
//! Run: cargo test --test double_click

use gpui_kit::{px, point, InputEvent, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext};
use rds_excel::app::AppView;

#[gpui_kit::test]
fn double_click_starts_editing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let pos = point(px(459.0), px(210.5)); // B3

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
        // Second click of a double click.
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: pos,
                modifiers,
                click_count: 2,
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
                click_count: 2,
            }
            .to_platform_input(),
            app,
        );
    });

    let editing = view.read_with(&*cx, |v, _| v.wb.editing.is_some());
    println!("double_click_starts_editing: editing={editing}");
    assert!(editing, "double click must start cell editing");
}

#[gpui_kit::test]
fn single_click_does_not_start_editing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let pos = point(px(459.0), px(210.5)); // B3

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

    let editing = view.read_with(&*cx, |v, _| v.wb.editing.is_some());
    println!("single_click_does_not_start_editing: editing={editing}");
    assert!(!editing, "single click must not start cell editing");
}
