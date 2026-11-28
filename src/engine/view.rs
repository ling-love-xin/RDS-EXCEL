//! Selection, view state and keyboard navigation.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// The current selected view (sheet, anchor cell, range, scroll position).
    pub fn view(&self) -> ViewInfo {
        let v = self.model.get_selected_view();
        ViewInfo {
            sheet: v.sheet,
            row: v.row,
            column: v.column,
            range: v.range,
            top_row: v.top_row,
            left_column: v.left_column,
        }
    }

    /// Display name for the current workbook (file name or "Book1").
    pub fn workbook_name(&self) -> String {
        self.file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Book1".to_string())
    }

    pub fn sheet(&self) -> u32 {
        self.model.get_selected_sheet()
    }

    /// The selected range as an `Area` on the current sheet.
    pub fn selection_area(&self) -> Area {
        let v = self.model.get_selected_view();
        let [r1, c1, r2, c2] = v.range;
        Area {
            sheet: v.sheet,
            row: r1,
            column: c1,
            width: c2 - c1 + 1,
            height: r2 - r1 + 1,
        }
    }

    pub fn selected_cell(&self) -> (i32, i32) {
        let v = self.model.get_selected_view();
        (v.row, v.column)
    }

    pub fn set_selected_cell(&mut self, row: i32, column: i32) -> Result<(), String> {
        self.model.set_selected_cell(row, column)
    }

    pub fn set_selected_sheet(&mut self, sheet: u32) -> Result<(), String> {
        self.model.set_selected_sheet(sheet)
    }

    pub fn scroll_to(&mut self, row: i32, column: i32) -> Result<(), String> {
        self.model.set_top_left_visible_cell(row, column)
    }

    pub fn move_arrow(&mut self, dir: ArrowDirection) -> Result<(), String> {
        match dir {
            ArrowDirection::Up => self.model.on_arrow_up(),
            ArrowDirection::Down => self.model.on_arrow_down(),
            ArrowDirection::Left => self.model.on_arrow_left(),
            ArrowDirection::Right => self.model.on_arrow_right(),
        }
    }

    pub fn page(&mut self, dir: PageDirection) -> Result<(), String> {
        match dir {
            PageDirection::Up => self.model.on_page_up(),
            PageDirection::Down => self.model.on_page_down(),
        }
    }

    pub fn area_selecting(&mut self, row: i32, column: i32) -> Result<(), String> {
        self.model.on_area_selecting(row, column)
    }

    pub fn navigate_edge(&mut self, dir: ArrowDirection) -> Result<(), String> {
        let key = match dir {
            ArrowDirection::Up => NavigationDirection::Up,
            ArrowDirection::Down => NavigationDirection::Down,
            ArrowDirection::Left => NavigationDirection::Left,
            ArrowDirection::Right => NavigationDirection::Right,
        };
        self.model.on_navigate_to_edge_in_direction(key)
    }
}

impl WorkbookState {
    /// The reference of the top-left selected cell, e.g. "A1".
    pub fn selection_ref(&self) -> String {
        let v = self.model.get_selected_view();
        format!("{}{}", column_name(v.column), v.row)
    }

    pub fn selection_status(&self) -> String {
        let v = self.model.get_selected_view();
        let [r1, c1, r2, c2] = v.range;
        if r1 == r2 && c1 == c2 {
            format!("{}{}", column_name(c1), r1)
        } else {
            format!(
                "{}{}:{}{}",
                column_name(c1),
                r1,
                column_name(c2),
                r2
            )
        }
    }

    /// The content of the selected cell (formula text preserved).
    pub fn selected_content(&self) -> String {
        let (row, col) = self.selected_cell();
        self.cell_input(row, col)
    }

    /// A formatted preview of the selected cell's computed value.
    pub fn selected_value(&self) -> String {
        let (row, col) = self.selected_cell();
        self.display_value(row, col)
    }
}
