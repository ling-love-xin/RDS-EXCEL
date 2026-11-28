//! Headless UI integration tests for the batch-16 named-style drawer.
//!
//! Drives the same methods the drawer's buttons call, so the create / rename /
//! delete flow is regression-tested without a visible window.
//!
//! Run: cargo test --test named_style_ui

use gpui_kit::TestAppContext;
use rds_excel::app::AppView;

#[gpui_kit::test]
fn style_panel_creates_renames_and_deletes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();
            v.wb.set_input(1, 1, "x").unwrap();
            v.wb.set_selection_style("font.b", "true").unwrap();
            v.wb.set_selection_style("fill.color", "#FFC000").unwrap();

            // "＋ New from selection" -> name box
            v.open_style_panel();
            assert!(v.style_panel_open(), "name box opens");

            v.set_style_panel_name("MyStyle");
            v.commit_style_name();
            assert!(!v.style_panel_open(), "box closes after create");
            assert!(
                v.wb.named_styles().iter().any(|n| n == "MyStyle"),
                "style created from the selected cell"
            );

            // ✎ rename
            v.rename_style_panel("MyStyle");
            assert_eq!(v.style_panel_name().as_deref(), Some("MyStyle"), "pre-filled");
            v.set_style_panel_name("MyStyle2");
            v.commit_style_name();
            assert!(v.wb.named_styles().iter().any(|n| n == "MyStyle2"), "renamed");
            assert!(!v.wb.named_styles().iter().any(|n| n == "MyStyle"), "old name gone");

            // ✕ delete
            v.delete_style("MyStyle2");
            assert!(!v.wb.named_styles().iter().any(|n| n == "MyStyle2"), "deleted");
        });
    });
}

#[gpui_kit::test]
fn blank_style_name_is_rejected(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            // The workbook ships with a default "normal" style, so compare counts.
            let before = v.wb.named_styles().len();
            v.open_style_panel();
            v.set_style_panel_name("   ");
            v.commit_style_name();
            assert_eq!(
                v.wb.named_styles().len(),
                before,
                "a blank name must not create a style"
            );
            assert!(v.style_panel_open(), "box stays open so the user can retry");
        });
    });
}

#[gpui_kit::test]
fn builtin_style_can_be_applied(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            let builtins = v.wb.builtin_named_styles();
            let good = builtins
                .iter()
                .find(|n| n.eq_ignore_ascii_case("Good"))
                .cloned()
                .expect("built-in 'Good' is offered");
            v.wb.set_selected_cell(1, 1).unwrap();
            v.wb.set_input(1, 1, "80").unwrap();
            v.apply_named_style(&good);
            let style = v.wb.cell_style_view(1, 1);
            assert!(
                style.fill_color.to_ascii_uppercase().contains("C6EFCE")
                    || style.font_color.to_ascii_uppercase().contains("006100"),
                "Good style applied (got fill {:?} font {:?})",
                style.fill_color,
                style.font_color
            );
        });
    });
}
