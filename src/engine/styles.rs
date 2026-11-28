//! Cell formatting, style inspection and cell-type helpers.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// Apply a style snapshot to one cell (format painter target).
    pub fn apply_style_snapshot(
        &mut self,
        row: i32,
        col: i32,
        st: &CellStyleView,
    ) -> Result<(), String> {
        let single = Area {
            sheet: self.sheet(),
            row,
            column: col,
            width: 1,
            height: 1,
        };
        self.model.update_range_style(&single, "font.b", &st.bold.to_string())?;
        self.model.update_range_style(&single, "font.i", &st.italic.to_string())?;
        self.model.update_range_style(&single, "font.u", &st.underline.to_string())?;
        self.model.update_range_style(&single, "font.strike", &st.strike.to_string())?;
        if st.font_size > 0 {
            self.model
                .update_range_style(&single, "font.size", &st.font_size.to_string())?;
        }
        self.model.update_range_style(&single, "font.color", &st.font_color)?;
        self.model.update_range_style(&single, "fill.color", &st.fill_color)?;
        if !st.halign.is_empty() {
            self.model
                .update_range_style(&single, "alignment.horizontal", &st.halign)?;
        }
        if !st.valign.is_empty() {
            self.model
                .update_range_style(&single, "alignment.vertical", &st.valign)?;
        }
        self.model.update_range_style(&single, "alignment.wrap_text", &st.wrap.to_string())?;
        if !st.num_fmt.is_empty() {
            self.model.update_range_style(&single, "num_fmt", &st.num_fmt)?;
        }
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    pub fn set_selection_style(&mut self, path: &str, value: &str) -> Result<(), String> {
        let area = self.selection_area();
        self.model.update_range_style(&area, path, value)?;
        self.dirty = true;
        Ok(())
    }

    pub fn toggle_bold(&mut self) -> Result<(), String> {
        let (row, col) = self.selected_cell();
        let style = self.model.get_cell_style(self.sheet(), row, col)?;
        let bold = !style.font.b;
        self.set_selection_style("font.b", &bold.to_string())
    }

    pub fn toggle_italic(&mut self) -> Result<(), String> {
        let (row, col) = self.selected_cell();
        let style = self.model.get_cell_style(self.sheet(), row, col)?;
        let italic = !style.font.i;
        self.set_selection_style("font.i", &italic.to_string())
    }

    /// Toggle underline (style path `font.u`).
    pub fn toggle_underline(&mut self) -> Result<(), String> {
        let (row, col) = self.selected_cell();
        let style = self.model.get_cell_style(self.sheet(), row, col)?;
        let u = !style.font.u;
        self.set_selection_style("font.u", &u.to_string())
    }

    /// Toggle strikethrough (style path `font.strike`).
    pub fn toggle_strike(&mut self) -> Result<(), String> {
        let (row, col) = self.selected_cell();
        let style = self.model.get_cell_style(self.sheet(), row, col)?;
        let s = !style.font.strike;
        self.set_selection_style("font.strike", &s.to_string())
    }

    /// Set the font size (1-based points, engine enforces >= 1).
    pub fn set_font_size(&mut self, size: i32) -> Result<(), String> {
        self.set_selection_style("font.size", &size.to_string())
    }

    /// Increase/decrease the font size by a relative amount.
    pub fn font_size_delta(&mut self, delta: i32) -> Result<(), String> {
        self.set_selection_style("font.size_delta", &delta.to_string())
    }

    /// Set the font color ("#RRGGBB", empty clears it).
    pub fn set_font_color(&mut self, color: &str) -> Result<(), String> {
        self.set_selection_style("font.color", color)
    }

    /// Set the cell fill color ("#RRGGBB", empty clears it).
    pub fn set_fill_color(&mut self, color: &str) -> Result<(), String> {
        self.set_selection_style("fill.color", color)
    }

    /// Set horizontal alignment: "left" | "center" | "right" | "general" | ...
    pub fn set_h_align(&mut self, align: &str) -> Result<(), String> {
        self.set_selection_style("alignment.horizontal", align)
    }

    /// Set vertical alignment: "top" | "center" | "bottom" | ...
    pub fn set_v_align(&mut self, align: &str) -> Result<(), String> {
        self.set_selection_style("alignment.vertical", align)
    }

    /// Enable/disable wrap text (style path `alignment.wrap_text`).
    pub fn set_wrap_text(&mut self, wrap: bool) -> Result<(), String> {
        self.set_selection_style("alignment.wrap_text", &wrap.to_string())
    }

    /// Set the number format code (e.g. "0.00", "#,##0", empty = general).
    pub fn set_num_fmt(&mut self, fmt: &str) -> Result<(), String> {
        self.set_selection_style("num_fmt", fmt)
    }

    /// Remove all formatting from the selection (contents kept).
    pub fn clear_formatting(&mut self) -> Result<(), String> {
        let area = self.selection_area();
        self.model.range_clear_formatting(&area)?;
        self.dirty = true;
        Ok(())
    }

    /// Apply a border preset to the current selection (batch 17).
    ///
    /// `kind` is an Excel-style preset: `all` | `outer` | `inner` | `top` |
    /// `bottom` | `left` | `right` | `none`. `style_name` is an OOXML line
    /// style (`thin` | `medium` | `thick` | `double` | `dotted` | …) and
    /// `color` is `#RRGGBB` (empty falls back to black).
    ///
    /// IronCalc's `BorderArea` keeps its fields `pub(crate)`, but it derives
    /// `Deserialize`, so the public `set_area_with_border` entry point can be
    /// driven by deserializing the small document the engine expects.
    pub fn set_selection_border(
        &mut self,
        kind: &str,
        style_name: &str,
        color: &str,
    ) -> Result<(), String> {
        use ironcalc::base::BorderArea;
        let area = self.selection_area();
        let cells = (area.width as i64) * (area.height as i64);
        if cells > 4096 {
            return Err(format!(
                "Selection too large for borders ({cells} cells, max 4096)"
            ));
        }
        let type_name = match kind {
            "all" => "All",
            "outer" => "Outer",
            "inner" => "Inner",
            "centerh" | "horizontal" => "CenterH",
            "centerv" | "vertical" => "CenterV",
            "top" => "Top",
            "bottom" => "Bottom",
            "left" => "Left",
            "right" => "Right",
            "none" => "None",
            other => return Err(format!("Unknown border preset '{other}'")),
        };
        // Names come from the UI's line-style list; reject a typo here rather
        // than surfacing a raw serde error for the whole deserialized doc.
        const LINE_STYLES: &[&str] = &[
            "thin",
            "medium",
            "thick",
            "double",
            "dotted",
            "slantdashdot",
            "mediumdashed",
            "mediumdashdot",
            "mediumdashdotdot",
        ];
        if !LINE_STYLES.contains(&style_name) {
            return Err(format!("Unknown border line style '{style_name}'"));
        }
        let color = if color.trim().is_empty() {
            "#000000".to_string()
        } else {
            color.trim().to_string()
        };
        let doc = format!(
            r#"{{"item":{{"style":"{style_name}","color":"{color}"}},"type":"{type_name}"}}"#
        );
        let border_area: BorderArea =
            serde_json::from_str(&doc).map_err(|e| format!("Border spec: {e}"))?;
        self.model.set_area_with_border(&area, &border_area)?;
        self.dirty = true;
        Ok(())
    }

    /// A snapshot of a cell's visual style for the grid renderer.
    pub fn cell_style_view(&self, row: i32, col: i32) -> CellStyleView {
        use ironcalc::base::types::{BorderItem, Color};
        let color_hex = |c: &Color| -> String {
            match c {
                Color::Rgb(s) => s.clone(),
                _ => String::new(),
            }
        };
        let border_side = |b: Option<&BorderItem>| -> Option<(String, String)> {
            b.map(|item| (color_hex(&item.color), item.style.to_string()))
        };
        let mut out = CellStyleView::default();
        let Ok(style) = self.model.get_cell_style(self.sheet(), row, col) else {
            return out;
        };
        out.bold = style.font.b;
        out.italic = style.font.i;
        out.underline = style.font.u;
        out.strike = style.font.strike;
        out.font_size = style.font.sz;
        out.font_color = color_hex(&style.font.color);
        out.fill_color = color_hex(&style.fill.color);
        if let Some(a) = &style.alignment {
            out.halign = a.horizontal.to_string();
            out.valign = a.vertical.to_string();
            out.wrap = a.wrap_text;
        }
        out.num_fmt = style.num_fmt.clone();
        out.border_top = border_side(style.border.top.as_ref());
        out.border_bottom = border_side(style.border.bottom.as_ref());
        out.border_left = border_side(style.border.left.as_ref());
        out.border_right = border_side(style.border.right.as_ref());
        out
    }

    /// A full snapshot of one cell for the Cell Inspector (batch 10).
    pub fn inspect_cell(&self, row: i32, col: i32) -> CellInspect {
        use ironcalc::base::types::CellType;
        let mut out = CellInspect {
            row,
            col,
            ..Default::default()
        };
        out.value = self.display_value(row, col);
        out.formula = self.cell_input(row, col);
        if let Ok(t) = self.model.get_model().get_cell_type(self.sheet(), row, col) {
            out.kind = match t {
                CellType::Number => "Number",
                CellType::Text => "Text",
                CellType::LogicalValue => "Logical",
                CellType::ErrorValue => "Error",
                CellType::Array => "Array",
                CellType::CompoundData => "Compound",
            }
            .to_string();
        }
        let sv = self.cell_style_view(row, col);
        out.num_fmt = sv.num_fmt.clone();
        out.bold = sv.bold;
        out.italic = sv.italic;
        out.underline = sv.underline;
        out.wrap = sv.wrap;
        out.fill = sv.fill_color.clone();
        out.font = format!("{}pt", if sv.font_size > 0 { sv.font_size } else { 11 });
        out.align = format!("{} {}", sv.halign, sv.valign);
        if self.model.get_model().is_empty_cell(self.sheet(), row, col).unwrap_or(true)
            && out.formula.is_empty()
        {
            out.kind = "Empty".to_string();
        }
        for m in self.merged_cells() {
            let mr = m.row..(m.row + m.height);
            let mc = m.column..(m.column + m.width);
            if mr.contains(&row) && mc.contains(&col) {
                out.merged = true;
                break;
            }
        }
        out
    }

    /// Raw numeric value of a cell (None when it is not a number).
    pub(super) fn cell_number(&self, row: i32, col: i32) -> Option<f64> {
        match self
            .model
            .get_model()
            .get_cell_value_by_index(self.sheet(), row, col)
        {
            Ok(ironcalc::base::cell::CellValue::Number(n)) => Some(n),
            _ => None,
        }
    }

    /// Whether the cell value starts with an error marker (e.g. "#DIV/0!").
    pub(super) fn cell_is_error(&self, row: i32, col: i32) -> bool {
        use ironcalc::base::types::CellType;
        matches!(
            self.model.get_model().get_cell_type(self.sheet(), row, col),
            Ok(CellType::ErrorValue)
        )
    }
}
