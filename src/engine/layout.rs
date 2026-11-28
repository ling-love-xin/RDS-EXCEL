//! Column widths, row heights, row/column inserts and freeze panes.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    pub fn column_width(&self, col: i32) -> f64 {
        self.model.get_column_width(self.sheet(), col).unwrap_or(10.0)
    }

    pub fn row_height(&self, row: i32) -> f64 {
        self.model.get_row_height(self.sheet(), row).unwrap_or(16.0)
    }

    pub fn set_column_width(&mut self, col: i32, width_units: f64) -> Result<(), String> {
        let sheet = self.sheet();
        self.model
            .set_columns_width(sheet, col, col, width_units.max(0.0))?;
        self.dirty = true;
        Ok(())
    }

    /// Excel/VisiGrid "double-click the column header" auto-fit: size the
    /// column to the longest visible content (capped, min 8 chars).
    pub fn auto_fit_column(&mut self, col: i32) {
        let sheet = self.sheet();
        let cells = self.model.get_model().get_all_cells();
        let mut max_len = 1usize;
        for c in cells.iter().filter(|c| c.index == sheet && c.column == col) {
            let disp = self
                .model
                .get_formatted_cell_value(sheet, c.row, c.column)
                .unwrap_or_default();
            let w = disp.chars().count();
            if w > max_len {
                max_len = w;
            }
        }
        let units = ((max_len as f64) * 1.12 + 2.0).max(8.0).min(255.0);
        if self.model.set_columns_width(sheet, col, col, units).is_ok() {
            self.dirty = true;
        }
    }

    pub fn set_row_height(&mut self, row: i32, height_px: f64) -> Result<(), String> {
        let sheet = self.sheet();
        self.model
            .set_rows_height(sheet, row, row, height_px.max(0.0))?;
        self.dirty = true;
        Ok(())
    }

    pub fn insert_rows(&mut self, row: i32, count: i32) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.insert_rows(sheet, row, count)?;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_rows(&mut self, row: i32, count: i32) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.delete_rows(sheet, row, count)?;
        self.dirty = true;
        Ok(())
    }

    pub fn insert_columns(&mut self, col: i32, count: i32) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.insert_columns(sheet, col, count)?;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_columns(&mut self, col: i32, count: i32) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.delete_columns(sheet, col, count)?;
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    /// Whether a row is hidden (for the renderer).
    pub fn is_row_hidden(&self, row: i32) -> bool {
        self.model
            .get_model()
            .is_row_hidden(self.sheet(), row)
            .unwrap_or(false)
    }

    /// Whether a column is hidden (for the renderer).
    pub fn is_col_hidden(&self, col: i32) -> bool {
        self.model
            .get_model()
            .is_column_hidden(self.sheet(), col)
            .unwrap_or(false)
    }

    /// Hide the rows (or columns, if the selection is a full column) of the
    /// current selection, Excel-style.
    pub fn hide_selection(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        let sheet = self.sheet();
        if area.height >= MAX_ROWS && area.width < MAX_COLUMNS {
            self.model
                .set_columns_hidden(sheet, area.column, area.column + area.width - 1, true)?;
        } else {
            self.model
                .set_rows_hidden(sheet, area.row, area.row + area.height - 1, true)?;
        }
        self.dirty = true;
        Ok(())
    }

    /// Unhide the rows (or columns) of the current selection.
    pub fn unhide_selection(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        let sheet = self.sheet();
        if area.height >= MAX_ROWS && area.width < MAX_COLUMNS {
            self.model
                .set_columns_hidden(sheet, area.column, area.column + area.width - 1, false)?;
        } else {
            self.model
                .set_rows_hidden(sheet, area.row, area.row + area.height - 1, false)?;
        }
        self.dirty = true;
        Ok(())
    }

    /// Number of frozen rows in the active sheet.
    pub fn frozen_rows(&self) -> i32 {
        self.model.get_frozen_rows_count(self.sheet()).unwrap_or(0)
    }

    /// Number of frozen columns in the active sheet.
    pub fn frozen_cols(&self) -> i32 {
        self.model
            .get_frozen_columns_count(self.sheet())
            .unwrap_or(0)
    }

    pub fn set_frozen_rows(&mut self, n: i32) -> Result<(), String> {
        self.model.set_frozen_rows_count(self.sheet(), n.max(0))?;
        self.dirty = true;
        Ok(())
    }

    pub fn set_frozen_cols(&mut self, n: i32) -> Result<(), String> {
        self.model
            .set_frozen_columns_count(self.sheet(), n.max(0))?;
        self.dirty = true;
        Ok(())
    }

    pub fn unfreeze(&mut self) -> Result<(), String> {
        self.model.set_frozen_rows_count(self.sheet(), 0)?;
        self.model.set_frozen_columns_count(self.sheet(), 0)?;
        self.dirty = true;
        Ok(())
    }
}
