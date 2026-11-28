//! Cell editing state machine and formula-bar logic
//! (split from app.rs).
use super::*;
use super::types::*;
use crate::engine::FormulaHint;
use crate::formula_helper;
use gpui_kit::*;

impl AppView {
    pub(super) fn begin_edit(&mut self) {
        if self.read_only {
            return;
        }
        if self.wb.editing.is_none() {
            self.wb.editing = Some(crate::engine::EditState::new(self.wb.selected_content()));
        }
        self.editor_mode = EditorMode::Edit;
    }

    pub(super) fn commit_edit(&mut self) {
        if self.wb.editing.is_some() {
            let _ = self.wb.commit_edit();
            self.editor_mode = EditorMode::Accept;
        }
    }

    pub(super) fn cancel_edit(&mut self) {
        self.wb.editing = None;
        self.editor_mode = EditorMode::Cruise;
    }

    /// Reference mode (batch 6): while editing a formula, insert the clicked
    /// cell's reference (e.g. "B3") at the cursor instead of navigating.
    pub(super) fn insert_reference(&mut self, row: i32, col: i32) {
        let Some(ed) = &mut self.wb.editing else {
            return;
        };
        let text = format!("{}{}", crate::engine::column_name(col), row);
        let i = ed.byte_offset(ed.cursor_utf16);
        ed.text.insert_str(i, &text);
        ed.cursor_utf16 += text.encode_utf16().count();
        self.refresh_completion();
    }

    /// Start / stop the format painter (batch 6, VisiGrid locked mode batch 10):
    /// first activation = single-shot; second activation = locked (applies to
    /// every clicked cell until Esc or a third activation turns it off).
    pub(super) fn toggle_format_painter(&mut self) {
        if self.read_only {
            return;
        }
        if let Some(fp) = self.format_painter.as_mut() {
            if fp.locked {
                self.format_painter = None;
                self.wb.status = Some("Format painter off".to_string());
            } else {
                fp.locked = true;
                self.wb.status = Some("Format painter locked: click cells to apply, Esc to stop".to_string());
            }
            return;
        }
        let (row, col) = self.wb.selected_cell();
        let style = self.wb.cell_style_view(row, col);
        self.format_painter = Some(FormatPaint {
            style,
            locked: false,
        });
        self.wb.status = Some("Format painter: click a target cell to apply".to_string());
    }

    /// Export the current selection as a PNG image (batch 6).
    pub(super) fn export_selection_png(&mut self, cx: &mut App) {
        let Some(view) = self.view_handle.clone() else {
            return;
        };
        let rx = cx.prompt_for_new_path(std::path::Path::new("."), Some("selection.png"));
        let _ = cx.spawn(async move |cx| {
            let Ok(Ok(Some(path))) = rx.await else {
                return;
            };
            let path_str = path.to_string_lossy().to_string();
            view.update(cx, |app, cx| {
                match app.wb.export_selection_png(&path_str) {
                    Ok(()) => app.wb.status = Some(format!("Exported {path_str}")),
                    Err(e) => app.wb.status = Some(format!("PNG export: {e}")),
                }
                cx.notify();
            });
        });
    }

    pub(super) fn insert_text(&mut self, text: &str) {
        if let Some(ed) = &mut self.wb.editing {
            let i = ed.byte_offset(ed.cursor_utf16);
            ed.text.insert_str(i, text);
            ed.cursor_utf16 += text.encode_utf16().count();
        }
        self.refresh_completion();
    }

    pub(super) fn delete_backward(&mut self) {
        if let Some(ed) = &mut self.wb.editing {
            if ed.cursor_utf16 > 0 {
                let i = ed.byte_offset(ed.cursor_utf16);
                let prev = ed.text[..i]
                    .char_indices()
                    .next_back()
                    .map(|(j, _)| j)
                    .unwrap_or(0);
                let ch = ed.text[prev..i].chars().next().unwrap_or(' ');
                ed.text.drain(prev..i);
                ed.cursor_utf16 = ed.cursor_utf16.saturating_sub(ch.len_utf16());
            }
        }
        self.refresh_completion();
    }

    pub(super) fn delete_forward(&mut self) {
        if let Some(ed) = &mut self.wb.editing {
            let i = ed.byte_offset(ed.cursor_utf16);
            if i < ed.text.len() {
                let ch = ed.text[i..].chars().next().unwrap_or(' ');
                ed.text.drain(i..i + ch.len_utf8());
            }
        }
        self.refresh_completion();
    }

    pub(super) fn move_cursor(&mut self, dir: ArrowDirection) {
        if let Some(ed) = &mut self.wb.editing {
            match dir {
                ArrowDirection::Left if ed.cursor_utf16 > 0 => ed.cursor_utf16 -= 1,
                ArrowDirection::Right if ed.cursor_utf16 < ed.len_utf16() => {
                    ed.cursor_utf16 += 1
                }
                _ => {}
            }
        }
        self.refresh_completion();
    }

    /// F4 while editing: cycle the reference immediately before the cursor
    /// through $A$1 -> A$1 -> $A1 -> A1 (Excel absolute-reference toggle).
    pub(super) fn cycle_ref_absolute(&mut self) {
        let Some(ed) = &mut self.wb.editing else {
            return;
        };
        let i = ed.byte_offset(ed.cursor_utf16);
        let before = &ed.text[..i];
        let b = before.as_bytes();
        // Walk back over the reference token: [letters][digits] with optional $.
        let end = before.len();
        let mut start = end;
        while start > 0 && b[start - 1].is_ascii_digit() {
            start -= 1;
        }
        if start == end {
            return; // no row digits
        }
        while start > 0 && b[start - 1].is_ascii_alphabetic() {
            start -= 1;
        }
        if start > 0 && b[start - 1] == b'$' {
            start -= 1;
        }
        let token = &before[start..end];
        let mut col = String::new();
        let mut row = String::new();
        let mut in_col = true;
        for ch in token.chars() {
            if in_col {
                if ch.is_ascii_alphabetic() {
                    col.push(ch);
                } else {
                    in_col = false;
                    row.push(ch);
                }
            } else {
                row.push(ch);
            }
        }
        if col.is_empty() || row.is_empty() {
            return;
        }
        let col_abs = col.starts_with('$');
        let row_abs = row.starts_with('$');
        // Cycle order: both -> row only -> col only -> neither -> both.
        let (new_col, new_row) = match (col_abs, row_abs) {
            (true, true) => (
                col.trim_start_matches('$').to_string(),
                format!("${}", row.trim_start_matches('$')),
            ),
            (false, true) => (
                format!("${}", col.trim_start_matches('$')),
                row.trim_start_matches('$').to_string(),
            ),
            (true, false) => (
                col.trim_start_matches('$').to_string(),
                row.trim_start_matches('$').to_string(),
            ),
            (false, false) => (format!("${col}"), format!("${row}")),
        };
        ed.text.replace_range(start..end, &format!("{new_col}{new_row}"));
    }

    // ---- formula completion ---------------------------------------------

    /// Recompute the formula-completion popup for the current edit state.
    pub(super) fn refresh_completion(&mut self) {
        let snapshot = {
            let Some(ed) = &self.wb.editing else {
                self.completion = None;
                return;
            };
            if !ed.text.starts_with('=') {
                self.completion = None;
                return;
            }
            let cursor_chars = ed.text[..ed.byte_offset(ed.cursor_utf16)].chars().count();
            (ed.text.clone(), cursor_chars)
        };
        let text_chars: Vec<char> = snapshot.0.chars().collect();
        match self.wb.formula_hint(&snapshot.0, snapshot.1) {
            Some(FormulaHint::List {
                names,
                replace_from,
            }) => {
                // Keep the row the user moved to when the list is still the
                // same shape (typing narrows it, so clamp instead of reset).
                let keep = match &self.completion {
                    Some(Completion::List { selected, .. }) => *selected,
                    _ => 0,
                };
                let prefix: String = text_chars
                    .get(replace_from..snapshot.1)
                    .map(|chars| chars.iter().collect())
                    .unwrap_or_default();
                let selected = keep.min(names.len().saturating_sub(1));
                // Nothing left to complete once the typed text *is* the only
                // candidate ("=SUM"): showing a one-row list would just cover
                // the cell.
                if names.len() == 1 && names[0] == prefix {
                    self.completion = None;
                    return;
                }
                self.completion = Some(Completion::List {
                    names,
                    prefix: prefix.to_ascii_uppercase(),
                    replace_from,
                    selected,
                });
            }
            Some(FormulaHint::Detail { name, active }) => {
                // Unknown names (user-defined / typo) get no card.
                if formula_helper::lookup(&name).is_some() {
                    self.completion = Some(Completion::Detail { name, active });
                } else {
                    self.completion = None;
                }
            }
            None => self.completion = None,
        }
    }

    /// Test/driver entry: replace the in-cell editor with `text` (cursor at
    /// the end) and recompute the helper — the same path typing takes.
    pub fn set_formula_text(&mut self, text: &str) {
        self.wb.editing = Some(crate::engine::EditState::new(text));
        self.refresh_completion();
    }

    /// The editor text as it stands (used by the helper tests after accepting).
    pub fn edit_text(&self) -> Option<String> {
        self.wb.editing.as_ref().map(|e| e.text.clone())
    }

    /// What the helper is currently showing, for headless assertions.
    pub fn formula_helper_state(&self) -> Option<HelperState> {
        match &self.completion {
            Some(Completion::List {
                names,
                prefix,
                replace_from,
                selected,
            }) => Some(HelperState::List {
                names: names.clone(),
                prefix: prefix.clone(),
                selected: *selected,
                replace_from: *replace_from,
            }),
            Some(Completion::Detail { name, active }) => Some(HelperState::Detail {
                name: name.clone(),
                active: *active,
                collapsed: self.helper_collapsed,
            }),
            None => None,
        }
    }

    /// Moves the name list highlight, like the arrow keys do.
    pub fn helper_move_selection(&mut self, delta: i32) {
        if let Some(Completion::List { selected, names, .. }) = &mut self.completion {
            let next = *selected as i32 + delta;
            *selected = next.clamp(0, names.len().saturating_sub(1) as i32) as usize;
        }
    }

    /// Accepts the highlighted row and returns the resulting editor text.
    pub fn helper_accept(&mut self) -> Option<String> {
        self.insert_completion();
        self.edit_text()
    }

    /// Toggles the detail card's collapsed state (the header chevron).
    pub fn helper_toggle_collapsed(&mut self) {
        self.helper_collapsed = !self.helper_collapsed;
    }

    /// Insert the selected completion item, replacing the typed prefix.
    pub(super) fn insert_completion(&mut self) {
        let Some(Completion::List {
            names,
            replace_from,
            selected,
            ..
        }) = &self.completion
        else {
            return;
        };
        let item = names.get(*selected).cloned().unwrap_or_default();
        let replace_from = *replace_from;
        let cursor = self
            .wb
            .editing
            .as_ref()
            .map(|e| e.cursor_utf16)
            .unwrap_or(0);
        if let Some(ed) = &mut self.wb.editing {
            let from_byte = ed.char_to_byte(replace_from);
            let cur_byte = ed.byte_offset(cursor);
            if from_byte <= cur_byte {
                ed.text.replace_range(from_byte..cur_byte, &item);
            }
            ed.cursor_utf16 = ed.text.encode_utf16().count();
        }
        self.completion = None;
    }

    // ---- selection / navigation ----------------------------------------

    pub(super) fn move_selection(&mut self, dir: ArrowDirection, extend: bool) {
        if extend {
            let v = self.wb.view();
            let (r, c) = match dir {
                ArrowDirection::Up => ((v.row - 1).max(1), v.column),
                ArrowDirection::Down => ((v.row + 1).min(1048576), v.column),
                ArrowDirection::Left => (v.row, (v.column - 1).max(1)),
                ArrowDirection::Right => (v.row, (v.column + 1).min(16384)),
            };
            let _ = self.wb.area_selecting(r, c);
        } else {
            let _ = self.wb.move_arrow(dir);
        }
    }

    pub(super) fn goto_home(&mut self) {
        let _ = self.wb.set_selected_cell(1, 1);
        let _ = self.wb.scroll_to(1, 1);
    }

    /// Ctrl+; — insert today's date (VisiGrid cell.insertDate / Excel).
    pub(super) fn insert_today(&mut self) {
        if self.read_only {
            return;
        }
        let (y, m, d) = today_local();
        self.begin_edit();
        self.insert_text(&format!("{y:04}-{m:02}-{d:02}"));
    }

    /// Ctrl+Shift+; — insert the current time (Excel).
    pub(super) fn insert_now(&mut self) {
        if self.read_only {
            return;
        }
        let (h, m, s) = now_local();
        self.begin_edit();
        self.insert_text(&format!("{h:02}:{m:02}:{s:02}"));
    }

    /// Ctrl+` — copy the formula/value from the cell above into the current
    /// cell's editor (Excel).
    pub(super) fn copy_from_above(&mut self) {
        if self.read_only {
            return;
        }
        let (row, col) = self.wb.selected_cell();
        if row <= 1 {
            return;
        }
        let above = self.wb.cell_input(row - 1, col);
        if above.is_empty() {
            return;
        }
        self.begin_edit();
        if let Some(ed) = &mut self.wb.editing {
            ed.text = above.clone();
            ed.cursor_utf16 = above.encode_utf16().count();
        }
        self.refresh_completion();
    }

    // ---- scroll ---------------------------------------------------------

    pub(super) fn scroll_by(&mut self, delta: ScrollDelta) {
        let (mut dx, mut dy) = match delta {
            ScrollDelta::Lines(v) => (v.x * 20.0, v.y * 20.0),
            ScrollDelta::Pixels(v) => {
                let x: f32 = v.x.into();
                let y: f32 = v.y.into();
                (x, y)
            }
        };
        let zoom = self.zoom;
        let v = self.wb.view();
        let mut row = v.top_row;
        let mut col = v.left_column;
        while dy > 0.0 && row <= 1048576 {
            let h = self.wb.row_height(row) as f32 * zoom;
            if dy < h {
                break;
            }
            dy -= h;
            row += 1;
            while row <= 1048576 && self.wb.is_row_hidden(row) {
                row += 1;
            }
        }
        while dy < 0.0 && row > 1 {
            let mut prev = row - 1;
            while prev > 1 && self.wb.is_row_hidden(prev) {
                prev -= 1;
            }
            let h = self.wb.row_height(prev) as f32 * zoom;
            if -dy < h {
                break;
            }
            dy += h;
            row = prev;
        }
        while dx > 0.0 && col <= 16384 {
            let w = self.wb.column_width(col) as f32 * zoom;
            if dx < w {
                break;
            }
            dx -= w;
            col += 1;
            while col <= 16384 && self.wb.is_col_hidden(col) {
                col += 1;
            }
        }
        while dx < 0.0 && col > 1 {
            let mut prev = col - 1;
            while prev > 1 && self.wb.is_col_hidden(prev) {
                prev -= 1;
            }
            let w = self.wb.column_width(prev) as f32 * zoom;
            if -dx < w {
                break;
            }
            dx += w;
            col = prev;
        }
        let _ = self.wb.scroll_to(row, col);
    }

    // ---- keyboard -------------------------------------------------------

}
