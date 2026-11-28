//! Headless UI integration tests (gpui-kit `test-support`).
//!
//! Verifies the VisiGrid-style drag multi-select interaction on the real
//! AppView without a visible window: pointer-down on B3, drag to D6,
//! pointer-up — the selection range must extend from the anchor.
//!
//! Layout notes (empirically derived from probe tests):
//!   workbook sidebar = 232 px at the left of the main row (batch 13);
//!   column A starts at window x = 92 + 232 (sidebar) = 324
//!   row 1 starts at window y = 148 (= GRID_TOP 100 + grid.top 24 + cell.top 24)
//!   default cw = 90, rh = 25
//!
//! Run: cargo test --test drag_select

use gpui_kit::test::{TestEventExt, TestWindowExt};
use gpui_kit::{px, point, TestAppContext};
use rds_excel::app::AppView;

#[gpui_kit::test]
fn debug_window_bounds(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let (cw, rh) = view.read_with(&*cx, |v, _cx| {
        (v.column_width(1), v.row_height(1))
    });
    let bounds = cx.update(|window, _app| window.fully_visible_bounds());
    println!("=== DEBUG: fully_visible_bounds = {:?}, cw={}, rh={} ===", bounds, cw, rh);
}

#[gpui_kit::test]
fn drag_select_extends_range(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    // Empirically derived layout: B3 center = (232+92+90+45, 148+25+12.5) = (459, 210.5)
    let from = point(px(459.0), px(210.5));
    // D6 center = (232+92+3*90+45, 148+5*25+12.5) = (639, 285.5)
    let to = point(px(639.0), px(285.5));

    cx.update(|window, app| {
        window.drag(from, to, app);
    });

    let range = view.read_with(&*cx, |view, _cx| view.selection_range());
    println!("drag_select_extends_range: after drag {from:?}->{to:?} range {range:?}");
    assert_eq!(range, [3, 2, 6, 4], "drag from B3 to D6 must select B3:D6");
}

#[gpui_kit::test]
fn single_click_keeps_single_selection(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    // B3 center = (459, 210.5)
    let pos = point(px(459.0), px(210.5));

    cx.update(|window, app| {
        window.pointer_down(pos, gpui_kit::MouseButton::Left, app);
        window.pointer_up(pos, gpui_kit::MouseButton::Left, app);
    });

    let range = view.read_with(&*cx, |view, _cx| view.selection_range());
    println!("single_click_keeps_single_selection: click {pos:?} -> range {range:?}");
    assert_eq!(range, [3, 2, 3, 2], "click on B3 selects only B3");
}

#[gpui_kit::test]
fn click_then_move_without_press_keeps_single(cx: &mut TestAppContext) {
    // Batch 9 regression: a click must not leak a drag anchor — moving the
    // pointer afterwards (no button pressed) must NOT extend the selection.
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let b3 = point(px(459.0), px(210.5)); // B3
    let d6 = point(px(639.0), px(285.5)); // D6

    cx.update(|window, app| {
        window.pointer_down(b3, gpui_kit::MouseButton::Left, app);
        window.pointer_up(b3, gpui_kit::MouseButton::Left, app);
        // Hover/move to D6 without pressing any button.
        window.pointer_move(d6, None, app);
    });

    let range = view.read_with(&*cx, |view, _cx| view.selection_range());
    println!("click_then_move_without_press_keeps_single: range {range:?}");
    assert_eq!(range, [3, 2, 3, 2], "moving without a pressed button must keep the single selection");
}

#[gpui_kit::test]
fn press_and_cross_cell_extends(cx: &mut TestAppContext) {
    // Press on B3 and drag across into C4 (past the 4px threshold): the
    // selection must extend — real drag multi-select still works.
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let b3 = point(px(459.0), px(210.5));
    let c4 = point(px(549.0), px(235.5));

    cx.update(|window, app| {
        window.pointer_down(b3, gpui_kit::MouseButton::Left, app);
        window.pointer_move(c4, Some(gpui_kit::MouseButton::Left), app);
        window.pointer_up(c4, gpui_kit::MouseButton::Left, app);
    });

    let range = view.read_with(&*cx, |view, _cx| view.selection_range());
    println!("press_and_cross_cell_extends: range {range:?}");
    assert_eq!(range, [3, 2, 4, 3], "press + drag across cells must extend the selection");
}
