//! IME / platform text input for the in-cell editor (batch 18).
//!
//! `gpui-fast-windows` already translates `WM_IME_STARTCOMPOSITION` and
//! `WM_IME_COMPOSITION` into `InputHandler` calls, but those calls only reach a
//! view that (a) implements [`EntityInputHandler`] and (b) registers itself
//! during paint via `Window::handle_input`. Before this module the grid only
//! implemented `Focusable` + `on_key_down`, so a Chinese IME composition had no
//! landing spot and every composed character was dropped.
//!
//! The split of duties is deliberate:
//! - plain ASCII keeps using the `key_char` path in `input.rs` (a keydown always
//!   arrives before the matching `WM_CHAR`, so this path is never racy),
//! - [`EntityInputHandler`] owns everything else: IME pre-edit
//!   (`replace_and_mark_text_in_range`), IME commits (`replace_text_in_range`
//!   with a multi-byte string), and composition cancellation (empty text).
//!
//! `WM_CHAR` with an input handler registered *also* calls
//! `replace_text_in_range(None, ch)`, i.e. the same character the keydown path
//! already inserted. To keep the cell text exact, a plain-ASCII single insert
//! with no active composition is ignored — see `looks_like_key_char_echo`.
use super::*;
use gpui_kit::*;

use std::ops::Range;

/// UTF-16 code units in `s`.
fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Byte offset in `s` for a UTF-16 offset (clamped to the end).
fn byte_of_utf16(s: &str, utf16_offset: usize) -> usize {
    let mut n = 0usize;
    for (i, c) in s.char_indices() {
        if n >= utf16_offset {
            return i;
        }
        n += c.len_utf16();
    }
    s.len()
}

/// The `start..end` UTF-16 slice of `s` (clamped).
fn slice_utf16(s: &str, start: usize, end: usize) -> String {
    let sb = byte_of_utf16(s, start);
    let eb = byte_of_utf16(s, end);
    if eb <= sb {
        String::new()
    } else {
        s[sb..eb].to_string()
    }
}

/// Rough advance width of `text` used only to place the IME candidate window
/// (the editor has no measured layout of its own). Wide (CJK / full-width)
/// characters count double an ASCII cell.
fn approx_advance(text: &str, zoom: f32) -> f32 {
    let mut w = 0.0f32;
    for ch in text.chars() {
        let wide = (ch as u32) >= 0x2E80;
        w += if wide { 13.0 } else { 6.8 } * zoom;
    }
    w
}

/// True when this insert is the `WM_CHAR` echo of the keystroke that opened
/// the editor: the keydown path already inserted `cruise_char`, so the same
/// character arriving through the platform must be dropped.
fn is_cruise_echo(text: &str, cruise_char: Option<&str>) -> bool {
    cruise_char == Some(text)
}

impl AppView {
    /// Replace `range` (else the active composition, else the caret) with
    /// `text`. With `mark` the inserted text stays an IME pre-edit, otherwise
    /// the composition ends. Returns `false` when no cell is being edited.
    pub(super) fn ime_replace(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        mark: bool,
        selected: Option<Range<usize>>,
    ) -> bool {
        let Some(ed) = self.wb.editing.as_mut() else {
            return false;
        };
        let len = ed.len_utf16();
        let (start, end) = match range.clone().or(ed.marked_range.clone()) {
            Some(r) => (r.start.min(len), r.end.min(len)),
            None => {
                let c = ed.cursor_utf16.min(len);
                (c, c)
            }
        };
        let sb = ed.byte_offset(start);
        let eb = ed.byte_offset(end);
        if eb < sb {
            return false;
        }
        ed.text.replace_range(sb..eb, text);
        let added = utf16_len(text);
        if mark && added > 0 {
            ed.marked_range = Some(start..start + added);
            ed.cursor_utf16 = start + selected.map(|r| r.end.min(added)).unwrap_or(added);
        } else {
            ed.marked_range = None;
            ed.cursor_utf16 = start + added;
        }
        self.refresh_completion();
        true
    }

    /// True while an IME composition is in progress (pre-edit text present).
    pub(super) fn ime_composing(&self) -> bool {
        self.wb
            .editing
            .as_ref()
            .and_then(|e| e.marked_range.as_ref())
            .is_some()
    }

    /// Window-space rect of the editing cell, used as the base for the IME
    /// candidate window. Mirrors the coordinate math in `grid.rs`:
    /// sidebar + row header + column x, and grid top + column header + row y
    /// (both visible lists already include the header offsets and the zoom).
    pub(super) fn editor_bounds(&self, window: &mut Window) -> Option<Bounds<Pixels>> {
        let (row, col) = self.wb.selected_cell();
        let rows = self.visible_rows(window);
        let cols = self.visible_columns(window);
        let (_, y, rh) = *rows.iter().find(|(r, _, _)| *r == row)?;
        let (_, x, cw) = *cols.iter().find(|(c, _, _)| *c == col)?;
        let zoom = self.zoom;
        let caret_x = if let Some(ed) = self.wb.editing.as_ref() {
            let before = &ed.text[..ed.byte_offset(ed.cursor_utf16)];
            4.0 + approx_advance(before, zoom)
        } else {
            4.0
        }
        .min((cw - 4.0).max(0.0));
        let origin = point(
            px(SIDEBAR_W + ROW_HEADER_W + x + caret_x),
            px(GRID_TOP + COL_HEADER_H + y),
        );
        Some(Bounds::new(origin, size(px(2.0), px(rh))))
    }
}

impl EntityInputHandler for AppView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let ed = self.wb.editing.as_ref()?;
        let len = ed.len_utf16();
        let start = range.start.min(len);
        let end = range.end.min(len).max(start);
        *adjusted_range = Some(start..end);
        Some(slice_utf16(&ed.text, start, end))
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let ed = self.wb.editing.as_ref()?;
        let c = ed.cursor_utf16;
        Some(UTF16Selection {
            range: c..c,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.wb.editing.as_ref()?.marked_range.clone()
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ed) = self.wb.editing.as_mut() {
            ed.marked_range = None;
        }
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let composing = self.ime_composing();
        if text.is_empty() {
            // Composition cancelled by the IME: drop the pre-edit text.
            if composing && self.ime_replace(None, "", false, None) {
                cx.notify();
            }
            return;
        }
        // The keystroke that opened the editor already inserted its character
        // from the keydown path; its `WM_CHAR` copy arrives here and is
        // dropped. Everything else — IME commits included — is applied.
        let echo = is_cruise_echo(text, self.cruise_char.as_deref());
        self.cruise_char = None;
        if !composing && echo {
            return;
        }
        if self.ime_replace(range, text, false, None) {
            if !text.is_ascii() {
                self.wb.status = Some(format!("IME commit: {text}"));
            }
            cx.notify();
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.ime_replace(range, new_text, true, new_selected_range) {
            cx.notify();
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let ed = self.wb.editing.as_ref()?;
        let before = slice_utf16(&ed.text, 0, range_utf16.start.min(ed.len_utf16()));
        let dx = approx_advance(&before, self.zoom);
        let left = element_bounds.origin.x + px(dx);
        Some(Bounds::from_corners(
            point(left, element_bounds.origin.y),
            point(
                left + px(2.0),
                element_bounds.origin.y + element_bounds.size.height,
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{byte_of_utf16, is_cruise_echo, slice_utf16, utf16_len};

    #[test]
    fn utf16_slicing_handles_surrogates() {
        let s = "a🦀b";
        assert_eq!(utf16_len(s), 4);
        assert_eq!(slice_utf16(s, 0, 1), "a");
        assert_eq!(slice_utf16(s, 1, 3), "🦀");
        assert_eq!(slice_utf16(s, 3, 4), "b");
        // Out-of-range offsets clamp instead of panicking.
        assert_eq!(slice_utf16(s, 3, 99), "b");
        assert_eq!(slice_utf16(s, 9, 9), "");
        assert_eq!(byte_of_utf16(s, 3), "a🦀".len());
    }

    #[test]
    fn cruise_echo_detection() {
        // The character that opened the editor arrives twice: once from the
        // keydown, once from `WM_CHAR`. Only the pending one matches.
        assert!(is_cruise_echo("a", Some("a")));
        assert!(!is_cruise_echo("a", None));
        assert!(!is_cruise_echo("ab", Some("a")));
        assert!(is_cruise_echo("中", Some("中")));
    }
}
