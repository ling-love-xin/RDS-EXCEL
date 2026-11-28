//! AutoFill and fill down/right/selection.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// Autofill the selection's content downwards/upwards to `to_row`
    /// (simulates dragging the fill handle vertically).
    pub fn auto_fill_rows(&mut self, to_row: i32) -> Result<(), String> {
        let area = self.selection_area();
        self.model.auto_fill_rows(&area, to_row)?;
        self.dirty = true;
        Ok(())
    }

    /// Autofill the selection's content rightwards/leftwards to `to_col`.
    pub fn auto_fill_cols(&mut self, to_col: i32) -> Result<(), String> {
        let area = self.selection_area();
        self.model.auto_fill_columns(&area, to_col)?;
        self.dirty = true;
        Ok(())
    }

    /// Ctrl+D: fill the current cell with the content of the cell above.
    pub fn fill_down(&mut self) -> Result<(), String> {
        let (r, c) = self.selected_cell();
        if r <= 1 {
            return Ok(());
        }
        let area = Area {
            sheet: self.sheet(),
            row: r - 1,
            column: c,
            width: 1,
            height: 1,
        };
        self.model.auto_fill_rows(&area, r)?;
        self.dirty = true;
        Ok(())
    }

    /// Ctrl+R: fill the current cell with the content of the cell to the left.
    pub fn fill_right(&mut self) -> Result<(), String> {
        let (r, c) = self.selected_cell();
        if c <= 1 {
            return Ok(());
        }
        let area = Area {
            sheet: self.sheet(),
            row: r,
            column: c - 1,
            width: 1,
            height: 1,
        };
        self.model.auto_fill_columns(&area, c)?;
        self.dirty = true;
        Ok(())
    }

    /// Ctrl+Enter (VisiGrid fill-selection): the anchor cell (r1,c1) already
    /// holds the committed input; extend it across the whole selected range
    /// using the engine's autofill (which adjusts relative formula refs).
    /// Single-column ranges fill vertically, single-row horizontally, and
    /// rectangles fill vertically first, then horizontally.
    pub fn fill_selection(&mut self, r1: i32, c1: i32, r2: i32, c2: i32) -> Result<(), String> {
        if r1 == r2 && c1 == c2 {
            return Ok(());
        }
        let sheet = self.sheet();
        let anchor = Area {
            sheet,
            row: r1,
            column: c1,
            width: 1,
            height: 1,
        };
        if c1 == c2 {
            self.model.auto_fill_rows(&anchor, r2)?;
        } else if r1 == r2 {
            self.model.auto_fill_columns(&anchor, c2)?;
        } else {
            self.model.auto_fill_rows(&anchor, r2)?;
            let row_span = Area {
                sheet,
                row: r1,
                column: c1,
                width: 1,
                height: (r2 - r1 + 1).max(1),
            };
            self.model.auto_fill_columns(&row_span, c2)?;
        }
        self.dirty = true;
        Ok(())
    }
}
