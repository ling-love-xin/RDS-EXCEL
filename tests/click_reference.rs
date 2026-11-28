//! Headless regression tests for the batch-14 follow-up bug:
//! clicking cells kept gluing cell addresses into the edit buffer, so a cell
//! ended up containing text like "A1D8" even though the user was only
//! navigating (see src/app/grid.rs, reference-mode branch).
//!
//! Layout (same as drag_select.rs / double_click.rs): with the 232 px workbook
//! sidebar, A1 centre = (369, 160.5) and D8 centre = (639, 335.5).
//!
//! Run: cargo test --test click_reference

use gpui_kit::{px, point, InputEvent, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext};
use rds_excel::app::AppView;
use rds_excel::engine::EditState;

fn press(
    window: &mut gpui_kit::Window,
    app: &mut gpui_kit::App,
    pos: gpui_kit::Point<gpui_kit::Pixels>,
    count: usize,
) {
    let modifiers = window.modifiers();
    window.dispatch_event(
        MouseDownEvent {
            button: MouseButton::Left,
            position: pos,
            modifiers,
            click_count: count,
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
            click_count: count,
        }
        .to_platform_input(),
        app,
    );
}

/// Plain navigation must never write cell addresses into any cell.
#[gpui_kit::test]
fn single_click_never_writes_address(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let a1 = point(px(369.0), px(160.5));
    let d8 = point(px(639.0), px(335.5));

    cx.update(|window, app| {
        press(window, app, a1, 1);
        press(window, app, d8, 1);
    });

    view.read_with(&*cx, |v, _| {
        assert!(!v.wb.editing.is_some(), "single clicks must not enter edit");
        assert!(
            v.wb.cell_input(1, 1).is_empty(),
            "A1 must stay empty, got {:?}",
            v.wb.cell_input(1, 1)
        );
        assert!(
            v.wb.cell_input(8, 4).is_empty(),
            "D8 must stay empty, got {:?}",
            v.wb.cell_input(8, 4)
        );
        assert_eq!(v.selection_range(), [8, 4, 8, 4]);
    });
}

/// A click that leaves an edit session (double click / F2 / formula bar) must
/// commit it and navigate instead of appending the clicked address.
#[gpui_kit::test]
fn click_after_entering_edit_commits(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let a1 = point(px(369.0), px(160.5));
    let d8 = point(px(639.0), px(335.5));

    cx.update(|window, app| {
        press(window, app, a1, 1);
        press(window, app, a1, 2); // double click -> begin_edit on A1
    });
    view.read_with(&*cx, |v, _| {
        assert!(v.wb.editing.is_some(), "double click must start editing");
    });

    cx.update(|window, app| press(window, app, d8, 1));

    view.read_with(&*cx, |v, _| {
        assert!(
            !v.wb.editing.is_some(),
            "clicking another cell must commit the edit"
        );
        assert!(
            v.wb.cell_input(8, 4).is_empty(),
            "D8 must not receive the clicked address, got {:?}",
            v.wb.cell_input(8, 4)
        );
        assert!(
            v.wb.cell_input(1, 1).is_empty(),
            "A1 must not receive the clicked address, got {:?}",
            v.wb.cell_input(1, 1)
        );
        assert_eq!(v.selection_range(), [8, 4, 8, 4]);
    });
}

/// Reference picking must still work while a formula is being typed.
#[gpui_kit::test]
fn click_while_composing_formula_inserts_reference(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let d8 = point(px(639.0), px(335.5));

    cx.update(|_window, app| {
        view.update(app, |v, _cx| {
            v.wb.editing = Some(EditState::new("="));
        });
    });

    cx.update(|window, app| press(window, app, d8, 1));

    view.read_with(&*cx, |v, _| {
        assert!(
            v.wb.editing.is_some(),
            "formula reference picking keeps the editor open"
        );
        assert_eq!(v.formula_text(), "=D8");
    });
}
