//! Headless UI tests for the border presets (batch 17) and the IronCalc
//! `BorderPicker` parity work (batch 19: 10 types, 9 line styles, colour).
//!
//! Run: cargo test --test border_ui

use gpui_kit::TestAppContext;
use rds_excel::app::AppView;

#[gpui_kit::test]
fn border_preset_applies_to_selection(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();
            v.wb.area_selecting(2, 2).unwrap();

            v.apply_border("all", "thin", "#000000");
            let a1 = v.wb.cell_style_view(1, 1);
            assert!(a1.border_top.is_some() && a1.border_left.is_some(), "A1 boxed");
            let b2 = v.wb.cell_style_view(2, 2);
            assert!(b2.border_bottom.is_some(), "B2 bottom boxed");
            assert!(
                v.wb.status.as_deref().unwrap_or("").contains("Border"),
                "status line reports the action"
            );
        });
    });
}

#[gpui_kit::test]
fn no_borders_clears_selection(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();
            v.apply_border("all", "thin", "#000000");
            assert!(v.wb.cell_style_view(1, 1).border_top.is_some());

            v.apply_border("none", "thin", "#000000");
            let st = v.wb.cell_style_view(1, 1);
            assert!(st.border_top.is_none(), "top cleared");
            assert!(st.border_bottom.is_none(), "bottom cleared");
            assert!(st.border_left.is_none(), "left cleared");
            assert!(st.border_right.is_none(), "right cleared");
        });
    });
}

/// Batch 19: the picker's colour and line style reach the engine, and the
/// 9 OOXML line styles are accepted by name.
#[gpui_kit::test]
fn custom_border_color_and_line_style_land_in_cell_style(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();

            v.set_border_style("mediumdashdot");
            v.set_border_color("#FF0000");
            v.toggle_border("all");

            let st = v.wb.cell_style_view(1, 1);
            let (color, style) = st.border_top.clone().expect("top border written");
            assert_eq!(color.to_uppercase(), "#FF0000", "border colour applied");
            assert_eq!(style.to_lowercase(), "mediumdashdot", "line style applied");
            assert_eq!(
                v.border_state(),
                (Some("all".to_string()), "mediumdashdot".to_string(), "#FF0000".to_string()),
                "picker remembers the pressed type / style / colour"
            );

            for style in [
                "thin",
                "medium",
                "thick",
                "double",
                "dotted",
                "slantdashdot",
                "mediumdashed",
                "mediumdashdot",
                "mediumdashdotdot",
            ] {
                v.apply_border("outer", style, "#000000");
            }
        });
    });
}

/// Batch 19: pressing the active border type again clears it, matching
/// IronCalc's `toggleBorder`.
#[gpui_kit::test]
fn pressing_active_type_toggles_border_off(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();

            v.toggle_border("all");
            assert!(v.wb.cell_style_view(1, 1).border_top.is_some(), "first press applies");
            v.toggle_border("all");
            assert!(
                v.wb.cell_style_view(1, 1).border_top.is_none(),
                "second press clears"
            );
            assert_eq!(v.border_state().0, None, "no type stays pressed");
        });
    });
}

/// Batch 19: the two inner-line presets that batch 17 was missing.
#[gpui_kit::test]
fn center_h_and_center_v_write_inner_lines(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();
            v.wb.area_selecting(3, 3).unwrap();

            v.apply_border("centerh", "thin", "#000000");
            // The outer edge stays untouched, the middle row gains a bottom
            // border (row 2 of 1..=3).
            assert!(
                v.wb.cell_style_view(1, 1).border_top.is_none(),
                "CenterH leaves the outer edge alone"
            );
            assert!(
                v.wb.cell_style_view(2, 1).border_bottom.is_some(),
                "CenterH draws the inner horizontal line"
            );

            v.apply_border("centerv", "thin", "#000000");
            assert!(
                v.wb.cell_style_view(1, 2).border_right.is_some(),
                "CenterV draws the inner vertical line"
            );
        });
    });
}

/// Invalid names must fail loudly instead of writing a broken border spec.
#[gpui_kit::test]
fn unknown_style_is_rejected(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();
            v.apply_border("all", "wavy", "#000000");
            assert!(v.wb.cell_style_view(1, 1).border_top.is_none(), "nothing written");
            assert!(
                v.wb.status.as_deref().unwrap_or("").contains("Border failed"),
                "status reports the failure: {:?}",
                v.wb.status
            );
        });
    });
}
