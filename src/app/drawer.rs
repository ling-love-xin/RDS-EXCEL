//! Right drawer, context menus, alert, prompt and name drop
//! (split from app.rs).
use super::*;
use super::types::*;
use gpui_kit::*;

impl AppView {
    pub(super) fn render_drawer(&self, _window: &mut Window, view: Entity<AppView>) -> impl IntoElement {
        let Some(kind) = self.drawer else {
            return div();
        };
        let v_close = view.clone();
        let v_rz = view.clone();
        let title = kind.title();
        let mut panel = div()
            .flex_none()
            .w(px(self.drawer_width as f32))
            .h_full()
            .relative()
            .flex().flex_col()
            .bg(C_PANEL_BG)
            .border_l_1()
            .border_color(C_BORDER)
            .child(
                div()
                    .flex().flex_row()
                    .items_center()
                    .h(px(36.))
                    .px_2()
                    .gap_1()
                    .border_b_1()
                    .border_color(C_BORDER)
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(C_TEXT)
                            .child(title),
                    )
                    .child(
                        div()
                            .px_1p5()
                            .rounded_md()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(13.))
                            .text_color(C_MUTED)
                            .child("✕")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_close.update(cx, |app, cx| {
                                    app.view_handle = Some(v_close.clone());
                                    app.drawer = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        let content: AnyElement = match kind {
            DrawerKind::ConditionalFormatting => {
                self.render_cf_dialog(view.clone()).into_any_element()
            }
            DrawerKind::NamedRanges => self.render_names_dialog(view.clone()).into_any_element(),
            DrawerKind::NamedStyles => {
                self.render_named_styles_content(view.clone()).into_any_element()
            }
            DrawerKind::Themes => {
                self.render_themes_content(view.clone(), _window.appearance()).into_any_element()
            }
            DrawerKind::RegionalSettings => {
                self.render_regional_settings_content(view.clone()).into_any_element()
            }
            DrawerKind::Inspector => self.render_inspector_content(view.clone()).into_any_element(),
        };
        panel = panel
            .child(div().flex_1().p_2().child(content))
            .child(
                div()
                    .absolute()
                    .left(px(-4.0))
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .w(px(8.0))
                    .hover(|s| s.bg(C_HOVER_BG))
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_rz.update(cx, |app, cx| {
                            app.view_handle = Some(v_rz.clone());
                            app.drawer_resizing = true;
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
        panel
    }

    pub(super) fn render_named_styles_content(&self, view: Entity<AppView>) -> impl IntoElement {
        let custom = self.wb.named_styles();
        let builtins = self.wb.builtin_named_styles();
        let mut panel = div().flex().flex_col().gap_1();

        // "New Cell Style": copies the selected cell's formatting.
        let v_new = view.clone();
        panel = panel.child(
            div()
                .px_2()
                .py_1()
                .flex().flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .px_2()
                        .py_0p5()
                        .bg(C_WHITE)
                        .border_1()
                        .border_color(C_BORDER)
                        .text_size(px(12.))
                        .text_color(C_TEXT)
                        .child("＋ New from selection")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_new.update(cx, |app, cx| {
                                app.view_handle = Some(v_new.clone());
                                app.open_style_panel();
                                cx.notify();
                            });
                            let _ = window;
                        }),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(C_MUTED)
                        .child("copies the selected cell's format"),
                ),
        );

        // Inline name box (create or rename).
        if let Some(p) = &self.style_panel {
            let v_ok = view.clone();
            let v_cancel = view.clone();
            let label = if p.target.is_some() { "Rename" } else { "Create" };
            panel = panel.child(
                div()
                    .px_2()
                    .py_1()
                    .flex().flex_col()
                    .gap_1()
                    .border_1()
                    .border_color(C_BORDER)
                    .child(
                        div()
                            .flex().flex_row()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .px_2()
                                    .py_0p5()
                                    .bg(C_WHITE)
                                    .border_1()
                                    .border_color(C_BORDER)
                                    .text_size(px(12.))
                                    .text_color(C_TEXT)
                                    .child(if p.name.is_empty() {
                                        "style name…".to_string()
                                    } else {
                                        p.name.clone()
                                    }),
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
                                    .child(label)
                                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                        v_ok.update(cx, |app, cx| {
                                            app.view_handle = Some(v_ok.clone());
                                            app.commit_style_name();
                                            cx.notify();
                                        });
                                        let _ = window;
                                    }),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .text_size(px(11.))
                                    .text_color(C_MUTED)
                                    .child("✕")
                                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                        v_cancel.update(cx, |app, cx| {
                                            app.view_handle = Some(v_cancel.clone());
                                            app.style_panel = None;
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
                            .child("Enter to confirm · Esc to cancel"),
                    ),
            );
        }

        panel = panel.child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.))
                .text_color(C_MUTED)
                .child("Custom styles (click a name to apply)"),
        );
        if custom.is_empty() {
            panel = panel.child(
                div()
                    .px_2()
                    .py_0p5()
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("(no custom styles yet)"),
            );
        }
        for name in custom {
            let v = view.clone();
            let v_pen = view.clone();
            let v_del = view.clone();
            let name_owned = name.clone();
            let pen_name = name.clone();
            let del_name = name.clone();
            panel = panel.child(
                div()
                    .px_2()
                    .py_0p5()
                    .flex().flex_row()
                    .items_center()
                    .hover(|s| s.bg(C_HOVER_BG))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .text_color(C_TEXT)
                            .child(name)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.apply_named_style(&name_owned);
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .w(px(22.0))
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("✎")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_pen.update(cx, |app, cx| {
                                    app.view_handle = Some(v_pen.clone());
                                    app.rename_style_panel(&pen_name);
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    )
                    .child(
                        div()
                            .w(px(22.0))
                            .text_size(px(11.))
                            .text_color(C_MUTED)
                            .child("✕")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_del.update(cx, |app, cx| {
                                    app.view_handle = Some(v_del.clone());
                                    app.delete_style(&del_name);
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        }

        panel = panel.child(
            div()
                .px_2()
                .py_1()
                .text_size(px(11.))
                .text_color(C_MUTED)
                .child("Built-in styles"),
        );
        let mut builtin_grid = div().flex().flex_col().gap_0p5();
        for name in builtins {
            let v = view.clone();
            let name_owned = name.clone();
            builtin_grid = builtin_grid.child(
                div()
                    .px_2()
                    .py_0p5()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .hover(|s| s.bg(C_HOVER_BG))
                    .child(name)
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v.update(cx, |app, cx| {
                            app.view_handle = Some(v.clone());
                            app.apply_named_style(&name_owned);
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
        }
        panel.child(builtin_grid)
    }

    pub(super) fn render_themes_content(
        &self,
        view: Entity<AppView>,
        appearance: gpui::WindowAppearance,
    ) -> impl IntoElement {
        let current = self.wb.theme_name();
        let system_label = match appearance {
            gpui::WindowAppearance::Dark => "System (Dark)",
            _ => "System (Light)",
        };
        let mut panel = div().flex().flex_col().gap_1();
        panel = panel.child(
            div()
                .px_2()
                .py_0p5()
                .text_size(px(11.))
                .text_color(C_MUTED)
                .child(format!("Current: {current}")),
        );
        // VisiGrid "System": follow the OS dark/light appearance (batch 10).
        let v_sys = view.clone();
        let sys_sel = if self.theme_system { C_SELECT_BG } else { C_HOVER_BG };
        panel = panel.child(
            div()
                .px_2()
                .py_0p5()
                .flex().flex_row()
                .items_center()
                .gap_1()
                .bg(sys_sel)
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.))
                        .text_color(C_TEXT)
                        .child(system_label),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(C_MUTED)
                        .child("follows OS"),
                )
                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                    v_sys.update(cx, |app, cx| {
                        app.view_handle = Some(v_sys.clone());
                        app.theme_system = true;
                        // Apply the engine theme that matches the OS appearance.
                        let name = match appearance {
                            gpui::WindowAppearance::Dark => "Darks",
                            _ => "Office",
                        };
                        app.set_theme(name);
                        cx.notify();
                    });
                    let _ = window;
                }),
        );
        for (name, theme) in crate::engine::builtin_themes() {
            let v = view.clone();
            let name_owned = name.clone();
            let swatches = [
                theme.dk1, theme.lt1, theme.accent1, theme.accent2, theme.accent3,
                theme.accent4, theme.accent5, theme.accent6, theme.hlink,
            ];
            let mut row = div()
                .px_2()
                .py_0p5()
                .flex().flex_row()
                .items_center()
                .gap_1()
                .hover(|s| s.bg(C_HOVER_BG))
                .child(
                    div()
                        .w(px(60.))
                        .text_size(px(12.))
                        .text_color(C_TEXT)
                        .child(name.clone()),
                );
            for sw in swatches {
                let c = format!("#{}", &sw[2..]);
                row = row.child(
                    div()
                        .size(px(12.))
                        .rounded_sm()
                        .border_1()
                        .border_color(C_BORDER)
                        .bg(color_hex_to_style(&c).unwrap_or(C_PANEL_BG)),
                );
            }
            panel = panel.child(
                row.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        app.theme_system = false;
                        app.set_theme(&name_owned);
                        cx.notify();
                    });
                    let _ = window;
                }),
            );
        }
        panel
    }

    pub(super) fn render_regional_settings_content(&self, view: Entity<AppView>) -> impl IntoElement {
        let locale = self.wb.locale();
        let language = self.wb.language();
        let timezone = self.wb.timezone();
        let mut panel = div().flex().flex_col().gap_1();
        // Locale selector (cycles through supported locales).
        let supported = ironcalc::base::get_supported_locales();
        let v = view.clone();
        let next = {
            let idx = supported.iter().position(|l| l == &locale).unwrap_or(0);
            supported[(idx + 1) % supported.len()].clone()
        };
        let row = div()
            .flex().flex_row()
            .items_center()
            .gap_1()
            .px_2()
            .py_0p5()
            .hover(|s| s.bg(C_HOVER_BG))
            .child(
                div()
                    .w(px(90.))
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("Locale"),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(locale),
            );
        panel = panel.child(
            row.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v.update(cx, |app, cx| {
                    app.view_handle = Some(v.clone());
                    let _ = app.wb.set_locale(&next);
                    cx.notify();
                });
                let _ = window;
            }),
        );
        // Language selector (formula function names).
        let langs = [
            "en", "es", "fr", "de", "it", "pt", "nl", "ru", "ja", "zh",
        ];
        let next_lang = {
            let idx = langs.iter().position(|l| l == &language).unwrap_or(0);
            langs[(idx + 1) % langs.len()].to_string()
        };
        let v = view.clone();
        let row = div()
            .flex().flex_row()
            .items_center()
            .gap_1()
            .px_2()
            .py_0p5()
            .hover(|s| s.bg(C_HOVER_BG))
            .child(
                div()
                    .w(px(90.))
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("Language"),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(language),
            );
        panel = panel.child(
            row.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v.update(cx, |app, cx| {
                    app.view_handle = Some(v.clone());
                    let _ = app.wb.set_language(&next_lang);
                    cx.notify();
                });
                let _ = window;
            }),
        );
        // Timezone selector.
        let tzs = [
            "UTC",
            "Asia/Shanghai",
            "Asia/Tokyo",
            "Asia/Singapore",
            "Europe/London",
            "Europe/Paris",
            "America/New_York",
            "America/Los_Angeles",
            "Australia/Sydney",
        ];
        let next_tz = {
            let idx = tzs.iter().position(|t| t == &timezone).unwrap_or(0);
            tzs[(idx + 1) % tzs.len()].to_string()
        };
        let v = view.clone();
        let row = div()
            .flex().flex_row()
            .items_center()
            .gap_1()
            .px_2()
            .py_0p5()
            .hover(|s| s.bg(C_HOVER_BG))
            .child(
                div()
                    .w(px(90.))
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("Timezone"),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(timezone),
            );
        panel = panel.child(
            row.on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v.update(cx, |app, cx| {
                    app.view_handle = Some(v.clone());
                    let _ = app.wb.set_timezone(&next_tz);
                    cx.notify();
                });
                let _ = window;
            }),
        );        panel = panel.child(
            div()
                .px_2()
                .py_0p5()
                .text_size(px(11.))
                .text_color(C_MUTED)
                .child("Click a row to cycle its value. Applies immediately."),
        );
        panel
    }

    /// VisiGrid Cell Inspector (batch 10): a live snapshot of the selected
    /// cell — reference, type, value, formula, number format and style flags.
    pub(super) fn render_inspector_content(&self, _view: Entity<AppView>) -> impl IntoElement {
        let (row, col) = self.wb.selected_cell();
        let refname = format!("{}{}", crate::engine::column_name(col), row);
        let info = self.wb.inspect_cell(row, col);
        let mut flags = Vec::new();
        if info.bold {
            flags.push("Bold");
        }
        if info.italic {
            flags.push("Italic");
        }
        if info.underline {
            flags.push("Underline");
        }
        if info.merged {
            flags.push("Merged");
        }
        let mut panel = div().flex().flex_col().gap_1();
        panel = panel.child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::BOLD)
                .text_color(C_TEXT)
                .child(refname),
        );
        let kv = |k: String, v: String| {
            div()
                .flex()
                .flex_row()
                .gap_1()
                .child(
                    div()
                        .w(px(78.))
                        .text_size(px(11.))
                        .text_color(C_MUTED)
                        .child(k),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(11.))
                        .text_color(C_TEXT)
                        .child(v),
                )
        };
        panel = panel.child(kv("Type".to_string(), info.kind.clone()));
        panel = panel.child(kv("Value".to_string(), info.value.clone()));
        if info.formula.starts_with('=') {
            panel = panel.child(kv("Formula".to_string(), info.formula.clone()));
        }
        panel = panel.child(kv(
            "Number format".to_string(),
            if info.num_fmt.is_empty() {
                "General".to_string()
            } else {
                info.num_fmt.clone()
            },
        ));
        panel = panel.child(kv("Font".to_string(), info.font.clone()));
        panel = panel.child(kv(
            "Fill".to_string(),
            if info.fill.is_empty() {
                "None".to_string()
            } else {
                info.fill.clone()
            },
        ));
        panel = panel.child(kv("Alignment".to_string(), info.align.clone()));
        panel = panel.child(kv("Wrap text".to_string(), info.wrap.to_string()));
        panel = panel.child(kv(
            "Style".to_string(),
            if flags.is_empty() {
                "None".to_string()
            } else {
                flags.join(" | ")
            },
        ));
        panel = panel.child(
            div()
                .pt_1()
                .text_size(px(10.5))
                .text_color(C_MUTED)
                .child("Updates as the selection moves."),
        );
        panel
    }

    // -----------------------------------------------------------------------
    // Batch 5: grid context menu (cell / column / row)
    // -----------------------------------------------------------------------

    pub(super) fn render_grid_menu(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(menu) = &self.grid_menu else {
            return div();
        };
        let Some(kind) = &self.grid_menu_kind else {
            return div();
        };
        let x = menu.x as f32;
        let y = menu.y as f32;
        let mut panel = div()
            .absolute()
            .top(px(y))
            .left(px(x))
            .w(px(200.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();
        match *kind {
            GridMenuKind::Cell { row, col } => {
                for (label, action) in [
                    ("Cut", Some(Box::new(|a: &mut AppView, cx: &mut App| a.cut(cx)) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Copy", Some(Box::new(|a: &mut AppView, cx: &mut App| a.copy(cx)) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Paste", Some(Box::new(|a: &mut AppView, cx: &mut App| a.paste(cx)) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Insert Row", Some(Box::new(|a: &mut AppView, _: &mut App| a.insert_row()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Insert Column", Some(Box::new(|a: &mut AppView, _: &mut App| a.insert_column()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Delete Row", Some(Box::new(|a: &mut AppView, _: &mut App| a.delete_row()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Delete Column", Some(Box::new(|a: &mut AppView, _: &mut App| a.delete_column()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Clear Contents", Some(Box::new(|a: &mut AppView, _: &mut App| {
                        let _ = a.wb.clear_selection();
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Clear Formats", Some(Box::new(|a: &mut AppView, _: &mut App| a.clear_formatting()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Format Cells…", Some(Box::new(|a: &mut AppView, _: &mut App| {
                        a.sub_panel = Some(SubPanel::NumFmt);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Hyperlink…", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_selected_cell(row, col);
                        a.open_link_panel();
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Conditional Formatting…", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_selected_cell(row, col);
                        a.open_cf_panel();
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Cell Inspector", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_selected_cell(row, col);
                        a.open_drawer(DrawerKind::Inspector);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
            }
            GridMenuKind::Column { col, count } => {
                for (label, action) in [
                    ("Insert Column", Some(Box::new(|a: &mut AppView, _: &mut App| a.insert_column()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Delete Column", Some(Box::new(|a: &mut AppView, _: &mut App| a.delete_column()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Clear Contents", Some(Box::new(|a: &mut AppView, _: &mut App| {
                        let _ = a.wb.clear_selection();
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Clear Formats", Some(Box::new(|a: &mut AppView, _: &mut App| a.clear_formatting()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Column Width…", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        a.open_prompt(PromptKind::ColumnWidth { col, count });
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Move Left", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.move_columns(col, count, -1);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Move Right", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.move_columns(col, count, 1);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    // IronCalc column-header menu: freeze up to this column.
                    ("Freeze Columns", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_frozen_cols(col);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Unfreeze Columns", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_frozen_cols(0);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Hide", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_columns_hidden(col, count, true);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Unhide", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_columns_hidden(col, count, false);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
            }
            GridMenuKind::Row { row, count } => {
                for (label, action) in [
                    ("Insert Row", Some(Box::new(|a: &mut AppView, _: &mut App| a.insert_row()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Delete Row", Some(Box::new(|a: &mut AppView, _: &mut App| a.delete_row()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Clear Contents", Some(Box::new(|a: &mut AppView, _: &mut App| {
                        let _ = a.wb.clear_selection();
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Clear Formats", Some(Box::new(|a: &mut AppView, _: &mut App| a.clear_formatting()) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                for (label, action) in [
                    ("Row Height…", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        a.open_prompt(PromptKind::RowHeight { row, count });
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Move Up", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.move_rows(row, count, -1);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Move Down", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.move_rows(row, count, 1);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    // IronCalc row-header menu: freeze up to this row.
                    ("Freeze Rows", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_frozen_rows(row);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Unfreeze Rows", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_frozen_rows(0);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Hide", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_rows_hidden(row, count, true);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                    ("Unhide", Some(Box::new(move |a: &mut AppView, _: &mut App| {
                        let _ = a.wb.set_rows_hidden(row, count, false);
                    }) as Box<dyn Fn(&mut AppView, &mut App)>)),
                ] {
                    let label = SharedString::from(label);
                    let action = action;
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_3()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    if let Some(f) = &action {
                                        f(app, &mut *cx);
                                    }
                                    app.grid_menu = None;
                                    app.grid_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
            }
        }
        panel
    }

    // -----------------------------------------------------------------------
    // Batch 5: link hover tooltip (IronCalc LinkTooltip, 300ms delayed)
    // -----------------------------------------------------------------------

    pub(super) fn render_link_tooltip(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(h) = &self.link_hover else {
            return div();
        };
        let target = h.target.clone();
        let tooltip = h.tooltip.clone();
        let internal = h.internal;
        let (tx, ty, tw) = (
            ROW_HEADER_W + h.x,
            GRID_TOP + COL_HEADER_H + h.y + h.h + 2.0,
            h.w,
        );
        let tw = tw.max(200.0);
        let line1 = if tooltip.is_empty() { target.clone() } else { tooltip.clone() };
        let v = view.clone();
        div()
            .absolute()
            .left(px(tx))
            .top(px(ty))
            .w(px(tw))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_SELECT_BORDER)
            .rounded_md()
            .px_2()
            .py_1()
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(C_TEXT)
                    .child(line1),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(C_MUTED)
                    .child(target),
            )
            .child(
                div()
                    .py_0p5()
                    .text_size(px(10.))
                    .text_color(C_MUTED)
                    .child(if internal {
                        "Ctrl+Click to follow"
                    } else {
                        "Ctrl+Click to open"
                    }),
            )
            .on_mouse_move(move |_ev, window, cx| {
                v.update(cx, |app, cx| {
                    app.view_handle = Some(v.clone());
                    app.link_hover = None;
                    cx.notify();
                });
                let _ = window;
            })
    }

    // -----------------------------------------------------------------------
    // Batch 5: column-width / row-height numeric prompt
    // -----------------------------------------------------------------------

    /// IronCalc FormulaBarMenu: defined-name navigation dropdown (batch 12).
    pub(super) fn render_name_drop(&self, view: Entity<AppView>) -> impl IntoElement {
        if !self.name_drop {
            return div();
        }
        let names = self.wb.named_ranges();
        let mut panel = div()
            .absolute()
            .top(px(GRID_TOP - 2.0))
            .left(px(8.0))
            .w(px(230.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1()
            .px_1()
            .flex().flex_col();
        if names.is_empty() {
            panel = panel.child(
                div()
                    .px_2()
                    .py_1()
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("No named ranges"),
            );
        } else {
            for (name, scope, formula) in &names {
                let v = view.clone();
                let name_c = name.clone();
                let scope_c = *scope;
                let formula_c = formula.clone();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_1()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .flex().flex_col()
                        .gap_0p5()
                        .child(div().text_size(px(12.)).text_color(C_TEXT).child(name_c))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(C_MUTED)
                                .child(formula_c.clone()),
                        )
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v.update(cx, |app, cx| {
                                app.view_handle = Some(v.clone());
                                if let Some(sheet) = scope_c {
                                    let _ = app.wb.set_selected_sheet(sheet);
                                }
                                let (r1, c1, r2, c2) = parse_simple_range(&formula_c);
                                let _ = app.wb.set_selected_cell(r1, c1);
                                let _ = app.wb.select_range(r1, c1, r2, c2);
                                app.name_drop = false;
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
        }
        panel = panel.child(div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER));
        let v_mgr = view.clone();
        panel = panel.child(
            div()
                .px_2()
                .py_1()
                .hover(|s| s.bg(C_HOVER_BG))
                .text_size(px(12.))
                .text_color(C_TEXT)
                .child("Manage Named Ranges…")
                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                    v_mgr.update(cx, |app, cx| {
                        app.view_handle = Some(v_mgr.clone());
                        app.name_drop = false;
                        app.open_drawer(DrawerKind::NamedRanges);
                        cx.notify();
                    });
                    let _ = window;
                }),
        );
        panel
    }

    /// IronCalc-style modal error dialog (batch 12): title + message + OK.
    pub(super) fn render_alert(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some((title, message)) = &self.alert else {
            return div();
        };
        let title = title.clone();
        let message = message.clone();
        let v_ok = view.clone();
        let dlg = div()
            .absolute()
            .top(px(220.0))
            .left(px(400.0))
            .w(px(360.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .p_3()
            .flex().flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(C_TEXT)
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(message),
            )
            .child(
                div()
                    .flex().flex_row()
                    .justify_end()
                    .child(
                        div()
                            .px_3()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .bg(C_WHITE)
                            .border_1()
                            .border_color(C_BORDER)
                            .text_size(px(12.))
                            .text_color(C_TEXT)
                            .child("OK")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_ok.update(cx, |app, cx| {
                                    app.view_handle = Some(v_ok.clone());
                                    app.alert = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        dlg
    }

    pub(super) fn render_prompt_dialog(&self, window: &mut Window, view: Entity<AppView>) -> impl IntoElement {
        let Some(p) = &self.prompt else {
            return div();
        };
        let vw: f32 = window.fully_visible_bounds().size.width.into();
        let title = match p.kind {
            PromptKind::ColumnWidth { .. } => "Column Width",
            PromptKind::RowHeight { .. } => "Row Height",
            PromptKind::NumFmt => "Custom Number Format",
        };
        let text = p.text.clone();
        let hint = match p.kind {
            PromptKind::ColumnWidth { .. } => {
                "Width in character units (e.g. 12.5)"
            }
            PromptKind::RowHeight { .. } => "Height in points (e.g. 20)",
            PromptKind::NumFmt => "e.g. 0.00 [Red]; [$-409]d-mmm-yy",
        };
        let v_ok = view.clone();
        let v_cl = view.clone();
        let dlg = div()
            .absolute()
            .top(px(160.0))
            .left(px((vw - 280.0) / 2.0))
            .w(px(280.0))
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
                    .child(title),
            )
            .child(
                div()
                    .h(px(24.))
                    .px_2()
                    .border_1()
                    .border_color(C_SELECT_BORDER)
                    .bg(C_WHITE)
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child(if text.is_empty() && !matches!(p.kind, PromptKind::NumFmt) {
                        "0".to_string()
                    } else {
                        text
                    }),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(C_MUTED)
                    .child(hint),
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
                            .child("OK")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_ok.update(cx, |app, cx| {
                                    app.view_handle = Some(v_ok.clone());
                                    app.apply_prompt();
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
                            .child("Cancel")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v_cl.update(cx, |app, cx| {
                                    app.view_handle = Some(v_cl.clone());
                                    app.prompt = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            );
        dlg
    }
}
