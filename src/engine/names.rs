//! Defined names, named styles and cell links.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// All defined names: (name, scope, formula).
    pub fn named_ranges(&self) -> Vec<(String, Option<u32>, String)> {
        self.model.get_defined_name_list()
    }

    pub fn add_defined_name(
        &mut self,
        name: &str,
        scope: Option<u32>,
        formula: &str,
    ) -> Result<(), String> {
        let valid = self
            .model
            .is_valid_defined_name(name, scope, formula)
            .ok()
            .flatten()
            .is_some();
        if !valid {
            return Err("invalid defined name".to_string());
        }
        self.model.new_defined_name(name, scope, formula)?;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_defined_name(&mut self, name: &str, scope: Option<u32>) -> Result<(), String> {
        self.model.delete_defined_name(name, scope)?;
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    pub fn named_styles(&self) -> Vec<String> {
        self.model.get_named_style_list()
    }

    pub fn apply_named_style(&mut self, name: &str) -> Result<(), String> {
        self.model.on_apply_named_style(name)?;
        self.dirty = true;
        Ok(())
    }

    /// Excel's built-in named styles ("Heading 1", "Good", ...). They are
    /// static definitions; applying one materialises it in the workbook.
    pub fn builtin_named_styles(&self) -> Vec<String> {
        self.model
            .get_builtin_named_styles()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    /// Create a named style from the formatting of the selected cell
    /// ("New Cell Style" in Excel). Fails if the name is already taken.
    pub fn create_named_style_from_selection(&mut self, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Style name required".to_string());
        }
        let (row, col) = self.selected_cell();
        let style = self.model.get_cell_style(self.sheet(), row, col)?;
        self.model
            .create_named_style(name, &style, StyleIncludes::default())?;
        self.dirty = true;
        Ok(())
    }

    /// Rename a custom style, keeping its formatting and included categories.
    pub fn rename_named_style(&mut self, old: &str, new: &str) -> Result<(), String> {
        let new = new.trim();
        if new.is_empty() {
            return Err("Style name required".to_string());
        }
        if old == new {
            return Ok(());
        }
        let style = self.model.get_named_style(old)?;
        let includes = self.model.get_named_style_includes(old)?;
        self.model.update_named_style(old, new, &style, includes)?;
        self.dirty = true;
        Ok(())
    }

    /// Delete a custom style (built-in styles are rejected by the engine).
    pub fn delete_named_style(&mut self, name: &str) -> Result<(), String> {
        self.model.delete_named_style(name)?;
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    /// The link on the current cell, if any: (display target, tooltip/location).
    pub fn link_info(&self) -> Option<(String, String)> {
        let (row, col) = self.selected_cell();
        let link = self
            .model
            .get_cell_link(self.sheet(), row, col)
            .ok()
            .flatten()?;
        match link {
            Link::External { target, tooltip } => {
                Some((target, tooltip.unwrap_or_default()))
            }
            Link::Internal { location, tooltip } => {
                Some((location, tooltip.unwrap_or_default()))
            }
        }
    }

    /// Attach an external URL (or mailto:) link to the current cell.
    pub fn set_link(&mut self, target: &str, label: Option<&str>) -> Result<(), String> {
        let (row, col) = self.selected_cell();
        let link = if target.contains("!") || target.starts_with("Sheet") {
            Link::Internal {
                location: target.to_string(),
                tooltip: None,
            }
        } else {
            Link::External {
                target: target.to_string(),
                tooltip: None,
            }
        };
        self.model.set_cell_link(self.sheet(), row, col, link, label)?;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_link(&mut self) -> Result<(), String> {
        let (row, col) = self.selected_cell();
        self.model.delete_cell_link(self.sheet(), row, col)?;
        self.dirty = true;
        Ok(())
    }

    /// The link on an arbitrary cell, if any: (display text, tooltip text,
    /// is-internal). Used by the link hover tooltip.
    pub fn link_at(&self, row: i32, col: i32) -> Option<(String, String, bool)> {
        let link = self
            .model
            .get_cell_link(self.sheet(), row, col)
            .ok()
            .flatten()?;
        match link {
            Link::External { target, tooltip } => Some((target, tooltip.unwrap_or_default(), false)),
            Link::Internal { location, tooltip } => {
                Some((location, tooltip.unwrap_or_default(), true))
            }
        }
    }
}
