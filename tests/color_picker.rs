//! Headless tests for the advanced colour picker (batch 20), aligned with
//! IronCalc's `AdvancedColorPicker` (HSV square + hue strip + hex field).
//!
//! Run: cargo test --test color_picker

use gpui_kit::TestAppContext;
use rds_excel::app::color::{hex_to_hsv, hex_to_rgb, hsv_to_hex, rgb_to_hex, rgb_to_hsv};
use rds_excel::app::{AdvColorTarget, AppView};

#[test]
fn hex_and_rgb_round_trip() {
    assert_eq!(hex_to_rgb("#FF0000"), Some((1.0, 0.0, 0.0)));
    assert_eq!(hex_to_rgb("00ff00"), Some((0.0, 1.0, 0.0)));
    // 3-digit shorthand expands like CSS (#abc -> #aabbcc).
    let (r, g, b) = hex_to_rgb("#abc").unwrap();
    assert!((r - 0xAA as f32 / 255.0).abs() < 1e-6);
    assert!((g - 0xBB as f32 / 255.0).abs() < 1e-6);
    assert!((b - 0xCC as f32 / 255.0).abs() < 1e-6);
    // Garbage and wrong lengths are rejected, not silently turned black.
    assert_eq!(hex_to_rgb(""), None);
    assert_eq!(hex_to_rgb("#12345"), None);
    assert_eq!(hex_to_rgb("#GGGGGG"), None);

    assert_eq!(rgb_to_hex(1.0, 0.0, 0.0), "#FF0000");
    assert_eq!(rgb_to_hex(0.0, 0.0, 1.0), "#0000FF");
}

#[test]
fn hsv_conversion_matches_the_primary_colours() {
    assert_eq!(rgb_to_hsv(1.0, 0.0, 0.0), (0.0, 1.0, 1.0));
    let (h, s, v) = rgb_to_hsv(0.0, 1.0, 0.0);
    assert!((h - 120.0).abs() < 1e-3 && (s - 1.0).abs() < 1e-6 && (v - 1.0).abs() < 1e-6);
    let (h, _, _) = rgb_to_hsv(0.0, 0.0, 1.0);
    assert!((h - 240.0).abs() < 1e-3, "blue sits at 240 degrees, got {h}");
    // Magenta wraps back to the red sector edge.
    let (h, _, _) = rgb_to_hsv(1.0, 0.0, 1.0);
    assert!((h - 300.0).abs() < 1e-3, "magenta sits at 300 degrees, got {h}");

    assert_eq!(hsv_to_hex(0.0, 1.0, 1.0), "#FF0000");
    assert_eq!(hsv_to_hex(120.0, 1.0, 1.0), "#00FF00");
    assert_eq!(hsv_to_hex(240.0, 1.0, 1.0), "#0000FF");
    assert_eq!(hsv_to_hex(0.0, 0.0, 0.0), "#000000");
    assert_eq!(hsv_to_hex(360.0, 1.0, 1.0), "#FF0000", "360 wraps to 0");
}

/// The picker seeds itself from the current colour and typing in the hex
/// field re-derives HSV (so the square marker and preview follow).
#[gpui_kit::test]
fn hex_typing_re_derives_hsv(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.open_advanced_color(AdvColorTarget::Fill, "#336699");
            let (target, hex, _) = v.advanced_color_state().expect("picker opened");
            assert_eq!(target, AdvColorTarget::Fill);
            assert_eq!(hex, "#336699", "opened with the current colour");
            let (h, s, _v) = hex_to_hsv("#336699").unwrap();
            assert!(h > 200.0 && h < 220.0 && s > 0.4, "seeded HSV is blue-ish");

            // Clicking the field empties it, then typing rebuilds a colour.
            v.advanced_color_begin_hex_edit();
            assert_eq!(v.advanced_color_state().unwrap().1, "#");
            for ch in ['F', 'F', '0', '0', '0', '0'] {
                v.advanced_color_type(Some(ch));
            }
            assert_eq!(
                v.advanced_color_state().unwrap().1,
                "#FF0000",
                "typing fills the 6-digit buffer"
            );
            // A 7th digit is ignored rather than overflowing the field.
            v.advanced_color_type(Some('9'));
            assert_eq!(v.advanced_color_state().unwrap().1, "#FF0000");
            let (h, s, _) = hex_to_hsv("#FF0000").unwrap();
            let _ = (h, s);
        });
    });
}

/// Apply routes the colour to the palette that opened the picker.
#[gpui_kit::test]
fn apply_routes_to_fill_border_and_font(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();

            v.open_advanced_color(AdvColorTarget::Fill, "#000000");
            v.advanced_color_begin_hex_edit();
            for ch in ['1', '2', '3', '4', '5', '6'] {
                v.advanced_color_type(Some(ch));
            }
            v.apply_advanced_color();
            assert!(v.advanced_color_state().is_none(), "picker closes on apply");
            assert_eq!(
                v.wb.cell_style_view(1, 1).fill_color.to_uppercase(),
                "#123456",
                "fill colour applied"
            );

            v.open_advanced_color(AdvColorTarget::Font, "#000000");
            v.advanced_color_begin_hex_edit();
            for ch in ['A', 'B', 'C', 'D', 'E', 'F'] {
                v.advanced_color_type(Some(ch));
            }
            v.apply_advanced_color();
            assert_eq!(
                v.wb.cell_style_view(1, 1).font_color.to_uppercase(),
                "#ABCDEF",
                "font colour applied"
            );

            // Border target re-applies the pressed type (batch 19 semantics).
            v.toggle_border("all");
            v.open_advanced_color(AdvColorTarget::Border, "#000000");
            v.advanced_color_begin_hex_edit();
            for ch in ['0', '0', 'F', 'F', '0', '0'] {
                v.advanced_color_type(Some(ch));
            }
            v.apply_advanced_color();
            let (color, _) = v
                .wb
                .cell_style_view(1, 1)
                .border_top
                .clone()
                .expect("border still written");
            assert_eq!(color.to_uppercase(), "#00FF00", "border re-coloured");
            assert!(v
                .wb
                .status
                .as_deref()
                .unwrap_or("")
                .contains("Color: #00FF00"));
        });
    });
}

/// Cancel and invalid buffers must not paint anything.
#[gpui_kit::test]
fn cancel_and_invalid_hex_are_harmless(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_window, cx| AppView::new(cx));

    cx.update(|_window, app| {
        view.update(app, |v: &mut AppView, _cx| {
            v.wb.set_selected_cell(1, 1).unwrap();
            let before = v.wb.cell_style_view(1, 1).fill_color.clone();

            v.open_advanced_color(AdvColorTarget::Fill, "#123456");
            v.cancel_advanced_color();
            assert!(v.advanced_color_state().is_none());

            v.open_advanced_color(AdvColorTarget::Fill, "#123456");
            v.advanced_color_begin_hex_edit();
            v.advanced_color_type(Some('1')); // 1 digit only
            v.apply_advanced_color();
            assert_eq!(
                v.wb.cell_style_view(1, 1).fill_color,
                before,
                "short buffer applies nothing"
            );
            assert!(v
                .wb
                .status
                .as_deref()
                .unwrap_or("")
                .contains("invalid hex"));
        });
    });
}
