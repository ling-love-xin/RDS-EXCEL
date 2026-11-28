//! Virtualized grid rendering, headers and geometry
//! (split from app.rs).
use super::*;
use super::types::*;
use crate::formula_helper;
use gpui_kit::*;

impl AppView {
    pub(super) fn visible_columns(&self, window: &mut Window) -> Vec<(i32, f32, f32)> {
        let v = self.wb.view();
        let w: f32 = window.fully_visible_bounds().size.width.into();
        let zoom = self.zoom;
        let f_cols = self.wb.frozen_cols().max(0);
        let mut out = Vec::new();
        // Frozen columns are pinned at the left edge.
        let mut x = ROW_HEADER_W;
        let mut c = 1;
        while c <= f_cols && x < w && c <= 16384 {
            let cw = self.wb.column_width(c) as f32 * zoom;
            if !self.wb.is_col_hidden(c) {
                out.push((c, x, cw));
                x += cw;
            }
            c += 1;
        }
        // Scrollable columns.
        let mut c = v.left_column.max(f_cols + 1);
        while x < w && c <= 16384 {
            let cw = self.wb.column_width(c) as f32 * zoom;
            if !self.wb.is_col_hidden(c) {
                out.push((c, x, cw));
                x += cw;
            }
            c += 1;
        }
        out
    }

    /// Visible rows: frozen rows pinned on top, then the scroll window.
    pub(super) fn visible_rows(&self, window: &mut Window) -> Vec<(i32, f32, f32)> {
        let v = self.wb.view();
        let h: f32 = window.fully_visible_bounds().size.height.into();
        let zoom = self.zoom;
        let f_rows = self.wb.frozen_rows().max(0);
        let mut out = Vec::new();
        // Frozen rows are pinned at the top.
        let mut y = COL_HEADER_H;
        let mut r = 1;
        while r <= f_rows && y < h && r <= 1048576 {
            let rh = self.wb.row_height(r) as f32 * zoom;
            if !self.wb.is_row_hidden(r) {
                out.push((r, y, rh));
                y += rh;
            }
            r += 1;
        }
        // Scrollable rows.
        let mut r = v.top_row.max(f_rows + 1);
        while y < h && r <= 1048576 {
            let rh = self.wb.row_height(r) as f32 * zoom;
            if !self.wb.is_row_hidden(r) {
                out.push((r, y, rh));
                y += rh;
            }
            r += 1;
        }
        out
    }

    /// The grid row index under a y position (relative to the grid top,
    /// i.e. including the column-header band). Returns None when out of range.
    pub(super) fn row_at_y(&self, y_px: f32) -> Option<i32> {
        let zoom = self.zoom;
        let f_rows = self.wb.frozen_rows().max(0);
        let mut y = COL_HEADER_H;
        let mut r = 1;
        while r <= f_rows && r <= 1048576 {
            let rh = self.wb.row_height(r) as f32 * zoom;
            if !self.wb.is_row_hidden(r) {
                if y_px < y + rh {
                    return Some(r);
                }
                y += rh;
            }
            r += 1;
        }
        let mut r = self.wb.view().top_row.max(f_rows + 1);
        while y_px > y && r <= 1048576 {
            let rh = self.wb.row_height(r) as f32 * zoom;
            if !self.wb.is_row_hidden(r) {
                if y_px < y + rh {
                    return Some(r);
                }
                y += rh;
            }
            r += 1;
        }
        None
    }

    /// The grid column index under an x position (relative to the grid left,
    /// i.e. including the row-header band).
    pub(super) fn col_at_x(&self, x_px: f32) -> Option<i32> {
        let zoom = self.zoom;
        let f_cols = self.wb.frozen_cols().max(0);
        let mut x = ROW_HEADER_W;
        let mut c = 1;
        while c <= f_cols && c <= 16384 {
            let cw = self.wb.column_width(c) as f32 * zoom;
            if !self.wb.is_col_hidden(c) {
                if x_px < x + cw {
                    return Some(c);
                }
                x += cw;
            }
            c += 1;
        }
        let mut c = self.wb.view().left_column.max(f_cols + 1);
        while x_px > x && c <= 16384 {
            let cw = self.wb.column_width(c) as f32 * zoom;
            if !self.wb.is_col_hidden(c) {
                if x_px < x + cw {
                    return Some(c);
                }
                x += cw;
            }
            c += 1;
        }
        None
    }

    pub(super) fn in_selection(&self, row: i32, col: i32) -> bool {
        let v = self.wb.view();
        let [r1, c1, r2, c2] = v.range;
        row >= r1 && row <= r2 && col >= c1 && col <= c2
    }

    // ---- batch 5: link hover tooltip --------------------------------------

    /// Geometry of a visible column: (x, width) in grid-container coordinates.
    pub(super) fn col_geometry(&self, window: &mut Window, col: i32) -> Option<(f32, f32)> {
        self.visible_columns(window)
            .into_iter()
            .find(|(c, _, _)| *c == col)
            .map(|(_, x, w)| (x, w))
    }

    /// Geometry of a visible row: (y, height) in grid-container coordinates.
    pub(super) fn row_geometry(&self, window: &mut Window, row: i32) -> Option<(f32, f32)> {
        self.visible_rows(window)
            .into_iter()
            .find(|(r, _, _)| *r == row)
            .map(|(_, y, h)| (y, h))
    }

    /// Recompute the link hover target from window mouse coordinates.
    /// Returns true when the hovered cell changed (caller re-renders).
    pub(super) fn render_grid(
        &mut self,
        window: &mut Window,
        view: Entity<AppView>,
    ) -> impl IntoElement {
        let cols = self.visible_columns(window);
        let rows = self.visible_rows(window);
        let anchor_row = self.wb.view().row;
        let anchor_col = self.wb.view().column;
        let editing = self.wb.editing.clone();

        let mut grid = div().absolute().top(px(COL_HEADER_H)).left(px(ROW_HEADER_W));

        // Row headers: click selects the whole row; bottom edge resizes height.
        for (row, y, rh) in &rows {
            let r = *row;
            let v_h = view.clone();
            let v_rz = view.clone();
            let v_handle = view.clone();
            grid = grid.child(
                div()
                    .absolute()
                    .top(px(*y))
                    .left(px(0.0))
                    .w(px(ROW_HEADER_W))
                    .h(px(*rh))
                    .bg(C_HEADER_BG)
                    .border_r_1()
                    .border_color(C_BORDER)
                    .child(
                        div()
                            .w_full()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child(r.to_string()),
                    )
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_h.update(cx, |app, cx| {
                            app.view_handle = Some(v_h.clone());
                            app.select_row(r);
                            app.row_header_drag = Some(r);
                            window.focus(&app.focus.clone(), &mut *cx);
                            cx.notify();
                        });
                    })
                    .on_mouse_down(MouseButton::Right, {
                        let v_ctx = view.clone();
                        move |ev, window, cx| {
                            v_ctx.update(cx, |app, cx| {
                                app.view_handle = Some(v_ctx.clone());
                                if app.read_only {
                                    return;
                                }
                                if !app.in_selection(r, 1) {
                                    app.select_row(r);
                                }
                                app.grid_menu = Some(GridMenu {
                                    x: ev.position.x.into(),
                                    y: ev.position.y.into(),
                                });
                                app.grid_menu_kind =
                                    Some(GridMenuKind::Row { row: r, count: 1 });
                                cx.notify();
                            });
                            let _ = window;
                        }
                    })
                    .on_mouse_move(move |ev, window, cx| {
                        v_rz.update(cx, |app, cx| {
                            app.view_handle = Some(v_rz.clone());
                            app.update_row_resize(ev.position.y.into());
                            if let Some(anchor) = app.row_header_drag {
                                let gy = f32::from(ev.position.y) - GRID_TOP;
                                if let Some(tr) = app.row_at_y(gy) {
                                    let min = anchor.min(tr);
                                    let max = anchor.max(tr);
                                    let _ = app.wb.select_range(min, 1, max, 16384);
                                }
                            }
                            cx.notify();
                        });
                        let _ = window;
                    })
                    .child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .right(px(0.0))
                            .bottom(px(0.0))
                            .h(px(8.0))
                            .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                                v_handle.update(cx, |app, cx| {
                                    app.view_handle = Some(v_handle.clone());
                                    app.start_row_resize(r, ev.position.y.into());
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        }

        // Column headers: click selects the whole column; right edge resizes width.
        for (col, x, cw) in &cols {
            let c = *col;
            let xf = *x;
            let cwf = *cw;
            let name = crate::engine::column_name(c);
            let v_h = view.clone();
            let v_rz = view.clone();
            let v_hz = view.clone();
            grid = grid.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(xf))
                    .w(px(cwf))
                    .h(px(COL_HEADER_H))
                    .bg(C_HEADER_BG)
                    .border_r_1()
                    .border_b_1()
                    .border_color(C_BORDER)
                    .child(
                        div()
                            .w_full()
                            .h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child(name),
                    )
                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        let wx: f64 = ev.position.x.into();
                        let handle_start = ROW_HEADER_W as f64 + (xf + cwf) as f64 - 8.0;
                        if wx >= handle_start {
                            return;
                        }
                        v_h.update(cx, |app, cx| {
                            app.view_handle = Some(v_h.clone());
                            // Batch 11: double-click the column header to
                            // auto-fit its width (Excel / VisiGrid).
                            if ev.click_count >= 2 && !app.read_only {
                                let _ = app.wb.auto_fit_column(c);
                                app.wb.status = Some(format!(
                                    "Column {} width auto-fitted",
                                    crate::engine::column_name(c)
                                ));
                                window.focus(&app.focus.clone(), &mut *cx);
                                cx.notify();
                                return;
                            }
                            app.select_column(c);
                            app.col_header_drag = Some(c);
                            window.focus(&app.focus.clone(), &mut *cx);
                            cx.notify();
                        });
                    })
                    .on_mouse_down(MouseButton::Right, {
                        let v_ctx = view.clone();
                        move |ev, window, cx| {
                            v_ctx.update(cx, |app, cx| {
                                app.view_handle = Some(v_ctx.clone());
                                if app.read_only {
                                    return;
                                }
                                if !app.in_selection(1, c) {
                                    app.select_column(c);
                                }
                                app.grid_menu = Some(GridMenu {
                                    x: ev.position.x.into(),
                                    y: ev.position.y.into(),
                                });
                                app.grid_menu_kind =
                                    Some(GridMenuKind::Column { col: c, count: 1 });
                                cx.notify();
                            });
                            let _ = window;
                        }
                    })
                    .on_mouse_move(move |ev, window, cx| {
                        v_rz.update(cx, |app, cx| {
                            app.view_handle = Some(v_rz.clone());
                            app.update_col_resize(ev.position.x.into());
                            if let Some(anchor) = app.col_header_drag {
                                let gx = f32::from(ev.position.x);
                                if let Some(tc) = app.col_at_x(gx) {
                                    let min = anchor.min(tc);
                                    let max = anchor.max(tc);
                                    let _ = app.wb.select_range(1, min, 1048576, max);
                                }
                            }
                            cx.notify();
                        });
                        let _ = window;
                    })
                    .child(
                        div()
                            .absolute()
                            .right(px(0.0))
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .w(px(8.0))
                            .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                                v_hz.update(cx, |app, cx| {
                                    app.view_handle = Some(v_hz.clone());
                                    app.start_col_resize(c, ev.position.x.into());
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        }

        // Cells.
        let grid_line = if self.grid_lines {
            C_GRID_LINE
        } else {
            hsla(0., 0., 0., 0.)
        };
        for (row, y, rh) in &rows {
            for (col, x, cw) in &cols {
                let r = *row;
                let c = *col;
                let selected = self.in_selection(r, c);
                let is_anchor = r == anchor_row && c == anchor_col;
                let is_editing_anchor = editing.is_some() && is_anchor;
                let display = if is_editing_anchor {
                    editing.as_ref().map(|e| e.text.clone()).unwrap_or_default()
                } else {
                    self.wb.display_value(r, c)
                };
                let st = self.wb.cell_style_view(r, c);
                // Conditional-formatting preview (highest priority) overlays
                // the plain cell style while the CF dialog is open, and the
                // pending (not yet applied) rule is previewed live as typed
                // (VisiGrid "type it, see it", batch 10).
                let mut cf_fill = String::new();
                let mut cf_font = String::new();
                if self.cf_panel.is_some() {
                    if let Some(h) = self.wb.cf_style_for(r, c) {
                        cf_fill = h.fill;
                        cf_font = h.font;
                    }
                    if let Some(p) = self.cf_panel.as_ref() {
                        let value = p.value.trim();
                        if !value.is_empty() {
                            let (eng_type, eng_op) = self.pending_cf_params();
                            if self.wb.cf_preview_matches(r, c, &eng_type, &eng_op, value) {
                                if let Some(i) = p.fill_idx {
                                    let i = i.min(STYLE_COLORS.len() - 1);
                                    cf_fill = STYLE_COLORS[i].to_string();
                                }
                                if let Some(i) = p.font_idx {
                                    let i = i.min(STYLE_COLORS.len() - 1);
                                    cf_font = STYLE_COLORS[i].to_string();
                                }
                            }
                        }
                    }
                }
                // Background: CF fill wins, then style fill, then selection.
                let bg = if !cf_fill.is_empty() {
                    color_hex_to_style(&cf_fill).unwrap_or(C_CELL_BG)
                } else if !st.fill_color.is_empty() {
                    color_hex_to_style(&st.fill_color).unwrap_or(C_CELL_BG)
                } else if selected {
                    C_SELECT_BG
                } else {
                    C_CELL_BG
                };
                let fg = if !cf_font.is_empty() {
                    color_hex_to_style(&cf_font).unwrap_or(C_TEXT)
                } else if !st.font_color.is_empty() {
                    color_hex_to_style(&st.font_color).unwrap_or(C_TEXT)
                } else {
                    C_TEXT
                };
                let view = view.clone();
                // Engine borders (from the workbook) override grid lines.
                let mut cell = div()
                    .absolute()
                    .top(px(*y))
                    .left(px(*x))
                    .w(px(*cw))
                    .h(px(*rh))
                    .bg(bg)
                    .border_color(grid_line);
                if st.border_top.is_some() {
                    cell = cell.border_t_1().border_color(
                        color_hex_to_style(&st.border_top.as_ref().unwrap().0)
                            .unwrap_or(C_GRID_LINE),
                    );
                } else {
                    cell = cell.border_t_0();
                }
                if st.border_bottom.is_some() {
                    cell = cell.border_b_1().border_color(
                        color_hex_to_style(&st.border_bottom.as_ref().unwrap().0)
                            .unwrap_or(C_GRID_LINE),
                    );
                } else {
                    cell = cell.border_b_1();
                }
                if st.border_left.is_some() {
                    cell = cell.border_l_1().border_color(
                        color_hex_to_style(&st.border_left.as_ref().unwrap().0)
                            .unwrap_or(C_GRID_LINE),
                    );
                } else {
                    cell = cell.border_l_0();
                }
                if st.border_right.is_some() {
                    cell = cell.border_r_1().border_color(
                        color_hex_to_style(&st.border_right.as_ref().unwrap().0)
                            .unwrap_or(C_GRID_LINE),
                    );
                } else {
                    cell = cell.border_r_1();
                }
                // Text container: alignment + font style.
                let mut text = div()
                    .w_full()
                    .h_full()
                    .px_1()
                    .flex()
                    .overflow_hidden()
                    .text_size(px(st.font_size.max(6) as f32))
                    .text_color(fg)
                    .font_weight(if st.bold {
                        FontWeight::BOLD
                    } else {
                        FontWeight::NORMAL
                    });
                if st.italic {
                    text = text.italic();
                }
                if st.underline {
                    text = text.underline();
                }
                text = match st.halign.as_str() {
                    "center" | "centerContinuous" | "distributed" | "justify" | "fill" => {
                        text.justify_center()
                    }
                    "right" => text.justify_end(),
                    _ => text.justify_start(),
                };
                text = match st.valign.as_str() {
                    "top" | "distributed" | "justify" => text.items_start(),
                    "center" => text.items_center(),
                    _ => text.items_end(),
                };
                if is_editing_anchor {
                    // Syntax-highlight the in-progress formula (batch 6).
                    cell = cell.child(text.child(render_highlighted(&display)));
                } else {
                    cell = cell.child(text.child(display));
                }
                // Fill handle: only on a single-cell selection anchor.
                if is_anchor && !self.read_only {
                    let [r1, c1, r2, c2] = self.wb.view().range;
                    if r1 == r2 && c1 == c2 {
                        let v_handle = view.clone();
                        cell = cell.child(
                            div()
                                .absolute()
                                .right(px(-1.0))
                                .bottom(px(-1.0))
                                .size(px(8.0))
                                .bg(C_FILL_HANDLE)
                                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                    v_handle.update(cx, |app, cx| {
                                        app.view_handle = Some(v_handle.clone());
                                        app.fill_drag = Some(FillDrag { r0: r, c0: c });
                                        window.focus(&app.focus.clone(), &mut *cx);
                                        cx.notify();
                                    });
                                }),
                        );
                    }
                }
                let v_right = view.clone();
                let v_drag = view.clone();
                let v_up_cell = view.clone();
                grid = grid.child(
                    cell.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        view.update(cx, |app, cx| {
                            app.view_handle = Some(view.clone());
                            // Floating panels (batch 8): while a toolbar dropdown
                            // or merge menu is open, grid clicks must not change
                            // the selection (gpui dispatches overlapping elements).
                            if app.drop_hit || app.toolbar_drop.is_some() || app.merge_menu {
                                app.drop_hit = false;
                                return;
                            }
                            // Clicking the grid closes the name-box dropdown
                            // (IronCalc FormulaBarMenu outside-click, batch 12).
                            app.name_drop = false;
                            // Reference mode (batch 6): while editing a formula,
                            // a single click inserts the cell reference instead
                            // of committing/navigating away.
                            //
                            // Batch 15 fix: this must only apply while a formula
                            // is actually being composed. Previously any live
                            // editing session (double-click, F2 or a formula-bar
                            // click) turned every later single click into a
                            // reference insert, so plain navigation glued the
                            // addresses into the buffer and a cell ended up
                            // containing e.g. "A1D8" while the user was not
                            // typing at all. Now a click outside a formula
                            // commit-and-navigates, like Excel.
                            if app.wb.editing.is_some() && ev.click_count == 1
                                && !ev.modifiers.shift && !ev.modifiers.control
                            {
                                let composing_formula = app
                                    .wb
                                    .editing
                                    .as_ref()
                                    .map(|ed| ed.text.trim_start().starts_with('='))
                                    .unwrap_or(false);
                                let same_cell =
                                    app.wb.view().row == r && app.wb.view().column == c;
                                if same_cell {
                                    // Clicking the cell being edited keeps the
                                    // editor open (Excel behaviour).
                                    window.focus(&app.focus.clone(), &mut *cx);
                                    cx.notify();
                                    return;
                                }
                                if composing_formula {
                                    let _ = app.wb.set_selected_cell(r, c);
                                    app.insert_reference(r, c);
                                    window.focus(&app.focus.clone(), &mut *cx);
                                    cx.notify();
                                    return;
                                }
                                // Plain edit: commit first (commit_edit writes
                                // through selected_cell), then fall through to
                                // the normal selection path below.
                                app.commit_edit();
                            }
                            // Format painter (batch 6, locked mode batch 10):
                            // clicking a target cell applies the snapshot;
                            // single-shot exits, locked mode keeps it on.
                            if let Some(fp) = app.format_painter.take() {
                                let _ = app.wb.set_selected_cell(r, c);
                                let _ = app.wb.apply_style_snapshot(r, c, &fp.style);
                                if fp.locked {
                                    app.format_painter = Some(fp);
                                    app.wb.status = Some("Format applied (locked: Esc to stop)".to_string());
                                } else {
                                    app.wb.status = Some("Format applied".to_string());
                                }
                            }
                            // VisiGrid order: double-click starts editing before
                            // shift-extend / ctrl-click are considered.
                            if ev.click_count >= 2 {
                                if ev.modifiers.shift {
                                    let _ = app.wb.area_selecting(r, c);
                                } else {
                                    let _ = app.wb.set_selected_cell(r, c);
                                }
                                app.begin_edit();
                                return;
                            }
                            if ev.modifiers.shift {
                                let _ = app.wb.area_selecting(r, c);
                            } else {
                                let _ = app.wb.set_selected_cell(r, c);
                                // VisiGrid-style drag multi-select: remember the
                                // anchor + press position; cell on_mouse_move
                                // extends the range only while pressed and past
                                // the Excel-style drag threshold (batch 9).
                                app.drag_select = Some((r, c));
                                app.drag_origin = Some((ev.position.x.into(), ev.position.y.into()));
                                app.grid_pressed = true;
                            }
                            if app.editor_mode != EditorMode::Edit {
                                app.editor_mode = EditorMode::Ready;
                            }
                            if ev.modifiers.control {
                                if let Some((target, _, internal)) = app.wb.link_at(r, c) {
                                    app.follow_link(&target, internal, cx);
                                    return;
                                }
                            }
                            window.focus(&app.focus.clone(), &mut *cx);
                            cx.notify();
                        });
                    })
                    .on_mouse_move(move |ev, window, cx| {
                        v_drag.update(cx, |app, cx| {
                            app.view_handle = Some(v_drag.clone());
                            if let Some((r0, c0)) = app.drag_select {
                                if (r, c) != (r0, c0) && app.grid_pressed {
                                    // Excel-style drag threshold: only start
                                    // extending after the pointer has moved
                                    // > 4px from the press position.
                                    let past = app.drag_origin.map_or(true, |(ox, oy)| {
                                        let dx: f32 = ev.position.x.into();
                                        let dy: f32 = ev.position.y.into();
                                        let d = (dx - ox) * (dx - ox) + (dy - oy) * (dy - oy);
                                        d > 4.0 * 4.0
                                    });
                                    if past {
                                        let _ = app.wb.area_selecting(r, c);
                                        cx.notify();
                                    }
                                }
                            }
                        });
                        let _ = window;
                    })
                    .on_mouse_up(MouseButton::Left, move |_ev, window, cx| {
                        v_up_cell.update(cx, |app, _cx| {
                            app.view_handle = Some(v_up_cell.clone());
                            app.drag_select = None;
                            app.drag_origin = None;
                            app.grid_pressed = false;
                        });
                        let _ = window;
                    })
                    .on_mouse_down(MouseButton::Right, {
                        let v_ctx = v_right.clone();
                        move |ev, window, cx| {
                            v_ctx.update(cx, |app, cx| {
                                app.view_handle = Some(v_ctx.clone());
                                if app.read_only {
                                    return;
                                }
                                if !app.in_selection(r, c) {
                                    let _ = app.wb.set_selected_cell(r, c);
                                }
                                app.grid_menu = Some(GridMenu {
                                    x: ev.position.x.into(),
                                    y: ev.position.y.into(),
                                });
                                app.grid_menu_kind = Some(GridMenuKind::Cell { row: r, col: c });
                                cx.notify();
                            });
                            let _ = window;
                        }
                    }),
                );
            }
        }

        // Formula helper popup (IronCalc `FormulaHelper` parity, batch 21):
        // the name list while typing a name, the signature card inside a call.
        // Both hang under the cell being edited, like the webapp's helper.
        if let Some(cp) = &self.completion {
            let cell = self.wb.view();
            let xw = cols
                .iter()
                .find(|(c, _, _)| *c == cell.column)
                .map(|(_, x, w)| (*x, *w));
            let yh = rows
                .iter()
                .find(|(r, _, _)| *r == cell.row)
                .map(|(_, y, h)| (*y, *h));
            // Cards hang just under the edited cell; when they would run off
            // the bottom edge they flip above it (the webapp scrolls, we keep
            // the whole card visible).
            let win_h: f32 = window.fully_visible_bounds().size.height.into();
            let est_h = match cp {
                Completion::List { names, .. } => 40.0 * names.len() as f32 + 90.0,
                Completion::Detail { .. } => 480.0,
            };
            let (pop_x, mut pop_y) = match (xw, yh) {
                (Some((x, _)), Some((y, h))) => (x, y + h + 6.0),
                _ => (2.0, 2.0),
            };
            if pop_y + est_h + 8.0 > win_h {
                pop_y = yh
                    .map(|(y, _)| (y - est_h - 4.0).max(2.0))
                    .unwrap_or(2.0);
            }

            match cp {
                Completion::List {
                    names,
                    prefix,
                    selected,
                    ..
                } => {
                    let items = names.clone();
                    let prefix = prefix.clone();
                    let selected = *selected;
                    let mut panel = div()
                        .absolute()
                        .top(px(pop_y))
                        .left(px(pop_x))
                        .w(px(250.0))
                        .bg(C_PANEL_BG)
                        .border_1()
                        .border_color(C_BORDER)
                        .rounded_md()
                        .shadow_md()
                        .overflow_hidden()
                        .py_1()
                        // Clicks inside the card must not fall through to the
                        // grid's own hit-testing.
                        .on_mouse_down(MouseButton::Left, move |_ev, _window, cx| {
                            cx.stop_propagation();
                        });
                    for (idx, item) in items.iter().enumerate() {
                        let rest = item
                            .get(prefix.len()..)
                            .unwrap_or_default()
                            .to_string();
                        let head = prefix.clone();
                        let v_hover = view.clone();
                        let v_click = view.clone();
                        let row = div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .px_2()
                            .py_0p5()
                            .bg(if idx == selected { C_HOVER_BG } else { C_PANEL_BG })
                            .text_size(px(12.))
                            .on_mouse_move(move |_ev, _window, cx| {
                                v_hover.update(cx, |app, cx| {
                                    if let Some(Completion::List { selected, .. }) = &mut app.completion
                                    {
                                        if *selected != idx {
                                            *selected = idx;
                                            cx.notify();
                                        }
                                    }
                                });
                            })
                            .on_mouse_down(MouseButton::Left, move |_ev, _window, cx| {
                                cx.stop_propagation();
                                v_click.update(cx, |app, cx| {
                                    if let Some(Completion::List { selected, .. }) = &mut app.completion
                                    {
                                        *selected = idx;
                                    }
                                    app.insert_completion();
                                    cx.notify();
                                });
                            })
                            .child(
                                div()
                                    .text_color(C_TEXT)
                                    .font_weight(FontWeight::BOLD)
                                    .child(head),
                            )
                            .child(div().text_color(C_MUTED).child(rest));
                        // Only the highlighted row carries the description,
                        // exactly like the webapp's list.
                        let desc = if idx == selected {
                            formula_helper::lookup(item)
                                .map(|info| formula_helper::first_sentence(info.description).to_string())
                                .filter(|text| !text.is_empty())
                        } else {
                            None
                        };
                        panel = panel.child(match desc {
                            Some(text) => div()
                                .flex()
                                .flex_col()
                                .bg(C_HOVER_BG)
                                .child(row)
                                .child(
                                    div()
                                        .px_2()
                                        .pb_1()
                                        .text_size(px(11.))
                                        .text_color(C_MUTED)
                                        .child(text),
                                ),
                            None => row,
                        });
                    }
                    grid = grid.child(panel);
                }
                Completion::Detail { name, active } => {
                    let info = formula_helper::lookup(name);
                    let args = info
                        .map(|info| formula_helper::signature_args(info, *active))
                        .unwrap_or_default();
                    let desc = info
                        .map(|info| info.description.to_string())
                        .unwrap_or_default();
                    let examples: Vec<String> = info
                        .map(|info| info.examples.iter().map(|s| s.to_string()).collect())
                        .unwrap_or_default();
                    let docs = info.and_then(|info| formula_helper::docs_url(info.name, info.category));
                    let collapsed = self.helper_collapsed;
                    let title = name.clone();

                    let mut header = div()
                        .flex()
                        .flex_row()
                        .items_start()
                        .justify_between();
                    let mut sig = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_wrap()
                        .gap_x_1()
                        .text_size(px(12.));
                    sig = sig.child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(C_TEXT)
                            .child(title),
                    );
                    sig = sig.child(div().text_color(C_MUTED).child("("));
                    for (idx, arg) in args.iter().enumerate() {
                        if idx > 0 {
                            sig = sig.child(div().text_color(C_MUTED).child(", "));
                        }
                        sig = sig.child(
                            div()
                                .px_0p5()
                                .rounded_sm()
                                .text_color(if arg.active { C_TEXT } else { C_MUTED })
                                .bg(if arg.active {
                                    C_SELECT_BG
                                } else {
                                    C_PANEL_BG
                                })
                                .font_weight(if arg.active {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .child(arg.label.clone()),
                        );
                    }
                    sig = sig.child(div().text_color(C_MUTED).child(")"));
                    header = header.child(sig);

                    // Collapse toggle: the card shrinks to its signature line.
                    let v_toggle = view.clone();
                    header = header.child(
                        div()
                            .px_1()
                            .rounded_sm()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .on_mouse_down(MouseButton::Left, move |_ev, _window, cx| {
                                cx.stop_propagation();
                                v_toggle.update(cx, |app, cx| {
                                    app.helper_collapsed = !app.helper_collapsed;
                                    cx.notify();
                                });
                            })
                            .child(if collapsed { "▸" } else { "▾" }),
                    );

                    let mut panel = div()
                        .absolute()
                        .top(px(pop_y))
                        .left(px(pop_x))
                        .w(px(340.0))
                        .flex()
                        .flex_col()
                        .gap_y_1p5()
                        .bg(C_PANEL_BG)
                        .border_1()
                        .border_color(C_BORDER)
                        .rounded_md()
                        .shadow_md()
                        .px_3()
                        .py_2()
                        .on_mouse_down(MouseButton::Left, move |_ev, _window, cx| {
                            cx.stop_propagation();
                        })
                        .child(header);

                    if !collapsed {
                        panel = panel.child(
                            div()
                                .text_size(px(11.5))
                                .text_color(C_MUTED)
                                .child(desc),
                        );
                        if let Some(url) = docs {
                            let v_link = view.clone();
                            panel = panel.child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_x_1()
                                    .text_size(px(11.5))
                                    .text_color(C_SELECT_BORDER)
                                    .on_mouse_down(MouseButton::Left, move |_ev, _window, cx| {
                                        cx.stop_propagation();
                                        open_docs_url(&url);
                                        v_link.update(cx, |_, cx| cx.notify());
                                    })
                                    .child("Read more")
                                    .child("↗"),
                            );
                        }
                        if !examples.is_empty() {
                            panel = panel.child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(C_MUTED)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Examples"),
                            );
                            for example in examples {
                                panel = panel.child(
                                    div()
                                        .px_2()
                                        .py_1()
                                        .rounded_sm()
                                        .bg(C_HEADER_BG)
                                        .text_size(px(11.))
                                        .text_color(C_TEXT)
                                        .child(example),
                                );
                            }
                        }
                    }
                    grid = grid.child(panel);
                }
            }
        }

        // Grid-level mouse handling: live fill-drag feedback and the
        // fill-handle mouse-up (autofill).
        let v_grid = view.clone();
        let v_up = view.clone();
        grid = grid
            .on_mouse_move(move |ev, window, cx| {
                v_grid.update(cx, |app, cx| {
                    app.view_handle = Some(v_grid.clone());
                    if app.fill_drag.is_some() {
                        cx.notify();
                    }
                    let changed = app.update_link_hover(window, ev.position.x.into(), ev.position.y.into());
                    if changed {
                        cx.notify();
                    }
                    // Batch 9: drag auto-scroll (VisiGrid drag_autoscroll.rs).
                    // While a selection/fill drag is active and the pointer is
                    // past the grid body's edge, scroll toward it and extend
                    // the selection to the row/column that scrolled into view.
                    if app.grid_pressed && (app.drag_select.is_some() || app.fill_drag.is_some()) {
                        let b = window.fully_visible_bounds();
                        let win_w: f32 = b.size.width.into();
                        let win_h: f32 = b.size.height.into();
                        let drawer_w = if app.drawer.is_some() {
                            app.drawer_width as f32
                        } else {
                            0.0
                        };
                        // Grid body in window coords: col A starts at x=92,
                        // row 1 at y=148 (grid container 46,24 + cell 46,24
                        // below GRID_TOP); bottom band is tabs + status.
                        let origin = (92.0, 148.0);
                        let size = (
                            (win_w - 92.0 - drawer_w).max(1.0),
                            (win_h - 148.0 - (TABS_H + STATUS_H)).max(1.0),
                        );
                        let (d_rows, d_cols) = autoscroll_step(
                            (ev.position.x.into(), ev.position.y.into()),
                            origin,
                            size,
                        );
                        if d_rows != 0 || d_cols != 0 {
                            let v = app.wb.view();
                            let _ = app.wb.scroll_to(v.top_row + d_rows, v.left_column + d_cols);
                            if let Some((r0, c0)) = app.drag_select {
                                let rows = app.visible_rows(window);
                                let cols = app.visible_columns(window);
                                let edge_row = if d_rows > 0 {
                                    rows.last().map(|(r, _, _)| *r)
                                } else if d_rows < 0 {
                                    rows.first().map(|(r, _, _)| *r)
                                } else {
                                    None
                                };
                                let edge_col = if d_cols > 0 {
                                    cols.last().map(|(c, _, _)| *c)
                                } else if d_cols < 0 {
                                    cols.first().map(|(c, _, _)| *c)
                                } else {
                                    None
                                };
                                let tr = edge_row.unwrap_or(r0);
                                let tc = edge_col.unwrap_or(c0);
                                let _ = app.wb.area_selecting(tr, tc);
                            }
                            cx.notify();
                        }
                    }
                });
                let _ = window;
            })
            .capture_any_mouse_up(move |ev, window, cx| {
                v_up.update(cx, |app, cx| {
                    app.view_handle = Some(v_up.clone());
                    app.drag_select = None;
                    app.drag_origin = None;
                    app.grid_pressed = false;
                    app.row_header_drag = None;
                    app.col_header_drag = None;
                    if let Some(fd) = app.fill_drag.take() {
                        // Grid origin in window coordinates: the grid is
                        // directly below the menu bar and the formula bar.
                        let gx = f32::from(ev.position.x);
                        let gy = f32::from(ev.position.y) - GRID_TOP;
                        if let Some(r) = app.row_at_y(gy) {
                            if r != fd.r0 {
                                let _ = app.wb.auto_fill_rows(r);
                            }
                        } else if let Some(c) = app.col_at_x(gx) {
                            if c != fd.c0 {
                                let _ = app.wb.auto_fill_cols(c);
                            }
                        }
                        cx.notify();
                    }
                });
                let _ = window;
            });

        grid
    }
}

/// Opens a function's docs page in the system browser — the detail card's
/// "Read more" link (IronCalc links to docs.ironcalc.com).
fn open_docs_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}
