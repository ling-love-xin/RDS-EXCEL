//! Find and replace.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// Case-insensitive find of `query` in the active sheet, starting after
    /// `(from_row, from_col)` and wrapping to the first match at the end.
    pub fn find_next(&self, query: &str, from_row: i32, from_col: i32) -> Option<(i32, i32)> {
        if query.is_empty() {
            return None;
        }
        let q = query.to_lowercase();
        let sheet = self.sheet();
        let cells = self.model.get_model().get_all_cells();
        let mut matches: Vec<(i32, i32)> = cells
            .iter()
            .filter(|c| c.index == sheet)
            .map(|c| (c.row, c.column))
            .filter(|&(r, c)| {
                let content = self
                    .model
                    .get_cell_content(sheet, r, c)
                    .unwrap_or_default();
                content.to_lowercase().contains(&q)
            })
            .collect();
        if matches.is_empty() {
            return None;
        }
        matches.sort_unstable();
        if let Some(&m) = matches
            .iter()
            .find(|&&(r, c)| r > from_row || (r == from_row && c > from_col))
        {
            return Some(m);
        }
        matches.first().copied()
    }

    /// Replace every occurrence of `query` in the active sheet; returns the
    /// number of cells changed.
    pub fn replace_all(&mut self, query: &str, replacement: &str) -> usize {
        if query.is_empty() {
            return 0;
        }
        let q = query.to_lowercase();
        let sheet = self.sheet();
        let cells = self.model.get_model().get_all_cells();
        let mut count = 0;
        for c in cells.iter().filter(|c| c.index == sheet) {
            let content = self
                .model
                .get_cell_content(sheet, c.row, c.column)
                .unwrap_or_default();
            if content.to_lowercase().contains(&q) {
                let new = replace_ci(&content, query, replacement);
                if self
                    .model
                    .set_user_input(sheet, c.row, c.column, &new)
                    .is_ok()
                {
                    count += 1;
                }
            }
        }
        if count > 0 {
            self.dirty = true;
        }
        count
    }

    /// Replace the current cell's content if it matches; returns true when a
    /// replacement happened.
    pub fn replace_current(&mut self, query: &str, replacement: &str) -> bool {
        let (row, col) = self.selected_cell();
        let content = self
            .model
            .get_cell_content(self.sheet(), row, col)
            .unwrap_or_default();
        if content.to_lowercase().contains(&query.to_lowercase()) {
            let new = replace_ci(&content, query, replacement);
            let _ = self.model.set_user_input(self.sheet(), row, col, &new);
            self.dirty = true;
            true
        } else {
            false
        }
    }
}
