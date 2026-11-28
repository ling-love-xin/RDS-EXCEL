//! Dialogs: find/replace, command palette, CF, names, link
//! (split from app.rs).
use super::*;
use super::types::*;
use gpui_kit::*;

impl AppView {
    pub(super) fn render_find_dialog(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(fs) = &self.find_state else {
            return div();
        };
        let q = fs.query.clone();
        let rp = fs.replace.clone();
        let input = fs.input;
        let v_q = view.clone();
        let v_r = view.clone();
        let v_fn = view.clone();
        let v_re = view.clone();
        let v_all = view.clone();
        let v_cl = view.clone();
        let dlg = div()
            .absolute()
            .top(px(GRID_TOP + 4.0))
            .right(px(20.0))
            .w(px(340.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .p_2()
            .flex().flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .font_weight(FontWeight::BOLD)
                    .child("Find & Replace"),
            )
            .child(
                div()
                    .h(px(26.))
                    .px_2()
                    .border_1()
                    .border_color(if matches!(input, FindInput::Query) {
                        C_SELECT_BORDER
                    } else {
                        C_BORDER
                    })
                    .bg(C_WHITE)
                    .text_size(px(13.))
                    .text_color(C_TEXT)
                    .child(if q.is_empty() { "Find…".to_string() } else { q })
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_q.update(cx, |app, cx| {
                            app.view_handle = Some(v_q.clone());
                            if let Some(f) = &mut app.find_state {
                                f.input = FindInput::Query;
                            }
                            cx.notify();
                        });
                        let _ = window;
                    }),
            )
            .child(
                div()
                    .h(px(26.))
                    .px_2()
                    .border_1()
                    .border_color(if matches!(input, FindInput::Replace) {
                        C_SELECT_BORDER
                    } else {
                        C_BORDER
                    })
                    .bg(C_WHITE)
                    .text_size(px(13.))
                    .text_color(C_TEXT)
                    .child(if rp.is_empty() { "Replace with…".to_string() } else { rp })
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_r.update(cx, |app, cx| {
                            app.view_handle = Some(v_r.clone());
                            if let Some(f) = &mut app.find_state {
                                f.input = FindInput::Replace;
                            }
                            cx.notify();
                        });
                        let _ = window;
                    }),
            )
            .child(
                div()
                    .flex().flex_row()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Find Next")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_fn.update(cx, |app, cx| {
                                    app.view_handle = Some(v_fn.clone());
                                    app.find_next();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Replace")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_re.update(cx, |app, cx| {
                                    app.view_handle = Some(v_re.clone());
                                    app.replace_current();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("All")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_all.update(cx, |app, cx| {
                                    app.view_handle = Some(v_all.clone());
                                    app.replace_all();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Close")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_cl.update(cx, |app, cx| {
                                    app.view_handle = Some(v_cl.clone());
                                    app.close_find();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        dlg
    }

    /// Command palette overlay (VisiGrid-style, Ctrl+K).
    pub(super) fn render_command_palette(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(cp) = &self.command_palette else {
            return div();
        };
        let q = cp.query.to_lowercase();
        let items: Vec<_> = self
            .palette_commands()
            .into_iter()
            .filter(|(label, _)| label.to_lowercase().contains(&q))
            .collect();
        let selected = cp.selected.min(items.len().saturating_sub(1));
        let q = cp.query.clone();
        let mut panel = div()
            .absolute()
            .top(px(72.0))
            .left(px(120.0))
            .w(px(340.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();
        panel = panel.child(
            div()
                .px_2()
                .py_1()
                .border_b_1()
                .border_color(C_BORDER)
                .text_size(px(13.))
                .text_color(C_TEXT)
                .child(if q.is_empty() {
                    "Type a command…".to_string()
                } else {
                    q
                }),
        );
        if items.is_empty() {
            panel = panel.child(
                div()
                    .px_2()
                    .py_0p5()
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("No matching commands"),
            );
        }
        for (idx, (label, _)) in items.iter().take(12).enumerate() {
            let v = view.clone();
            let idx_owned = idx;
            panel = panel.child(
                div()
                    .px_2()
                    .py_0p5()
                    .bg(if idx == selected {
                        C_HOVER_BG
                    } else {
                        C_PANEL_BG
                    })
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(label.clone())
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v.update(cx, |app, cx| {
                            app.view_handle = Some(v.clone());
                            app.run_palette_at(idx_owned, &mut *cx);
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
        }
        panel
    }

    /// Conditional-formatting dialog (batch 4), shown inside the right drawer.
    pub(super) fn render_cf_dialog(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(_p) = &self.cf_panel else {
            return div();
        };
        let rule_type = self.cf_rule_type_name();
        let operator = self.cf_operator_name();
        let value = self.cf_panel.as_ref().map(|p| p.value.clone()).unwrap_or_default();
        let range = self.wb.selection_status();
        let rules = self.wb.cf_rules();
        // Live match counter (VisiGrid "match counts"): counts cells in the
        // current selection that match the rule as typed. Skipped for huge
        // ranges to keep typing responsive.
        let (cf_count, cf_count_known) = {
            let v = value.trim();
            let [r1, c1, r2, c2] = self.wb.view().range;
            let n_cells = ((r2 - r1 + 1).max(0) as usize) * ((c2 - c1 + 1).max(0) as usize);
            if v.is_empty() || n_cells > 5000 {
                (0usize, false)
            } else {
                let (t, o) = self.pending_cf_params();
                (self.wb.cf_preview_count(&t, &o, v, r1, c1, r2, c2), true)
            }
        };
        let v_rt = view.clone();
        let v_op = view.clone();
        let v_add = view.clone();
        let v_clr = view.clone();
        let mut dlg = div()
            .w_full()
            .flex().flex_col()
            .gap_1();
        dlg = dlg
            .child(
                div()
                    .flex().flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Type"),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(rule_type)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_rt.update(cx, |app, cx| {
                                    app.view_handle = Some(v_rt.clone());
                                    if let Some(p) = &mut app.cf_panel {
                                        p.rule_type = (p.rule_type + 1) % 10;
                                        p.operator = 0;
                                    }
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Range"),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(range.clone()),
                    ),
            )
            .child(
                div()
                    .flex().flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Op"),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(operator)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_op.update(cx, |app, cx| {
                                    app.view_handle = Some(v_op.clone());
                                    if let Some(p) = &mut app.cf_panel {
                                        let max = if p.rule_type == 0 { 6 } else { 4 };
                                        p.operator = (p.operator + 1) % max;
                                    }
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Value"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h(px(24.))
                            .px_2()
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_SELECT_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(if value.is_empty() { "…".to_string() } else { value }),
                    ),
            )
            .child(
                div()
                    .flex().flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Fill"),
                    )
                    .child(render_color_strip(&self.cf_panel, true, view.clone()))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Font"),
                    )
                    .child(render_color_strip(&self.cf_panel, false, view.clone())),
            )
            .child(
                div()
                    .flex().flex_row()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Add Rule")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_add.update(cx, |app, cx| {
                                    app.view_handle = Some(v_add.clone());
                                    app.add_cf_rule();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Clear All")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_clr.update(cx, |app, cx| {
                                    app.view_handle = Some(v_clr.clone());
                                    app.clear_cf_rules();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                div()
                    .flex().flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("Matches"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(if cf_count_known && cf_count > 0 { C_TEXT } else { C_MUTED })
                            .child(if !cf_count_known {
                                "— (large range)".to_string()
                            } else {
                                format!("{cf_count} cell(s)")
                            }),
                    ),
            )
                    .child(div().flex_1()),
            );
        dlg = dlg.child(
            div()
                .text_size(px(11.))
                .text_color(C_MUTED)
                .child(format!("{} rule(s)", rules.len())),
        );
        for r in rules {
            let v_del = view.clone();
            let v_up = view.clone();
            let v_dn = view.clone();
            let idx = r.index as u32;
            let mut row = div()
                .flex().flex_row()
                .items_center()
                .gap_1()
                .px_1()
                .py_0p5()
                .hover(|s| s.bg(C_HOVER_BG))
                .child(
                    div()
                        .w(px(70.))
                        .text_size(px(11.))
                        .text_color(C_MUTED)
                        .child(format!("{}:{}", r.kind, r.range)),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.))
                        .text_color(C_TEXT)
                        .child(r.detail.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(C_MUTED)
                        .child(format!("P{}", r.priority)),
                );
            row = row
                .child(
                    div()
                        .px_1()
                        .text_size(px(12.))
                        .text_color(C_MUTED)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child("↑")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_up.update(cx, |app, cx| {
                                app.view_handle = Some(v_up.clone());
                                let _ = app.wb.raise_cf_priority(idx);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(12.))
                        .text_color(C_MUTED)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child("↓")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_dn.update(cx, |app, cx| {
                                app.view_handle = Some(v_dn.clone());
                                let _ = app.wb.lower_cf_priority(idx);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(12.))
                        .text_color(C_MUTED)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child("✕")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_del.update(cx, |app, cx| {
                                app.view_handle = Some(v_del.clone());
                                app.delete_cf_rule(idx);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            dlg = dlg.child(row);
        }
        dlg
    }

    /// Defined-name manager dialog (batch 4).
    /// Name-manager dialog (batch 4), shown inside the right drawer.
    pub(super) fn render_names_dialog(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(p) = &self.names_panel else {
            return div();
        };
        let name = p.name.clone();
        let formula = p.formula.clone();
        let input = p.input;
        let v_n = view.clone();
        let v_f = view.clone();
        let v_add = view.clone();
        let names = self.wb.named_ranges();
        let mut dlg = div()
            .w_full()
            .flex().flex_col()
            .gap_1()
            .child(
                div()
                    .h(px(24.))
                    .px_2()
                    .border_1()
                    .border_color(if input == 0 { C_SELECT_BORDER } else { C_BORDER })
                    .bg(C_WHITE)
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(if name.is_empty() { "Name (e.g. TaxRate)".to_string() } else { name })
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_n.update(cx, |app, cx| {
                            app.view_handle = Some(v_n.clone());
                            if let Some(p) = &mut app.names_panel {
                                p.input = 0;
                            }
                            cx.notify();
                        });
                        let _ = window;
                    }),
            )
            .child(
                div()
                    .h(px(24.))
                    .px_2()
                    .border_1()
                    .border_color(if input == 1 { C_SELECT_BORDER } else { C_BORDER })
                    .bg(C_WHITE)
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(if formula.is_empty() {
                        "Refers to (e.g. =$A$1:$B$5)".to_string()
                    } else {
                        formula
                    })
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_f.update(cx, |app, cx| {
                            app.view_handle = Some(v_f.clone());
                            if let Some(p) = &mut app.names_panel {
                                p.input = 1;
                            }
                            cx.notify();
                        });
                        let _ = window;
                    }),
            )
            .child(
                div()
                    .flex().flex_row()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Add")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_add.update(cx, |app, cx| {
                                    app.view_handle = Some(v_add.clone());
                                    app.add_named_range();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(div().flex_1()),
            );
        if names.is_empty() {
            dlg = dlg.child(
                div()
                    .text_size(px(11.))
                    .text_color(C_MUTED)
                    .child("No defined names yet"),
            );
        }
        for (n, scope, f) in names {
            let v_del = view.clone();
            let row = div()
                .flex().flex_row()
                .items_center()
                .gap_1()
                .px_1()
                .py_0p5()
                .hover(|s| s.bg(C_HOVER_BG))
                .child(
                    div()
                        .w(px(90.))
                        .text_size(px(11.))
                        .text_color(C_TEXT)
                        .child(n.clone()),
                )
                .child(
                    div()
                        .w(px(40.))
                        .text_size(px(11.))
                        .text_color(C_MUTED)
                        .child(scope.map(|s| s.to_string()).unwrap_or_default()),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.))
                        .text_color(C_TEXT)
                        .child(f.clone()),
                )
                .child(
                    div()
                        .px_1()
                        .text_size(px(12.))
                        .text_color(C_MUTED)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child("✕")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            let n_owned = n.clone();
                            v_del.update(cx, |app, cx| {
                                app.view_handle = Some(v_del.clone());
                                app.delete_named_range(&n_owned);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            dlg = dlg.child(row);
        }
        dlg
    }

    /// Hyperlink dialog (batch 4).
    pub(super) fn render_link_dialog(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(p) = &self.link_panel else {
            return div();
        };
        let target = p.target.clone();
        let label = p.label.clone();
        let input = p.input;
        let existing = self.wb.link_info();
        let v_t = view.clone();
        let v_l = view.clone();
        let v_set = view.clone();
        let v_del = view.clone();
        let v_cl = view.clone();
        let dlg = div()
            .absolute()
            .top(px(GRID_TOP + 4.0))
            .right(px(20.0))
            .w(px(340.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .p_2()
            .flex().flex_col()
            .gap_1()
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Hyperlink — {}", self.wb.selection_ref())),
            )
            .child(
                div()
                    .h(px(24.))
                    .px_2()
                    .border_1()
                    .border_color(if input == 0 { C_SELECT_BORDER } else { C_BORDER })
                    .bg(C_WHITE)
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(if target.is_empty() {
                        "URL / location (e.g. https://… or Sheet2!A1)".to_string()
                    } else {
                        target
                    })
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_t.update(cx, |app, cx| {
                            app.view_handle = Some(v_t.clone());
                            if let Some(p) = &mut app.link_panel {
                                p.input = 0;
                            }
                            cx.notify();
                        });
                        let _ = window;
                    }),
            )
            .child(
                div()
                    .h(px(24.))
                    .px_2()
                    .border_1()
                    .border_color(if input == 1 { C_SELECT_BORDER } else { C_BORDER })
                    .bg(C_WHITE)
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(if label.is_empty() {
                        "Display text (optional)".to_string()
                    } else {
                        label
                    })
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_l.update(cx, |app, cx| {
                            app.view_handle = Some(v_l.clone());
                            if let Some(p) = &mut app.link_panel {
                                p.input = 1;
                            }
                            cx.notify();
                        });
                        let _ = window;
                    }),
            )
            .child(
                div()
                    .flex().flex_row()
                    .gap_1()
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Set")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_set.update(cx, |app, cx| {
                                    app.view_handle = Some(v_set.clone());
                                    app.set_link_now();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Remove")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_del.update(cx, |app, cx| {
                                    app.view_handle = Some(v_del.clone());
                                    app.delete_link_now();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("Close")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_cl.update(cx, |app, cx| {
                                    app.view_handle = Some(v_cl.clone());
                                    app.link_panel = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(C_MUTED)
                    .child(if let Some((t, _)) = existing {
                        format!("Current: {t}")
                    } else {
                        "No link on this cell".to_string()
                    }),
            );
        dlg
    }

    // -----------------------------------------------------------------------
    // Batch 5: IronCalc-style single-row icon toolbar
    // -----------------------------------------------------------------------

}
