//! Copy/cut/paste, internal JSON clipboard and PNG export.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    pub fn copy_selection(&mut self) -> Result<(), String> {
        self.clipboard = Some(self.selection_tsv());
        Ok(())
    }

    /// The display values of the current selection as TSV text (for the
    /// system clipboard). Independent of the internal clipboard payload.
    pub fn selection_tsv(&self) -> String {
        let v = self.model.get_selected_view();
        let [r1, c1, r2, c2] = v.range;
        let mut out = String::new();
        for r in r1..=r2 {
            for c in c1..=c2 {
                if c > c1 {
                    out.push('\t');
                }
                out.push_str(&self.display_value(r, c));
            }
            out.push('\n');
        }
        out
    }

    pub fn cut_selection(&mut self) -> Result<(), String> {
        self.clipboard = Some(self.selection_tsv());
        let area = self.selection_area();
        self.model.range_clear_contents(&area)?;
        self.dirty = true;
        Ok(())
    }

    pub fn paste(&mut self) -> Result<(), String> {
        let Some(clip) = self.clipboard.take() else {
            return Ok(());
        };
        let area = self.selection_area();
        self.model.paste_csv_string(&area, &clip)?;
        self.dirty = true;
        Ok(())
    }

    /// Paste raw CSV/TSV text at the selection (used for the system clipboard).
    pub fn paste_csv(&mut self, csv: &str) -> Result<(), String> {
        let area = self.selection_area();
        self.model.paste_csv_string(&area, csv)?;
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    /// Serialize the current selection as RDS clipboard JSON: raw values plus
    /// full visual styles, so the app can round-trip rich formatting. The
    /// string is stored in the system clipboard with the "RDSX1:" prefix.
    pub fn selection_json(&self) -> String {
        use serde_json::{json, Value};
        let v = self.model.get_selected_view();
        let [r1, c1, r2, c2] = v.range;
        let mut rows: Vec<Value> = Vec::new();
        for r in r1..=r2 {
            let mut cells: Vec<Value> = Vec::new();
            for c in c1..=c2 {
                let st = self.cell_style_view(r, c);
                let mut s = serde_json::Map::new();
                if st.bold {
                    s.insert("b".into(), json!(true));
                }
                if st.italic {
                    s.insert("i".into(), json!(true));
                }
                if st.underline {
                    s.insert("u".into(), json!(true));
                }
                if st.strike {
                    s.insert("st".into(), json!(true));
                }
                if st.font_size > 0 {
                    s.insert("fs".into(), json!(st.font_size));
                }
                if !st.font_color.is_empty() {
                    s.insert("fc".into(), json!(st.font_color));
                }
                if !st.fill_color.is_empty() {
                    s.insert("fl".into(), json!(st.fill_color));
                }
                if !st.halign.is_empty() && st.halign != "general" {
                    s.insert("ha".into(), json!(st.halign));
                }
                if !st.valign.is_empty() && st.valign != "bottom" {
                    s.insert("va".into(), json!(st.valign));
                }
                if st.wrap {
                    s.insert("w".into(), json!(true));
                }
                if !st.num_fmt.is_empty() {
                    s.insert("nf".into(), json!(st.num_fmt));
                }
                cells.push(json!({ "v": self.cell_content(r, c), "s": Value::Object(s) }));
            }
            rows.push(Value::Array(cells));
        }
        json!({ "v": 1, "r": r1, "c": c1, "rows": Value::Array(rows) }).to_string()
    }

    /// Paste an RDS clipboard JSON payload at the current selection.
    pub fn paste_json(&mut self, json: &str) -> Result<(), String> {
        let data: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("clipboard json: {e}"))?;
        let rows = data["rows"].as_array().ok_or("clipboard json: missing rows")?;
        let area = self.selection_area();
        for (dr, row) in rows.iter().enumerate() {
            let cells = row.as_array().ok_or("clipboard json: bad row")?;
            for (dc, cell) in cells.iter().enumerate() {
                let tr = area.row + dr as i32;
                let tc = area.column + dc as i32;
                let raw = cell["v"].as_str().unwrap_or("");
                if !raw.is_empty() {
                    self.set_input(tr, tc, raw)?;
                }
                if let Some(s) = cell["s"].as_object() {
                    let single = Area {
                        sheet: area.sheet,
                        row: tr,
                        column: tc,
                        width: 1,
                        height: 1,
                    };
                    for (path, val) in [
                        (
                            "font.b",
                            s.get("b").and_then(|x| x.as_bool()).map(|b| b.to_string()),
                        ),
                        (
                            "font.i",
                            s.get("i").and_then(|x| x.as_bool()).map(|b| b.to_string()),
                        ),
                        (
                            "font.u",
                            s.get("u").and_then(|x| x.as_bool()).map(|b| b.to_string()),
                        ),
                        (
                            "font.strike",
                            s.get("st").and_then(|x| x.as_bool()).map(|b| b.to_string()),
                        ),
                        (
                            "font.size",
                            s.get("fs").and_then(|x| x.as_i64()).map(|x| x.to_string()),
                        ),
                        (
                            "font.color",
                            s.get("fc").and_then(|x| x.as_str()).map(|x| x.to_string()),
                        ),
                        (
                            "fill.color",
                            s.get("fl").and_then(|x| x.as_str()).map(|x| x.to_string()),
                        ),
                        (
                            "alignment.horizontal",
                            s.get("ha").and_then(|x| x.as_str()).map(|x| x.to_string()),
                        ),
                        (
                            "alignment.vertical",
                            s.get("va").and_then(|x| x.as_str()).map(|x| x.to_string()),
                        ),
                        (
                            "alignment.wrap_text",
                            s.get("w").and_then(|x| x.as_bool()).map(|b| b.to_string()),
                        ),
                        (
                            "num_fmt",
                            s.get("nf").and_then(|x| x.as_str()).map(|x| x.to_string()),
                        ),
                    ] {
                        if let Some(val) = val {
                            self.model.update_range_style(&single, path, &val)?;
                        }
                    }
                }
            }
        }
        self.dirty = true;
        Ok(())
    }
}

impl WorkbookState {
    /// Render the current selection to a PNG file: cell fills, borders and
    /// single-line text per cell (Arial regular/bold from the system fonts).
    pub fn export_selection_png(&self, path: &str) -> Result<(), String> {
        use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};
        let v = self.model.get_selected_view();
        let [r1, c1, r2, c2] = v.range;
        let mut w: u32 = 0;
        let mut h: u32 = 0;
        for c in c1..=c2 {
            w += self.column_width(c).max(0.0) as u32;
        }
        for r in r1..=r2 {
            h += self.row_height(r).max(0.0) as u32;
        }
        if w == 0 || h == 0 {
            return Err("empty selection".into());
        }
        let mut pixmap = Pixmap::new(w, h).ok_or("cannot allocate pixmap")?;
        pixmap.fill(Color::WHITE);

        let read_font = |name: &str| -> Option<fontdue::Font> {
            let data = std::fs::read(name).ok()?;
            fontdue::Font::from_bytes(data, fontdue::FontSettings::default()).ok()
        };
        let regular = read_font("C:\\Windows\\Fonts\\arial.ttf");
        let bold = read_font("C:\\Windows\\Fonts\\arialbd.ttf");

        let mut y0: i32 = 0;
        for r in r1..=r2 {
            let rh = self.row_height(r).max(0.0) as i32;
            let mut x0: i32 = 0;
            for c in c1..=c2 {
                let cw = self.column_width(c).max(0.0) as i32;
                let st = self.cell_style_view(r, c);
                let cell_rect = Rect::from_xywh(x0 as f32, y0 as f32, cw as f32, rh as f32);
                // Fill color.
                if !st.fill_color.is_empty() {
                    if let (Some(rect), Some(col)) = (cell_rect, parse_hex(&st.fill_color)) {
                        let mut paint = Paint::default();
                        paint.set_color_rgba8(col[0], col[1], col[2], 255);
                        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
                    }
                }
                // Borders: explicit style color, else light grid line.
                let grid_c = [196, 196, 196];
                let top_c = st.border_top.as_ref().map(|b| hex(&b.0)).unwrap_or(grid_c);
                let bot_c = st.border_bottom.as_ref().map(|b| hex(&b.0)).unwrap_or(grid_c);
                let left_c = st.border_left.as_ref().map(|b| hex(&b.0)).unwrap_or(grid_c);
                let right_c = st.border_right.as_ref().map(|b| hex(&b.0)).unwrap_or(grid_c);
                let line = |c: [u8; 3]| {
                    let mut p = Paint::default();
                    p.set_color_rgba8(c[0], c[1], c[2], 255);
                    p
                };
                if let Some(rect) = Rect::from_xywh(x0 as f32, y0 as f32, cw as f32, 1.0) {
                    pixmap.fill_rect(rect, &line(top_c), Transform::identity(), None);
                }
                if let Some(rect) = Rect::from_xywh(x0 as f32, (y0 + rh - 1) as f32, cw as f32, 1.0) {
                    pixmap.fill_rect(rect, &line(bot_c), Transform::identity(), None);
                }
                if let Some(rect) = Rect::from_xywh(x0 as f32, y0 as f32, 1.0, rh as f32) {
                    pixmap.fill_rect(rect, &line(left_c), Transform::identity(), None);
                }
                if let Some(rect) = Rect::from_xywh((x0 + cw - 1) as f32, y0 as f32, 1.0, rh as f32) {
                    pixmap.fill_rect(rect, &line(right_c), Transform::identity(), None);
                }
                // Single-line text.
                let font = if st.bold {
                    bold.as_ref().or(regular.as_ref())
                } else {
                    regular.as_ref()
                };
                if let Some(font) = font {
                    let px = st.font_size.max(6) as f32;
                    let text = self.display_value(r, c);
                    if !text.is_empty() {
                        draw_png_text(
                            &mut pixmap,
                            font,
                            &text,
                            px,
                            x0,
                            y0,
                            cw,
                            rh,
                            &st,
                        );
                    }
                }
                x0 += cw;
            }
            y0 += rh;
        }
        let png = pixmap
            .encode_png()
            .map_err(|e| format!("png encode: {e}"))?;
        std::fs::write(path, png).map_err(|e| e.to_string())
    }
}
