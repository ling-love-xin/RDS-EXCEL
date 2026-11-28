//! Cell values, in-cell editing and undo/redo.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// Returns (candidate function names, replace_from) for a formula being
    /// typed, or None when the cursor is not at a function-name position.
    pub fn formula_completion(
        &mut self,
        formula: &str,
        cursor: usize,
    ) -> Option<(Vec<String>, usize)> {
        let (row, col) = self.selected_cell();
        let ctx = self
            .model
            .formula_completion(self.sheet(), row, col, formula, cursor)
            .ok()?;
        let mut prefix = None;
        for e in &ctx.expecting {
            if let ExpectedTokens::FunctionName(p) = e {
                prefix = Some(p.clone());
                break;
            }
        }
        let prefix = prefix?;
        let upper = prefix.to_ascii_uppercase();
        let list = FUNCTION_NAMES
            .iter()
            .filter(|f| f.starts_with(&upper))
            .take(10)
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        if list.is_empty() {
            None
        } else {
            Some((list, ctx.replace_from))
        }
    }
}

impl WorkbookState {
    /// The display value of a cell (already formatted by the engine).
    pub fn display_value(&self, row: i32, col: i32) -> String {
        self.model
            .get_formatted_cell_value(self.sheet(), row, col)
            .unwrap_or_default()
    }

    /// The raw content a user typed into a cell (formula text preserved).
    pub fn cell_input(&self, row: i32, col: i32) -> String {
        self.model
            .get_cell_content(self.sheet(), row, col)
            .unwrap_or_default()
    }

    /// Whether a cell is empty.
    pub fn cell_is_empty(&self, row: i32, col: i32) -> bool {
        self.model
            .get_model()
            .is_empty_cell(self.sheet(), row, col)
            .unwrap_or(true)
    }

    /// Commit the current editing text to the selected cell.
    pub fn commit_edit(&mut self) -> Result<(), String> {
        if let Some(edit) = self.editing.take() {
            let (row, col) = self.selected_cell();
            let value = edit.text;
            self.model.set_user_input(self.sheet(), row, col, &value)?;
            self.dirty = true;
        }
        Ok(())
    }

    /// Apply a raw input directly to a cell (used by the formula bar).
    pub fn set_input(&mut self, row: i32, col: i32, value: &str) -> Result<(), String> {
        self.model.set_user_input(self.sheet(), row, col, value)?;
        self.dirty = true;
        Ok(())
    }

    pub fn clear_selection(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        self.model.range_clear_contents(&area)?;
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    pub fn undo(&mut self) -> Result<(), String> {
        self.model.undo()
    }

    pub fn redo(&mut self) -> Result<(), String> {
        self.model.redo()
    }

    pub fn can_undo(&self) -> bool {
        self.model.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.model.can_redo()
    }
}

impl WorkbookState {
    /// The raw cell content (formula source or literal) of a cell.
    pub fn cell_content(&self, row: i32, col: i32) -> String {
        self.model
            .get_cell_content(self.sheet(), row, col)
            .unwrap_or_default()
    }
}
