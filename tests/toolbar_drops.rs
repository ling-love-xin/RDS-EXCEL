//! Headless UI tests for the batch-8 toolbar dropdowns (IronCalc alignment):
//! the "123" number-format picker, font color and fill color launchers.
//!
//! Layout (coordinates empirically probed by tests/probe_toolbar.rs):
//!   menu bar   y 0..=28   (MENU_H)
//!   toolbar    y 28..=68  (TOOLBAR_H)  -> button center y = 48
//!   dropdown   top = MENU_H + TOOLBAR_H = 68
//!   "123" launcher   x 256..=300, center (276, 48)
//!   font-color "A"   x 536..=580, center (558, 48)
//!
//! Run: cargo test --test toolbar_drops

use gpui_kit::test::TestEventExt;
use gpui_kit::{px, point, TestAppContext};
use rds_excel::app::AppView;

#[gpui_kit::test]
fn numfmt_launcher_opens_dropdown(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let btn = point(px(276.0), px(48.0)); // "123" launcher center

    cx.update(|window, app| {
        window.pointer_down(btn, gpui_kit::MouseButton::Left, app);
        window.pointer_up(btn, gpui_kit::MouseButton::Left, app);
    });

    let open = view.read_with(&*cx, |v, _cx| v.toolbar_drop_open());
    println!("numfmt_launcher_opens_dropdown: open={open}");
    assert!(open, "clicking the \"123\" launcher must open the number-format dropdown");
}

#[gpui_kit::test]
fn numfmt_dropdown_applies_format(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));
    let btn = point(px(276.0), px(48.0));

    cx.update(|window, app| {
        window.pointer_down(btn, gpui_kit::MouseButton::Left, app);
        window.pointer_up(btn, gpui_kit::MouseButton::Left, app);
    });

    // Dropdown panel: top = 68, left = anchor x = 276 (clamped), w = 210.
    // Item row height is ~24-26px in the test environment (probed empirically):
    //   General   72..~97
    //   "0"       ~97..~122
    //   "0.00"    ~122..~148   <- y=130 lands in "0.00"
    let item = point(px(304.0), px(130.0));
    cx.update(|window, app| {
        window.pointer_down(item, gpui_kit::MouseButton::Left, app);
        window.pointer_up(item, gpui_kit::MouseButton::Left, app);
    });

    let (fmt, open) = view.read_with(&*cx, |v, _cx| (v.cell_num_fmt(0, 0), v.toolbar_drop_open()));
    println!("numfmt_dropdown_applies_format: fmt={fmt} open={open}");
    assert_eq!(fmt, "0.00", "picking \"0.00\" from the dropdown must apply it to A1");
    assert!(!open, "dropdown must close after picking a format");
}

#[gpui_kit::test]
fn color_launcher_toggles(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    // Font-color launcher "A": probed center (558, 48).
    let btn = point(px(558.0), px(48.0));

    cx.update(|window, app| {
        window.pointer_down(btn, gpui_kit::MouseButton::Left, app);
        window.pointer_up(btn, gpui_kit::MouseButton::Left, app);
    });
    let open1 = view.read_with(&*cx, |v, _cx| v.toolbar_drop_open());
    println!("color_launcher_toggles: open1={open1}");
    assert!(open1, "clicking the font-color launcher must open the swatch grid");

    // Toggle again to close.
    cx.update(|window, app| {
        window.pointer_down(btn, gpui_kit::MouseButton::Left, app);
        window.pointer_up(btn, gpui_kit::MouseButton::Left, app);
    });
    let open2 = view.read_with(&*cx, |v, _cx| v.toolbar_drop_open());
    println!("color_launcher_toggles: open2={open2}");
    assert!(!open2, "clicking the same launcher again must close the dropdown");
}
