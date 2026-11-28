//! Cell values, in-cell editing and undo/redo.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;
use crate::formula_helper;

/// What the formula helper should show while a formula is being typed.
///
/// Mirrors the shape the IronCalc webapp derives from the engine's
/// `expecting` tokens (`getCompletion` in `formulaCompletion.ts`): argument
/// context wins over the function-name list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaHint {
    /// The cursor is inside a call: `name` is the function, `active` the zero-
    /// based argument index the cursor sits in.
    Detail { name: String, active: usize },
    /// The cursor is on a partial function name: `names` are the candidates
    /// (upper-case, sorted), `replace_from` the char offset the accepted name
    /// replaces.
    List {
        names: Vec<String>,
        replace_from: usize,
    },
}

impl WorkbookState {
    /// What the formula helper should render for `formula` at char `cursor`.
    pub fn formula_hint(&mut self, formula: &str, cursor: usize) -> Option<FormulaHint> {
        let (row, col) = self.selected_cell();
        let ctx = self
            .model
            .formula_completion(self.sheet(), row, col, formula, cursor)
            .ok()?;
        // The engine parses the body without the leading `=`, so every offset
        // it reports is shifted one char left of the editor text.
        let shift = usize::from(formula.starts_with('='));

        // Argument context first: "=SUM(" and "=SUMIF(A1," land here.
        for expected in &ctx.expecting {
            if let ExpectedTokens::Argument(name, one_based) = expected {
                return Some(FormulaHint::Detail {
                    name: name.to_ascii_uppercase(),
                    active: (*one_based as usize).saturating_sub(1),
                });
            }
        }

        // Otherwise a partial function name: "=SU" -> SUM, SUMIF, ...
        for expected in &ctx.expecting {
            if let ExpectedTokens::FunctionName(prefix) = expected {
                let names: Vec<String> = formula_helper::matching_names(prefix, 8)
                    .into_iter()
                    .map(|name| name.to_string())
                    .collect();
                if names.is_empty() {
                    return None;
                }
                return Some(FormulaHint::List {
                    names,
                    replace_from: ctx.replace_from + shift,
                });
            }
        }
        None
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
