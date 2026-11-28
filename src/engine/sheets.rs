//! Sheet management, ranges, merges and column/row selection.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    pub fn sheet_count(&self) -> usize {
        self.model.get_worksheets_properties().len()
    }

    pub fn sheet_name(&self, sheet: u32) -> String {
        self.model
            .get_worksheets_properties()
            .get(sheet as usize)
            .map(|p| p.name.clone())
            .unwrap_or_default()
    }

    pub fn active_sheet_name(&self) -> String {
        self.sheet_name(self.sheet())
    }

    pub fn add_sheet(&mut self) -> Result<(), String> {
        self.model.new_sheet()
    }

    pub fn duplicate_sheet(&mut self) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.duplicate_sheet(sheet)
    }

    pub fn delete_sheet(&mut self) -> Result<(), String> {
        if self.sheet_count() <= 1 {
            return Err("Cannot delete the last sheet".to_string());
        }
        let sheet = self.sheet();
        self.model.delete_sheet(sheet)
    }

    pub fn rename_sheet(&mut self, name: &str) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.rename_sheet(sheet, name)
    }

    pub fn move_sheet(&mut self, new_index: u32) -> Result<(), String> {
        let sheet = self.sheet();
        self.model.move_sheet(sheet, new_index)
    }

    /// Move any sheet to a new position (used by tab drag-and-drop).
    pub fn move_sheet_by_index(&mut self, from: u32, to: u32) -> Result<(), String> {
        self.model.move_sheet(from, to)
    }

    /// All worksheets with their name / hidden state / tab color.
    pub fn sheet_properties(&self) -> Vec<SheetProperties> {
        self.model.get_worksheets_properties()
    }

    pub fn hide_active_sheet(&mut self) -> Result<(), String> {
        if self.sheet_count() <= 1 {
            return Err("Cannot hide the last sheet".to_string());
        }
        self.model.hide_sheet(self.sheet())
    }

    pub fn unhide_sheet(&mut self, sheet: u32) -> Result<(), String> {
        self.model.unhide_sheet(sheet)
    }

    /// Set the tab color of the active sheet ("#RRGGBB", empty clears it).
    pub fn set_sheet_color(&mut self, color: &str) -> Result<(), String> {
        let c = if color.is_empty() {
            Color::None
        } else {
            Color::from_rgb(color)?
        };
        self.model.set_sheet_color(self.sheet(), &c)
    }
}

impl WorkbookState {
    /// Set the selected range on the active sheet (rows/columns are 1-based).
    pub fn select_range(&mut self, r1: i32, c1: i32, r2: i32, c2: i32) -> Result<(), String> {
        self.model.set_selected_range(r1, c1, r2, c2)
    }

    pub fn select_row(&mut self, row: i32) -> Result<(), String> {
        self.model.set_selected_range(row, 1, row, MAX_COLUMNS)
    }

    pub fn select_column(&mut self, col: i32) -> Result<(), String> {
        self.model.set_selected_range(1, col, MAX_ROWS, col)
    }

    pub fn select_all(&mut self) -> Result<(), String> {
        self.model.set_selected_range(1, 1, MAX_ROWS, MAX_COLUMNS)
    }
}

impl WorkbookState {
    pub fn merge_selection(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        self.model.merge_cells(&area)?;
        self.dirty = true;
        Ok(())
    }

    pub fn merge_selection_center(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        self.model.merge_cells_center(&area)?;
        self.dirty = true;
        Ok(())
    }

    pub fn unmerge_selection(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        self.model.unmerge_cells(&area)?;
        self.dirty = true;
        Ok(())
    }

    pub fn merged_cells(&self) -> Vec<MergedCell> {
        self.model.get_merged_cells(self.sheet()).unwrap_or_default()
    }
}

impl WorkbookState {
    /// Move a group of columns by `delta` positions (left: -1, right: +1).
    pub fn move_columns(&mut self, col: i32, count: i32, delta: i32) -> Result<(), String> {
        self.model.move_columns_action(self.sheet(), col, count, delta)?;
        self.dirty = true;
        Ok(())
    }

    /// Move a group of rows by `delta` positions (up: -1, down: +1).
    pub fn move_rows(&mut self, row: i32, count: i32, delta: i32) -> Result<(), String> {
        self.model.move_rows_action(self.sheet(), row, count, delta)?;
        self.dirty = true;
        Ok(())
    }

    /// Hide (or show) a contiguous run of columns.
    pub fn set_columns_hidden(&mut self, col: i32, count: i32, hidden: bool) -> Result<(), String> {
        self.model.set_columns_hidden(self.sheet(), col, col + count - 1, hidden)?;
        self.dirty = true;
        Ok(())
    }

    /// Hide (or show) a contiguous run of rows.
    pub fn set_rows_hidden(&mut self, row: i32, count: i32, hidden: bool) -> Result<(), String> {
        self.model.set_rows_hidden(self.sheet(), row, row + count - 1, hidden)?;
        self.dirty = true;
        Ok(())
    }
}
