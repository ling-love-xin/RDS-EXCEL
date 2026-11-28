//! Batch 20 — advanced colour picker, aligned with IronCalc's
//! `AdvancedColorPicker` (`webapp/IronCalc/src/components/AdvancedColorPicker.tsx`).
//!
//! IronCalc wraps `react-colorful`'s `HexColorPicker` (saturation/value square
//! plus a hue strip) in a popover with a hex field, a preview swatch and
//! Cancel / Apply buttons; the popover is opened from the small "custom colour"
//! entry of every palette. RDS reproduces the same controls with plain GPUI:
//!
//! * the SV square is the pure hue filled with two overlaid linear gradients
//!   (white → transparent horizontally, transparent → black vertically);
//! * the hue strip is six 2-stop gradient cells (0 / 60 / … / 360);
//! * the hex field accepts typing and re-derives HSV as soon as it parses.
//!
//! Everything is laid out at fixed offsets inside the popover so the mouse
//! handlers can turn window coordinates back into `s` / `v` / `h`.

use super::*;

use gpui_kit::*;

/// Popover width; height is fixed too (offsets below are absolute).
pub(super) const ADV_W: f32 = 208.0;
pub(super) const ADV_H: f32 = 244.0;

const PAD: f32 = 12.0;
/// Saturation/value square.
const SQ_Y: f32 = 30.0;
const SQ_W: f32 = ADV_W - PAD * 2.0;
const SQ_H: f32 = 110.0;
/// Hue strip.
const HUE_Y: f32 = SQ_Y + SQ_H + 8.0;
const HUE_H: f32 = 12.0;
/// Hex row (field + swatch).
const HEX_Y: f32 = HUE_Y + HUE_H + 10.0;
const HEX_H: f32 = 26.0;
/// Cancel / Apply buttons.
const BTN_Y: f32 = HEX_Y + HEX_H + 10.0;

// ---------------------------------------------------------------------------
// Pure colour conversions (unit-tested from `tests/color_picker.rs`)
// ---------------------------------------------------------------------------

/// Parses `#RGB`, `#RRGGBB` (hash optional) into 0..1 components.
pub fn hex_to_rgb(hex: &str) -> Option<(f32, f32, f32)> {
    let t = hex.trim().trim_start_matches('#');
    if !t.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = match t.len() {
        3 => {
            let mut s = String::with_capacity(6);
            for c in t.chars() {
                s.push(c);
                s.push(c);
            }
            u32::from_str_radix(&s, 16).ok()?
        }
        6 => u32::from_str_radix(t, 16).ok()?,
        _ => return None,
    };
    Some((
        ((v >> 16) & 0xff) as f32 / 255.0,
        ((v >> 8) & 0xff) as f32 / 255.0,
        (v & 0xff) as f32 / 255.0,
    ))
}

/// Formats 0..1 components as `#RRGGBB` (upper case, clamped).
pub fn rgb_to_hex(r: f32, g: f32, b: f32) -> String {
    let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!("#{:02X}{:02X}{:02X}", c(r), c(g), c(b))
}

/// RGB → HSV. Hue in degrees (`0..360`), saturation / value in `0..1`.
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let v = max;
    let s = if max <= 0.0 { 0.0 } else { d / max };
    let h = if d <= 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h.rem_euclid(360.0), s, v)
}

/// HSV → RGB (hue in degrees, wraps).
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r + m, g + m, b + m)
}

pub fn hex_to_hsv(hex: &str) -> Option<(f32, f32, f32)> {
    hex_to_rgb(hex).map(|(r, g, b)| rgb_to_hsv(r, g, b))
}

pub fn hsv_to_hex(h: f32, s: f32, v: f32) -> String {
    let (r, g, b) = hsv_to_rgb(h, s, v);
    rgb_to_hex(r, g, b)
}

/// `RRGGBB` (no hash, upper case) when the input parses, else `None`.
pub fn normalize_hex_no_hash(input: &str) -> Option<String> {
    hex_to_rgb(input).map(|(r, g, b)| rgb_to_hex(r, g, b)[1..].to_string())
}

/// Hue colour used by the SV square background and the hue strip.
fn hue_hsla(h_deg: f32) -> Hsla {
    hsla(h_deg.rem_euclid(360.0) / 360.0, 1., 0.5, 1.)
}

impl AppView {
    /// Opens the advanced picker for `target`, seeded with `current`.
    pub fn open_advanced_color(&mut self, target: AdvColorTarget, current: &str) {
        let (h, s, v) = hex_to_hsv(current).unwrap_or((0.0, 0.0, 0.0));
        let hex = &hsv_to_hex(h, s, v)[1..];
        self.adv_color = Some(AdvColorState {
            target,
            h,
            s,
            v,
            hex: hex.to_string(),
            hex_focus: false,
        });
        self.adv_dragging = false;
    }

    /// Current HSV of the open picker (test/automation accessor).
    pub fn advanced_color_state(&self) -> Option<(AdvColorTarget, String, bool)> {
        self.adv_color
            .as_ref()
            .map(|a| (a.target, format!("#{}", a.hex), a.hex_focus))
    }

    /// Focuses the hex field. Like selecting the text, the first click empties
    /// the buffer so typing starts a fresh colour (IronCalc's field shows the
    /// current value and the user overwrites it).
    pub fn advanced_color_begin_hex_edit(&mut self) {
        if let Some(a) = &mut self.adv_color {
            if !a.hex_focus {
                a.hex_focus = true;
                a.hex.clear();
            }
        }
    }

    /// Hex buffer typed into the field; `None` leaves the picker untouched.
    pub fn advanced_color_type(&mut self, ch: Option<char>) {
        let Some(a) = &mut self.adv_color else { return };
        match ch {
            None => {
                a.hex.pop();
            }
            Some(c) if c.is_ascii_hexdigit() && a.hex.len() < 6 => {
                a.hex.push(c.to_ascii_uppercase());
            }
            Some(_) => return,
        }
        // Re-derive HSV whenever the buffer becomes a full colour so the swatch
        // and the square marker follow the typing (IronCalc's HexColorInput).
        if let Some((h, s, v)) = hex_to_hsv(&a.hex) {
            a.h = h;
            a.s = s;
            a.v = v;
        }
    }

    /// Commit the picker: applies the colour to the palette's target and closes
    /// it (IronCalc `Apply`).
    pub fn apply_advanced_color(&mut self) {
        let Some(a) = self.adv_color.take() else { return };
        self.adv_dragging = false;
        // A short or garbage buffer must not silently paint black.
        let Some(hex) = normalize_hex_no_hash(&a.hex) else {
            self.wb.status = Some("Color: invalid hex".to_string());
            return;
        };
        let hex = format!("#{hex}");
        match a.target {
            AdvColorTarget::Font => self.set_font_color(&hex),
            AdvColorTarget::Fill => self.set_fill_color(&hex),
            AdvColorTarget::Border => self.set_border_color(&hex),
        }
        self.wb.status = Some(format!("Color: {hex}"));
    }

    pub fn cancel_advanced_color(&mut self) {
        self.adv_color = None;
        self.adv_dragging = false;
    }

    /// Advanced-colour popover (only when a palette's custom entry was used).
    pub(super) fn render_advanced_color(
        &self,
        window: &mut Window,
        view: Entity<AppView>,
    ) -> impl IntoElement {
        let Some(state) = self.adv_color.as_ref() else {
            return div();
        };
        let win_w: f32 = window.fully_visible_bounds().size.width.into();
        // Anchored below the palette that opened it, clamped to the window.
        let left = (self.menu_anchor_x + 224.0)
            .min(win_w - ADV_W - 8.0)
            .max(8.0);
        let top = MENU_H + TOOLBAR_H;

        let hsb = (state.h, state.s, state.v);
        let swatch = hsv_to_hex(hsb.0, hsb.1, hsb.2);
        let swatch_style = color_hex_to_style(&swatch).unwrap_or_else(|| hsla(0., 0., 0., 1.));

        let mut panel = div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(ADV_W))
            .h(px(ADV_H))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .shadow_md();

        // Title.
        panel = panel.child(
            div()
                .absolute()
                .left(px(PAD))
                .top(px(8.0))
                .text_size(px(12.))
                .text_color(C_MUTED)
                .child("Color"),
        );

        // --- saturation / value square -----------------------------------
        let sq_left = left + PAD;
        let sq_top = top + SQ_Y;
        let mut square = div()
            .absolute()
            .left(px(PAD))
            .top(px(SQ_Y))
            .w(px(SQ_W))
            .h(px(SQ_H))
            .rounded_sm()
            .overflow_hidden()
            .bg(hue_hsla(state.h))
            // White → transparent left to right.
            .child(
                div().absolute().inset_0().bg(linear_gradient(
                    90.,
                    linear_color_stop(hsla(0., 0., 1., 1.), 0.),
                    linear_color_stop(hsla(0., 0., 1., 0.), 1.),
                )),
            )
            // Transparent → black top to bottom.
            .child(
                div().absolute().inset_0().bg(linear_gradient(
                    180.,
                    linear_color_stop(hsla(0., 0., 0., 0.), 0.),
                    linear_color_stop(hsla(0., 0., 0., 1.), 1.),
                )),
            );

        // Marker at (s, 1 - v).
        let mx = PAD + state.s.clamp(0., 1.) * SQ_W - 4.0;
        let my = SQ_Y + (1.0 - state.v.clamp(0., 1.)) * SQ_H - 4.0;
        square = square.child(
            div()
                .absolute()
                .left(px(mx))
                .top(px(my))
                .size(px(8.0))
                .rounded_full()
                .bg(swatch_style)
                .border_1()
                .border_color(C_WHITE),
        );

        let v_sq = view.clone();
        square = square.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
            let x = f32::from(ev.position.x);
            let y = f32::from(ev.position.y);
            v_sq.update(cx, |app, cx| {
                app.view_handle = Some(v_sq.clone());
                app.adv_dragging = true;
                app.adv_set_sv(x, y, sq_left, sq_top);
                app.drop_hit = true;
                cx.notify();
            });
            let _ = window;
        });
        let v_sq_move = view.clone();
        square = square.on_mouse_move(move |ev, window, cx| {
            let x = f32::from(ev.position.x);
            let y = f32::from(ev.position.y);
            v_sq_move.update(cx, |app, cx| {
                if app.adv_dragging {
                    app.adv_set_sv(x, y, sq_left, sq_top);
                    cx.notify();
                }
            });
            let _ = window;
        });
        panel = panel.child(square);

        // --- hue strip ----------------------------------------------------
        let hue_left = left + PAD;
        let hue_top = top + HUE_Y;
        let segment = SQ_W / 6.0;
        let mut strip = div()
            .absolute()
            .left(px(PAD))
            .top(px(HUE_Y))
            .w(px(SQ_W))
            .h(px(HUE_H))
            .rounded_sm()
            .overflow_hidden();
        for i in 0..6 {
            let a = (i as f32) * 60.0;
            strip = strip.child(
                div()
                    .absolute()
                    .left(px(i as f32 * segment))
                    .top(px(0.0))
                    .w(px(segment + 0.5))
                    .h(px(HUE_H))
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(hue_hsla(a), 0.),
                        linear_color_stop(hue_hsla(a + 60.0), 1.),
                    )),
            );
        }
        // Hue caret.
        let hx = PAD + (state.h / 360.0) * SQ_W - 1.0;
        strip = strip.child(
            div()
                .absolute()
                .left(px(hx))
                .top(px(-1.0))
                .w(px(3.0))
                .h(px(HUE_H + 2.0))
                .bg(C_TEXT)
                .rounded_sm(),
        );
        let v_hue = view.clone();
        strip = strip.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
            let x = f32::from(ev.position.x);
            v_hue.update(cx, |app, cx| {
                app.view_handle = Some(v_hue.clone());
                app.adv_set_hue(x, hue_left, hue_top);
                app.drop_hit = true;
                cx.notify();
            });
            let _ = window;
        });
        panel = panel.child(strip);

        // --- hex field + preview swatch ----------------------------------
        // The official popover keeps a single field plus a swatch; the swatch
        // already shows the value, so no hex caption is repeated beside it.
        let focused = state.hex_focus;
        let mut field = div()
            .absolute()
            .left(px(PAD))
            .top(px(HEX_Y))
            .w(px(158.0))
            .h(px(HEX_H))
            .flex()
            .items_center()
            .px_1p5()
            .bg(C_WHITE)
            .border_1()
            .border_color(if focused { C_SELECT_BORDER } else { C_BORDER })
            .rounded_sm()
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(C_MUTED)
                    .child("#"),
            )
            .child(
                div()
                    .ml_0p5()
                    .text_size(px(13.))
                    .text_color(C_TEXT)
                    .child(SharedString::from(state.hex.clone())),
            );
        if focused {
            field = field.child(
                div()
                    .w(px(1.0))
                    .h(px(14.0))
                    .bg(C_TEXT),
            );
        }
        let v_focus = view.clone();
        field = field.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
            v_focus.update(cx, |app, cx| {
                app.view_handle = Some(v_focus.clone());
                app.advanced_color_begin_hex_edit();
                app.drop_hit = true;
                cx.notify();
            });
            let _ = window;
        });
        panel = panel.child(field);

        panel = panel.child(
            div()
                .absolute()
                .left(px(PAD + 166.0))
                .top(px(HEX_Y))
                .size(px(HEX_H))
                .rounded_sm()
                .bg(swatch_style)
                .border_1()
                .border_color(C_BORDER),
        );

        // --- buttons -----------------------------------------------------
        let v_cancel = view.clone();
        let cancel_btn = div()
            .absolute()
            .left(px(PAD))
            .top(px(BTN_Y))
            .w(px(86.0))
            .h(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(C_HOVER_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_sm()
            .text_size(px(12.))
            .text_color(C_TEXT)
            .hover(|s| s.bg(C_HOVER_BG))
            .child("Cancel")
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v_cancel.update(cx, |app, cx| {
                    app.view_handle = Some(v_cancel.clone());
                    app.cancel_advanced_color();
                    app.drop_hit = true;
                    cx.notify();
                });
                let _ = window;
            });
        panel = panel.child(cancel_btn);

        let v_apply = view.clone();
        let apply_btn = div()
            .absolute()
            .left(px(ADV_W - PAD - 86.0))
            .top(px(BTN_Y))
            .w(px(86.0))
            .h(px(26.0))
            .flex()
            .items_center()
            .justify_center()
            .bg(C_SELECT_BG)
            .border_1()
            .border_color(C_SELECT_BORDER)
            .rounded_sm()
            .text_size(px(12.))
            .text_color(C_TEXT)
            .hover(|s| s.bg(C_HOVER_BG))
            .child("✓ Apply")
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v_apply.update(cx, |app, cx| {
                    app.view_handle = Some(v_apply.clone());
                    app.apply_advanced_color();
                    app.drop_hit = true;
                    cx.notify();
                });
                let _ = window;
            });
        panel = panel.child(apply_btn);

        // Any click inside the popover must not fall through to the sheet.
        let v_bg = view.clone();
        panel.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
            v_bg.update(cx, |app, cx| {
                app.view_handle = Some(v_bg.clone());
                app.drop_hit = true;
                cx.notify();
            });
            let _ = window;
        })
    }

    /// Sets `s` / `v` from a window position inside the SV square.
    fn adv_set_sv(&mut self, x: f32, y: f32, sq_left: f32, sq_top: f32) {
        let Some(a) = &mut self.adv_color else { return };
        a.s = ((x - sq_left) / SQ_W).clamp(0., 1.);
        a.v = (1.0 - (y - sq_top) / SQ_H).clamp(0., 1.);
        let hex = hsv_to_hex(a.h, a.s, a.v);
        a.hex = hex[1..].to_string();
    }

    /// Sets `h` from a window position inside the hue strip.
    fn adv_set_hue(&mut self, x: f32, _hue_left: f32, _hue_top: f32) {
        let Some(a) = &mut self.adv_color else { return };
        // `_hue_left` is the strip's window x, i.e. the same origin as `PAD`.
        let local = x - (_hue_left - PAD);
        a.h = ((local / SQ_W) * 360.0).clamp(0., 359.99);
        let hex = hsv_to_hex(a.h, a.s, a.v);
        a.hex = hex[1..].to_string();
    }
}
