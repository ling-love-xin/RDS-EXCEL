//! Constants and free helpers of the workbook view (split from app.rs).
//! UI state structs/enums live in `crate::app` (the module root) so
//! submodules can access their fields directly.
use super::*;
use gpui_kit::*;


// ---------------------------------------------------------------------------
// Layout constants
// ---------------------------------------------------------------------------

pub const ROW_HEADER_W: f32 = 46.0;
pub const COL_HEADER_H: f32 = 24.0;
/// Workbook sidebar width (fixed, left of the grid area).
pub const SIDEBAR_W: f32 = 232.0;
pub const MENU_H: f32 = 28.0;
pub const TOOLBAR_H: f32 = 40.0;
pub const FORMULA_H: f32 = 32.0;
pub(super) const TABS_H: f32 = 30.0;
pub(super) const STATUS_H: f32 = 24.0;
/// Window-coordinate offset of the grid area top (menu + toolbar + formula).
pub const GRID_TOP: f32 = MENU_H + TOOLBAR_H + FORMULA_H;
/// Right drawer width limits (IronCalc: 300-500px, resizable).
pub(super) const DRAWER_MIN: f64 = 300.0;
pub(super) const DRAWER_MAX: f64 = 500.0;
pub(super) const DRAWER_DEFAULT: f64 = 360.0;

// ---------------------------------------------------------------------------
// Drag auto-scroll (VisiGrid views/drag_autoscroll.rs port, batch 9)
// ---------------------------------------------------------------------------

/// Pixels past an edge that add one more row/column per mouse-move step.
pub(super) const AUTOSCROLL_ACCEL_PX: f32 = 24.0;
pub(super) const AUTOSCROLL_MAX_ROWS: i32 = 20;
pub(super) const AUTOSCROLL_MAX_COLS: i32 = 5;

/// Rows or columns to move per step for a pointer `over` pixels past an edge
/// (negative = before the start edge). Zero when inside.
pub(super) fn autoscroll_step_for(over: f32, max: i32) -> i32 {
    if over == 0.0 {
        return 0;
    }
    let n = (1 + (over.abs() / AUTOSCROLL_ACCEL_PX) as i32).min(max);
    if over > 0.0 {
        n
    } else {
        -n
    }
}

/// How far `pos` lies outside `[start, start + len)`: negative before it,
/// positive past it, zero inside.
pub(super) fn autoscroll_overshoot(pos: f32, start: f32, len: f32) -> f32 {
    if pos < start {
        pos - start
    } else if pos > start + len {
        pos - (start + len)
    } else {
        0.0
    }
}

/// The (rows, cols) scroll step for a pointer, given the grid body's origin
/// and size in window coordinates.
pub(super) fn autoscroll_step(pointer: (f32, f32), origin: (f32, f32), size: (f32, f32)) -> (i32, i32) {
    (
        autoscroll_step_for(autoscroll_overshoot(pointer.1, origin.1, size.1), AUTOSCROLL_MAX_ROWS),
        autoscroll_step_for(autoscroll_overshoot(pointer.0, origin.0, size.0), AUTOSCROLL_MAX_COLS),
    )
}

// ---------------------------------------------------------------------------
// Palette (Excel-like light theme)
// ---------------------------------------------------------------------------

pub(super) const C_MENU_BG: Hsla = hsla(0., 0., 0.97, 1.);
pub(super) const C_HEADER_BG: Hsla = hsla(0., 0., 0.945, 1.);
pub(super) const C_CELL_BG: Hsla = hsla(0., 0., 1., 1.);
pub(super) const C_GRID_LINE: Hsla = hsla(0., 0., 0.87, 1.);
pub(super) const C_SELECT_BG: Hsla = hsla(216., 0.8, 0.93, 1.);
pub(super) const C_SELECT_BORDER: Hsla = hsla(216., 0.75, 0.5, 1.);
pub(super) const C_FILL_HANDLE: Hsla = hsla(216., 0.75, 0.42, 1.);
pub(super) const C_TEXT: Hsla = hsla(0., 0., 0.1, 1.);
pub(super) const C_MUTED: Hsla = hsla(0., 0., 0.42, 1.);
pub(super) const C_BORDER: Hsla = hsla(0., 0., 0.83, 1.);
pub(super) const C_PANEL_BG: Hsla = hsla(0., 0., 1., 1.);
pub(super) const C_HOVER_BG: Hsla = hsla(0., 0., 0.92, 1.);
pub(super) const C_WHITE: Hsla = hsla(0., 0., 1., 1.);

/// Increase/decrease the number of decimal places in an Excel number-format
/// string (e.g. `"0.00%"` -> `"0.0%"` when decreasing). Formats without a
/// decimal point gain `".0"` when increasing and stay unchanged otherwise.
pub(super) fn adjust_decimal_places(fmt: &str, delta: i32) -> String {
    if let Some(dot) = fmt.find('.') {
        let after = &fmt[dot + 1..];
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let rest = &after[digits.len()..];
        let mut n = digits.len() as i32 + delta;
        n = n.max(0);
        format!("{}{}{}", &fmt[..=dot], "0".repeat(n as usize), rest)
    } else if delta > 0 {
        format!("{fmt}.0")
    } else {
        fmt.to_string()
    }
}

/// Parse "#RRGGBB" into an `Hsla` (hue as a 0..1 fraction, gpui convention).
pub(super) fn color_hex_to_style(s: &str) -> Option<Hsla> {    if s.len() == 7 && s.starts_with('#') {        let v = u32::from_str_radix(&s[1..], 16).ok()?;
        let r = ((v >> 16) & 0xff) as f32 / 255.0;
        let g = ((v >> 8) & 0xff) as f32 / 255.0;
        let b = (v & 0xff) as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        if d == 0.0 {
            return Some(hsla(0., 0., l, 1.));
        }
        let s2 = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let h = if max == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        // gpui's `hsla()` clamps the hue to 0..1 (it is a fraction of a turn,
        // not degrees), so pass `h / 6.0` where `h` is the classic 0..6 sector
        // index. Passing degrees clamped every saturated colour to red.
        Some(hsla(h / 6.0, s2, l, 1.))
    } else {
        None
    }
}

// ---- batch 11: local date/time helpers (Ctrl+; / Ctrl+Shift+;, UTC+8) ----

/// Best-effort parse of a simple range reference ("A1", "$A$1:$B$5",
/// "Sheet1!A1:B2") into (r1, c1, r2, c2). Falls back to (1,1,1,1).
pub(super) fn parse_simple_range(s: &str) -> (i32, i32, i32, i32) {
    let body = s.trim().trim_start_matches('=');
    let body = body.rsplit('!').next().unwrap_or(body);
    let body = body.replace('$', "");
    let (a, b) = match body.split_once(':') {
        Some((a, b)) => (a, b),
        None => (body.as_str(), body.as_str()),
    };
    let cell = |t: &str| -> (i32, i32) {
        let mut col = 0i32;
        let mut row = 0i32;
        for ch in t.trim().chars() {
            if ch.is_ascii_alphabetic() {
                col = col * 26 + (ch.to_ascii_uppercase() as i32 - 'A' as i32 + 1);
            } else if ch.is_ascii_digit() {
                row = row * 10 + (ch as i32 - '0' as i32);
            }
        }
        (row.max(1), col.max(1))
    };
    let (r1, c1) = cell(a);
    let (r2, c2) = cell(b);
    (r1, c1, r2.max(r1), c2.max(c1))
}

// ---- batch 11: local date/time helpers (Ctrl+; / Ctrl+Shift+;, UTC+8) ----

/// Today's date as (year, month, day) in UTC+8 (local machine).
pub(super) fn today_local() -> (i64, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    civil_from_days((secs + 8 * 3600).div_euclid(86400))
}

/// Current local time as (hour, minute, second) in UTC+8.
pub(super) fn now_local() -> (i64, i64, i64) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let rem = (secs + 8 * 3600).rem_euclid(86400);
    (rem / 3600, (rem % 3600) / 60, rem % 60)
}

/// Days-since-epoch -> (year, month, day); civil calendar (Hinnant algorithm).
pub(super) fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

// ---------------------------------------------------------------------------
// Batch 6: formula syntax highlighting
// ---------------------------------------------------------------------------

pub(super) const FN_COLOR: Hsla = hsla(220., 0.9, 0.5, 1.);
pub(super) const STR_COLOR: Hsla = hsla(8., 0.85, 0.5, 1.);
pub(super) const NUM_COLOR: Hsla = hsla(140., 0.6, 0.42, 1.);
pub(super) const REF_COLOR: Hsla = hsla(230., 0.6, 0.45, 1.);
pub(super) const OP_COLOR: Hsla = hsla(0., 0., 0.45, 1.);

/// Split a formula into (segment, color) runs for syntax highlighting.
/// Non-formula text renders as a single default run.
pub(super) fn highlight_runs(text: &str) -> Vec<(String, Hsla)> {
    if !text.starts_with('=') {
        return vec![(text.to_string(), C_TEXT)];
    }
    let mut runs: Vec<(String, Hsla)> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        let c = chars[i];
        let color;
        if c == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
            color = STR_COLOR;
        } else if c.is_ascii_digit() {
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            color = NUM_COLOR;
        } else if c.is_alphabetic() || c == '_' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let letters: String = chars[start..i].iter().collect();
            let is_ref = letters.chars().all(|x| x.is_alphabetic());
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            let is_fn = j < chars.len() && chars[j] == '(';
            color = if is_fn {
                FN_COLOR
            } else if is_ref {
                REF_COLOR
            } else {
                C_TEXT
            };
        } else {
            i += 1;
            color = OP_COLOR;
        }
        let seg: String = chars[start..i].iter().collect();
        if !seg.is_empty() {
            runs.push((seg, color));
        }
    }
    runs
}

/// Render highlighted formula segments as a single-line flex row.
pub(super) fn render_highlighted(text: &str) -> impl IntoElement {
    let runs = highlight_runs(text);
    let mut row = div().flex().flex_row().overflow_hidden();
    for (seg, color) in runs {
        row = row.child(div().flex_none().child(seg).text_color(color));
    }
    row
}

/// Tab color palette used by the sheet context menu (Excel-like).
pub(super) const TAB_COLORS: &[&str] = &[
    "#FF0000", "#FF7F00", "#FFFF00", "#00FF00", "#00FFFF", "#0000FF", "#FF00FF", "#7F7F7F",
];

/// Swatch palette for font/fill color panels (Excel-like 32 colors).
pub(super) const STYLE_COLORS: &[&str] = &[
    "#000000", "#FFFFFF", "#FF0000", "#00FF00", "#0000FF", "#FFFF00", "#FF00FF", "#00FFFF",
    "#800000", "#808000", "#008000", "#008080", "#000080", "#800080", "#808080", "#C0C0C0",
    "#FFC000", "#FF9900", "#FF6600", "#FF3300", "#CC3300", "#993300", "#660000", "#7F7F7F",
    "#DDEBF7", "#BDD7EE", "#C6E0B4", "#A9D08E", "#FCE4D6", "#F8CBAD", "#FFF2CC", "#FFE699",
];

/// Number format codes offered in the Format menu.
pub(super) const NUM_FMTS: &[(&str, &str)] = &[
    ("General", "general"),
    ("0", "0"),
    ("0.00", "0.00"),
    ("#,##0", "#,##0"),
    ("#,##0.00", "#,##0.00"),
    ("0%", "0%"),
    ("0.00%", "0.00%"),
    ("$#,##0.00", "$#,##0.00"),
    ("0.0E+00", "0.0E+00"),
    ("yyyy-mm-dd", "yyyy-mm-dd"),
    ("yyyy/mm/dd", "yyyy/mm/dd"),
    ("hh:mm", "hh:mm"),
    ("hh:mm:ss", "hh:mm:ss"),
    ("Text", "@"),
];

/// A compact color swatch row used by the CF dialog (fill/font pickers).
pub(super) fn render_color_strip(
    panel: &Option<CfPanel>,
    is_fill: bool,
    view: Entity<AppView>,
) -> impl IntoElement {
    let mut row = div().flex().flex_row().gap_0p5();
    let selected = if is_fill {
        panel.as_ref().and_then(|p| p.fill_idx)
    } else {
        panel.as_ref().and_then(|p| p.font_idx)
    };
    let none_bg = if selected.is_none() { C_SELECT_BG } else { C_WHITE };
    let v_none = view.clone();
    row = row.child(
        div()
            .size(px(14.))
            .rounded_sm()
            .border_1()
            .border_color(if selected.is_none() {
                C_SELECT_BORDER
            } else {
                C_BORDER
            })
            .bg(none_bg)
            .child("∅")
            .text_size(px(9.))
            .text_color(C_MUTED)
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v_none.update(cx, |app, cx| {
                    app.view_handle = Some(v_none.clone());
                    if let Some(p) = &mut app.cf_panel {
                        if is_fill {
                            p.fill_idx = None;
                        } else {
                            p.font_idx = None;
                        }
                    }
                    cx.notify();
                });
                let _ = window;
            }),
    );
    for (i, hex) in STYLE_COLORS.iter().enumerate() {
        let v = view.clone();
        let on = selected == Some(i);
        row = row.child(
            div()
                .size(px(14.))
                .rounded_sm()
                .border_1()
                .border_color(if on { C_SELECT_BORDER } else { C_BORDER })
                .bg(color_hex_to_style(hex).unwrap_or(C_CELL_BG))
                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        if let Some(p) = &mut app.cf_panel {
                            if is_fill {
                                p.fill_idx = Some(i);
                            } else {
                                p.font_idx = Some(i);
                            }
                        }
                        cx.notify();
                    });
                    let _ = window;
                }),
        );
    }
    row
}

