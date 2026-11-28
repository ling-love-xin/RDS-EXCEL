//! Menu panels, sub panels, toolbar and workbook sidebar
//! (split from app.rs).
use super::*;
use super::types::*;
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder;

impl AppView {
    /// Border picker (batch 19), mirroring IronCalc's `BorderPicker`:
    /// two rows of five border-type buttons (All / Inner / CenterH / CenterV /
    /// Outer, then None / Top / Right / Bottom / Left), a divider, then a
    /// colour row and a line-style row whose nested lists expand inside the
    /// same popover. Clicking a type applies immediately with the picker's
    /// current colour and style; clicking the pressed type clears borders.
    pub(super) fn border_picker(&self, view: Entity<AppView>) -> impl IntoElement {
        const ROW1: [(&str, &[u8], &str); 5] = [
            ("all", icons::BORDER_ALL, "All borders"),
            ("inner", icons::BORDER_INNER, "Inner borders"),
            ("centerh", icons::BORDER_CENTER_H, "Inner horizontal"),
            ("centerv", icons::BORDER_CENTER_V, "Inner vertical"),
            ("outer", icons::BORDER_OUTER, "Outer border"),
        ];
        const ROW2: [(&str, &[u8], &str); 5] = [
            ("none", icons::BORDER_NONE, "No borders"),
            ("top", icons::BORDER_TOP, "Top border"),
            ("right", icons::BORDER_RIGHT, "Right border"),
            ("bottom", icons::BORDER_BOTTOM, "Bottom border"),
            ("left", icons::BORDER_LEFT, "Left border"),
        ];

        let pressed = |kind: &str| self.border_kind.as_deref() == Some(kind);
        let mut grid = div().flex().flex_col().gap_1();
        for row in [ROW1, ROW2] {
            let mut r = div().flex().flex_row().gap_1();
            for (kind, icon, _tip) in row {
                let v = view.clone();
                let kind_owned = kind.to_string();
                r = r.child(
                    div()
                        .w(px(30.0))
                        .h(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_sm()
                        .when(pressed(kind), |d| d.bg(C_SELECT_BG))
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child(icons::icon(
                            icon,
                            pressed(kind),
                            C_MUTED,
                            C_SELECT_BORDER,
                        ))
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v.update(cx, |app, cx| {
                                app.view_handle = Some(v.clone());
                                app.drop_hit = true;
                                app.toggle_border(&kind_owned);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
            grid = grid.child(r);
        }

        // ---- colour row (+ nested palette) -------------------------------
        let color = color_hex_to_style(&self.border_color).unwrap_or(C_TEXT);
        let color_open = self.border_sub == Some(BorderSub::Color);
        let v_color = view.clone();
        let color_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .px_1()
            .py_1()
            .rounded_sm()
            .hover(|s| s.bg(C_HOVER_BG))
            .child(
                div()
                    .w(px(22.0))
                    .h(px(18.0))
                    .rounded_sm()
                    .border_1()
                    .border_color(C_BORDER)
                    .bg(color),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child("Border color"),
            )
            .child(
                div()
                    .text_size(px(9.))
                    .text_color(if color_open { C_SELECT_BORDER } else { C_MUTED })
                    .child(if color_open { "▼" } else { "▶" }),
            )
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v_color.update(cx, |app, cx| {
                    app.view_handle = Some(v_color.clone());
                    app.drop_hit = true;
                    app.border_sub = if app.border_sub == Some(BorderSub::Color) {
                        None
                    } else {
                        Some(BorderSub::Color)
                    };
                    cx.notify();
                });
                let _ = window;
            });
        let mut palette_el: Option<AnyElement> = None;
        if color_open {
            let mut palette = div().flex().flex_col().gap_0p5().px_1().pb_1();
            for chunk in STYLE_COLORS.chunks(8) {
                let mut row_el = div().flex().flex_row().gap_0p5();
                for &hex in chunk {
                    let v = view.clone();
                    let hex_owned = hex.to_string();
                    let bg = color_hex_to_style(hex).unwrap_or(C_PANEL_BG);
                    row_el = row_el.child(
                        div()
                            .size(px(18.))
                            .rounded_sm()
                            .bg(bg)
                            .border_1()
                            .border_color(if self.border_color.eq_ignore_ascii_case(hex) {
                                C_SELECT_BORDER
                            } else {
                                C_BORDER
                            })
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                let v2 = v.clone();
                                v2.update(cx, |app, cx| {
                                    app.view_handle = Some(v2.clone());
                                    app.drop_hit = true;
                                    app.set_border_color(&hex_owned);
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                palette = palette.child(row_el);
            }
            // Batch 20: arbitrary colour via the advanced picker.
            let v_adv = view.clone();
            let cur = self.border_color.clone();
            palette = palette.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_0p5()
                    .rounded_sm()
                    .hover(|s| s.bg(C_HOVER_BG))
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child("＋ Custom…")
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_adv.update(cx, |app, cx| {
                            app.view_handle = Some(v_adv.clone());
                            app.drop_hit = true;
                            app.border_sub = None;
                            app.open_advanced_color(AdvColorTarget::Border, &cur);
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
            palette_el = Some(palette.into_any_element());
        }

        // ---- line-style row (+ nested list) -----------------------------
        const STYLES: &[(&str, &str)] = &[
            ("Thin", "thin"),
            ("Medium", "medium"),
            ("Thick", "thick"),
            ("Double", "double"),
            ("Dotted", "dotted"),
            ("Slant dash dot", "slantdashdot"),
            ("Medium dashed", "mediumdashed"),
            ("Medium dash dot", "mediumdashdot"),
            ("Medium dash dot dot", "mediumdashdotdot"),
        ];
        let style_open = self.border_sub == Some(BorderSub::Style);
        let v_style = view.clone();
        let style_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .px_1()
            .py_1()
            .rounded_sm()
            .hover(|s| s.bg(C_HOVER_BG))
            .child(icons::icon(icons::LINE_STYLE, style_open, C_MUTED, C_SELECT_BORDER))
            .child(line_preview(&self.border_style, color, 60.0))
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .text_color(C_TEXT)
                    .child("Border style"),
            )
            .child(
                div()
                    .text_size(px(9.))
                    .text_color(if style_open { C_SELECT_BORDER } else { C_MUTED })
                    .child(if style_open { "▼" } else { "▶" }),
            )
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v_style.update(cx, |app, cx| {
                    app.view_handle = Some(v_style.clone());
                    app.drop_hit = true;
                    app.border_sub = if app.border_sub == Some(BorderSub::Style) {
                        None
                    } else {
                        Some(BorderSub::Style)
                    };
                    cx.notify();
                });
                let _ = window;
            });
        let mut panel = div()
            .flex()
            .flex_col()
            .child(grid)
            .child(div().h(px(1.0)).mx_1().my_1().bg(C_BORDER))
            .child(color_row)
            .children(palette_el)
            .child(style_row);
        if style_open {
            let mut list = div().flex().flex_col().gap_0p5().px_1().pb_1();
            for (label, name) in STYLES {
                let v = view.clone();
                let name_owned = name.to_string();
                let checked = self.border_style == *name;
                list = list.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child(line_preview(name, C_MUTED, 52.0))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(12.))
                                .text_color(C_TEXT)
                                .child(*label),
                        )
                        .when(checked, |d| {
                            d.child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(C_SELECT_BORDER)
                                    .child("✓"),
                            )
                        })
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v.update(cx, |app, cx| {
                                app.view_handle = Some(v.clone());
                                app.drop_hit = true;
                                app.set_border_style(&name_owned);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
            panel = panel.child(list);
        }
        panel
    }

    pub(super) fn render_menu_panel(
        &self,
        kind: MenuKind,
        view: Entity<AppView>,
    ) -> impl IntoElement {
        let mut panel = div()
            .absolute()
            .top(px(MENU_H))
            .left(px(self.menu_anchor_x))
            .w(px(230.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();

        let items: Vec<(String, Option<fn(&mut AppView, &mut App)>)> = match kind {
            MenuKind::File => vec![
                ("New".to_string(), Some(|a, _| a.new_workbook())),
                ("Open...".to_string(), Some(|a, cx| a.open(cx))),
                ("Recent Files".to_string(), Some(|a, _| a.recent_menu = true)),
                ("Save".to_string(), Some(|a, cx| a.save(cx))),
                ("Save As...".to_string(), Some(|a, cx| a.save_as(cx))),
                ("Exit".to_string(), Some(|a, cx| a.exit(cx))),
            ],
            MenuKind::Edit => vec![
                ("Undo".to_string(), Some(|a, _| {
                    let _ = a.wb.undo();
                })),
                ("Redo".to_string(), Some(|a, _| {
                    let _ = a.wb.redo();
                })),
                ("Cut".to_string(), Some(|a, cx| a.cut(cx))),
                ("Copy".to_string(), Some(|a, cx| a.copy(cx))),
                ("Paste".to_string(), Some(|a, cx| a.paste(cx))),
                ("Find...".to_string(), Some(|a, _| a.open_find(false))),
                ("Replace...".to_string(), Some(|a, _| a.open_find(true))),
                ("Clear Contents".to_string(), Some(|a, _| {
                    let _ = a.wb.clear_selection();
                })),
            ],
            MenuKind::View => {
                let check = |on: bool| if on { "✓ " } else { "" };
                let frozen = (
                    self.wb.frozen_rows() > 0,
                    self.wb.frozen_cols() > 0,
                );
                vec![
                    (
                        format!("{}Freeze First Row", if frozen.0 && !frozen.1 { "✓ " } else { "" }),
                        Some(|a, _| a.freeze_first_row()),
                    ),
                    (
                        format!("{}Freeze First Column", if !frozen.0 && frozen.1 { "✓ " } else { "" }),
                        Some(|a, _| a.freeze_first_col()),
                    ),
                    (
                        format!("{}Freeze Top Row and First Column", if frozen.0 && frozen.1 { "✓ " } else { "" }),
                        Some(|a, _| a.freeze_both()),
                    ),
                    ("Unfreeze".to_string(), Some(|a, _| a.unfreeze())),
                    ("Zoom In".to_string(), Some(|a, _| a.zoom_in())),
                    ("Zoom Out".to_string(), Some(|a, _| a.zoom_out())),
                    ("Reset Zoom (100%)".to_string(), Some(|a, _| a.zoom_reset())),
                    (
                        format!("{}Gridlines", check(self.grid_lines)),
                        Some(|a, _| a.toggle_gridlines()),
                    ),
                    ("Cell Inspector".to_string(), Some(|a, _| {
                        a.open_drawer(DrawerKind::Inspector);
                    })),
                ]
            }
            MenuKind::Insert => vec![
                ("Sheet".to_string(), Some(|a, _| a.insert_sheet())),
                ("Duplicate Sheet".to_string(), Some(|a, _| a.duplicate_sheet())),
                ("Delete Sheet".to_string(), Some(|a, _| a.delete_sheet())),
                ("Row".to_string(), Some(|a, _| a.insert_row())),
                ("Column".to_string(), Some(|a, _| a.insert_column())),
                ("Delete Row".to_string(), Some(|a, _| a.delete_row())),
                ("Delete Column".to_string(), Some(|a, _| a.delete_column())),
                ("Hide Row/Column".to_string(), Some(|a, _| a.hide_selection())),
                ("Unhide Row/Column".to_string(), Some(|a, _| a.unhide_selection())),
            ],
            MenuKind::Format => {
                let check = |on: bool| if on { "✓ " } else { "" };
                let bold_on = self.has_style(StyleFlag::Bold);
                let italic_on = self.has_style(StyleFlag::Italic);
                let underline_on = self.has_style(StyleFlag::Underline);
                let strike_on = self.has_style(StyleFlag::Strike);
                let wrap_on = self.has_style(StyleFlag::Wrap);
                vec![
                    (format!("{}Bold", check(bold_on)), Some(|a, _| a.set_bold())),
                    (format!("{}Italic", check(italic_on)), Some(|a, _| a.set_italic())),
                    (format!("{}Underline", check(underline_on)), Some(|a, _| a.toggle_underline())),
                    (format!("{}StrikeThrough", check(strike_on)), Some(|a, _| a.toggle_strike())),
                    ("Font Size...".to_string(), Some(|a, _| {
                        a.sub_panel = Some(SubPanel::FontSize);
                    })),
                    ("Text Color...".to_string(), Some(|a, _| {
                        a.sub_panel = Some(SubPanel::TextColor);
                    })),
                    ("Fill Color...".to_string(), Some(|a, _| {
                        a.sub_panel = Some(SubPanel::FillColor);
                    })),
                    ("Borders...".to_string(), Some(|a, _| {
                        a.sub_panel = Some(SubPanel::Border);
                    })),
                    ("Align Left".to_string(), Some(|a, _| a.set_h_align("left"))),
                    ("Align Center".to_string(), Some(|a, _| a.set_h_align("center"))),
                    ("Align Right".to_string(), Some(|a, _| a.set_h_align("right"))),
                    ("Align Top".to_string(), Some(|a, _| a.set_v_align("top"))),
                    ("Align Middle".to_string(), Some(|a, _| a.set_v_align("center"))),
                    ("Align Bottom".to_string(), Some(|a, _| a.set_v_align("bottom"))),
                    (format!("{}Wrap Text", check(wrap_on)), Some(|a, _| a.toggle_wrap())),
                    ("Number Format...".to_string(), Some(|a, _| {
                        a.sub_panel = Some(SubPanel::NumFmt);
                    })),
                    ("Merge Cells".to_string(), Some(|a, _| a.merge_cells())),
                    ("Merge & Center".to_string(), Some(|a, _| a.merge_cells_center())),
                    ("Unmerge Cells".to_string(), Some(|a, _| a.unmerge_cells())),
                    ("Conditional Formatting...".to_string(), Some(|a, _| a.open_cf_panel())),
                    ("Named Styles...".to_string(), Some(|a, _| {
                        a.open_drawer(DrawerKind::NamedStyles);
                    })),
                    ("Hyperlink...".to_string(), Some(|a, _| a.open_link_panel())),
                    ("Theme...".to_string(), Some(|a, _| {
                        a.open_drawer(DrawerKind::Themes);
                    })),
                    ("Clear Formatting".to_string(), Some(|a, _| a.clear_formatting())),
                ]
            }
            MenuKind::Formulas => vec![
                ("Name Manager...".to_string(), Some(|a, _| a.open_names_panel())),
                ("Insert Function".to_string(), Some(|a, _| {
                    a.wb.status = Some("Type = then a function name for completion".to_string());
                })),
                ("Toggle Gridlines".to_string(), Some(|a, _| a.toggle_gridlines())),
            ],
        };

        for (label, action) in items {
            let label = SharedString::from(label);
            let view = view.clone();
            let has_action = action.is_some();
            let action = action.map(|f| f as fn(&mut AppView, &mut App));
            panel = panel.child(
                div()
                    .px_2()
                    .py_1()
                    .hover(|s| s.bg(C_HOVER_BG))
                    .text_size(px(13.))
                    .text_color(if has_action { C_TEXT } else { C_MUTED })
                    .child(label)
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        if let Some(f) = action {
                            view.update(cx, |app, cx| {
                        app.view_handle = Some(view.clone());
                                f(app, &mut *cx);
                                app.open_menu = None;
                                cx.notify();
                            });
                        }
                        let _ = window;
                    }),
            );
        }

        panel
    }

    /// Recent Files flyout (batch 10): lists the persisted recent workbooks
    /// under the File menu; clicking one opens it.
    pub(super) fn render_recent_menu(&self, view: Entity<AppView>) -> impl IntoElement {
        let mut panel = div()
            .absolute()
            .top(px(MENU_H))
            .left(px(self.menu_anchor_x + 0.0))
            .w(px(320.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();
        if self.recent_files.is_empty() {
            panel = panel.child(
                div()
                    .px_3()
                    .py_1()
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("No recent workbooks yet."),
            );
        } else {
            for path in self.recent_files.clone() {
                let v = view.clone();
                let path_owned = path.clone();
                panel = panel.child(
                    div()
                        .px_3()
                        .py_1()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(12.))
                        .text_color(C_TEXT)
                        .child(path)
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v.update(cx, |app, cx| {
                                app.view_handle = Some(v.clone());
                                app.recent_menu = false;
                                app.open_menu = None;
                                app.open_path(&path_owned);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
        }
        panel
    }

    // ---- batch 13: workbook sidebar (IronCalc LeftDrawer parity) ----------

    /// Short display name for a workbook path (file name, or the path itself).
    pub(super) fn display_name(path: &str) -> String {
        std::path::Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string())
    }

    /// A sidebar section title ("Open" / "Pinned" / "Recent").
    pub(super) fn sidebar_section(title: &str) -> impl IntoElement {
        div()
            .px_2()
            .pt_2()
            .pb_0p5()
            .text_size(px(11.))
            .text_color(C_MUTED)
            .child(title.to_string())
    }

    /// One sidebar workbook row: click to open (except the current one),
    /// right-click for the item menu.
    pub(super) fn render_sidebar_item(
        &self,
        view: Entity<AppView>,
        item: SidebarItem,
        name: String,
        selected: bool,
    ) -> impl IntoElement {
        div()
            .px_2()
            .py_0p5()
            .flex().flex_row().items_center().gap_1()
            .bg(if selected { C_SELECT_BG } else { C_PANEL_BG })
            .hover(|s| s.bg(if selected { C_SELECT_BG } else { C_HOVER_BG }))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(if selected { C_SELECT_BORDER } else { C_TEXT })
                    .child(name),
            )
            .on_mouse_down(MouseButton::Left, {
                let v = view.clone();
                move |_ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        app.sidebar_menu = None;
                        match item {
                            SidebarItem::Current => {}
                            SidebarItem::Pinned(i) | SidebarItem::Recent(i) => {
                                let path = app.sidebar_path_for(item, i);
                                if let Some(path) = path {
                                    app.open_path(&path);
                                }
                            }
                        }
                        cx.notify();
                    });
                    let _ = window;
                }
            })
            .on_mouse_down(MouseButton::Right, {
                let v = view.clone();
                move |ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        app.sidebar_menu = Some(SidebarMenu {
                            item,
                            x: ev.position.x.into(),
                            y: ev.position.y.into(),
                        });
                        cx.notify();
                    });
                    let _ = window;
                }
            })
    }

    /// Resolve the path behind a sidebar item index.
    pub(super) fn sidebar_path_for(&self, item: SidebarItem, i: usize) -> Option<String> {
        match item {
            SidebarItem::Current => None,
            SidebarItem::Pinned(_) => self.sidebar_pinned.get(i).cloned(),
            SidebarItem::Recent(_) => {
                self.recent_files
                    .iter()
                    .filter(|p| !self.sidebar_pinned.contains(p))
                    .nth(i)
                    .cloned()
            }
        }
    }

    /// The workbook sidebar: current workbook + pinned + recent list, plus a
    /// "New Workbook" action (IronCalc LeftDrawer parity, batch 13).
    pub(super) fn render_sidebar(&self, view: Entity<AppView>) -> impl IntoElement {
        let current = self.wb.workbook_name();
        let pinned = self.sidebar_pinned.clone();
        let recent: Vec<String> = self
            .recent_files
            .iter()
            .filter(|p| !pinned.contains(p))
            .cloned()
            .collect();

        let mut list = div().flex_1().flex_col().overflow_hidden().py_1();

        // Open group: the workbook currently loaded.
        list = list
            .child(Self::sidebar_section("Open"))
            .child(self.render_sidebar_item(
                view.clone(),
                SidebarItem::Current,
                current,
                true,
            ));

        // Pinned group (IronCalc "pinned").
        if !pinned.is_empty() {
            list = list.child(Self::sidebar_section("Pinned"));
            for (i, path) in pinned.iter().enumerate() {
                list = list.child(self.render_sidebar_item(
                    view.clone(),
                    SidebarItem::Pinned(i),
                    Self::display_name(path),
                    false,
                ));
            }
        }

        // Recent group (excludes pinned; IronCalc today/last-30-days/older
        // collapse to a single list for the local-file model).
        list = list.child(Self::sidebar_section("Recent"));
        if recent.is_empty() && pinned.is_empty() {
            list = list.child(
                div()
                    .px_2()
                    .py_0p5()
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("No workbooks yet"),
            );
        } else if recent.is_empty() {
            list = list.child(
                div()
                    .px_2()
                    .py_0p5()
                    .text_size(px(12.))
                    .text_color(C_MUTED)
                    .child("No recent workbooks"),
            );
        } else {
            for (i, path) in recent.iter().enumerate() {
                list = list.child(self.render_sidebar_item(
                    view.clone(),
                    SidebarItem::Recent(i),
                    Self::display_name(path),
                    false,
                ));
            }
        }

        // Header: title + New Workbook.
        let v = view.clone();
        div()
            .flex_none()
            .w(px(232.0))
            .flex().flex_col()
            .bg(C_PANEL_BG)
            .border_r_1()
            .border_color(C_BORDER)
            .child(
                div()
                    .px_2()
                    .py_1p5()
                    .flex().flex_row().items_center().justify_between()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(C_MUTED)
                            .child("Workbooks"),
                    )
                    .child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded_md()
                            .text_size(px(11.))
                            .text_color(C_TEXT)
                            .hover(|s| s.bg(C_HOVER_BG))
                            .child("+ New")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.sidebar_menu = None;
                                    app.new_workbook();
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    ),
            )
            .child(list)
    }

    /// Right-click menu for a sidebar workbook item: Open / Pin / Remove.
    pub(super) fn render_sidebar_menu(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(menu) = &self.sidebar_menu else {
            return div();
        };
        let item = menu.item;
        let x = menu.x as f32;
        let y = menu.y as f32;
        let path = match item {
            SidebarItem::Current => None,
            _ => self.sidebar_path_for(item, match item {
                SidebarItem::Pinned(i) => i,
                SidebarItem::Recent(i) => i,
                SidebarItem::Current => 0,
            }),
        };
        let is_current = matches!(item, SidebarItem::Current);
        let pinned_now = path
            .as_ref()
            .map(|p| self.sidebar_pinned.contains(p))
            .unwrap_or(false);

        let mut panel = div()
            .absolute()
            .top(px(y))
            .left(px(x))
            .w(px(170.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();

        let v_open = view.clone();
        if !is_current {
            if let Some(p) = &path {
                let p_owned = p.clone();
                panel = panel.child(
                    div()
                        .px_3().py_1().hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(12.)).text_color(C_TEXT)
                        .child("Open")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_open.update(cx, |app, cx| {
                                app.view_handle = Some(v_open.clone());
                                app.sidebar_menu = None;
                                app.open_path(&p_owned);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
        }
        if let Some(p) = &path {
            let p_owned = p.clone();
            let label = if pinned_now { "Unpin" } else { "Pin" };
            let v_pin = view.clone();
            panel = panel.child(
                div()
                    .px_3().py_1().hover(|s| s.bg(C_HOVER_BG))
                    .text_size(px(12.)).text_color(C_TEXT)
                    .child(label)
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_pin.update(cx, |app, cx| {
                            app.view_handle = Some(v_pin.clone());
                            app.sidebar_menu = None;
                            app.toggle_pin(&p_owned);
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
            let p_owned = p.clone();
            let v_rm = view.clone();
            panel = panel.child(
                div()
                    .px_3().py_1().hover(|s| s.bg(C_HOVER_BG))
                    .text_size(px(12.)).text_color(C_TEXT)
                    .child("Remove from list")
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_rm.update(cx, |app, cx| {
                            app.view_handle = Some(v_rm.clone());
                            app.sidebar_menu = None;
                            app.recent_files.retain(|q| q != &p_owned);
                            app.save_recent_files();
                            app.sidebar_pinned.retain(|q| q != &p_owned);
                            app.save_pinned_files();
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
        }
        panel
    }

    /// Sheet-tab context menu (rename / duplicate / delete / hide / tab color)
    /// and the "unhide" menu shown when right-clicking the tab-bar blank area.
    pub(super) fn render_sheet_menu(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(menu) = &self.sheet_menu else {
            return div();
        };
        let Some(kind) = &self.sheet_menu_kind else {
            return div();
        };
        let x = menu.x as f32;
        let y = menu.y as f32;
        let mut panel = div()
            .absolute()
            .top(px(y))
            .left(px(x))
            .w(px(190.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();
        match kind {
            SheetMenuKind::Sheet(i) => {
                let sheet = *i;
                let menu_items: Vec<(&str, Box<dyn Fn(&mut AppView, &mut App)>)> = vec![
                    (
                        "Rename",
                        Box::new(move |a, _| {
                            a.renaming = Some(RenameState {
                                sheet,
                                text: a.wb.sheet_name(sheet),
                            });
                        }),
                    ),
                    (
                        "Duplicate",
                        Box::new(move |a, _| {
                            let _ = a.wb.set_selected_sheet(sheet);
                            a.duplicate_sheet();
                        }),
                    ),
                    (
                        "Delete",
                        Box::new(move |a, _| {
                            let _ = a.wb.set_selected_sheet(sheet);
                            a.delete_sheet();
                        }),
                    ),
                    (
                        "Hide",
                        Box::new(move |a, _| {
                            let _ = a.wb.set_selected_sheet(sheet);
                            a.hide_sheet();
                        }),
                    ),
                ];
                for (label, action) in menu_items {
                    let view = view.clone();
                    let label = SharedString::from(label);
                    panel = panel.child(
                        div()
                            .px_2()
                            .py_1()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(13.))
                            .text_color(C_TEXT)
                            .child(label)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                view.update(cx, |app, cx| {
                                    app.view_handle = Some(view.clone());
                                    action(app, &mut *cx);
                                    app.sheet_menu = None;
                                    app.sheet_menu_kind = None;
                                    app.open_menu = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                // Tab color palette.
                let swatches: Vec<_> = TAB_COLORS
                    .iter()
                    .map(|c| {
                        let c = *c;
                        let bg = color_hex_to_style(c).unwrap_or(C_PANEL_BG);
                        let view = view.clone();
                        div()
                            .size(px(16.))
                            .rounded_sm()
                            .bg(bg)
                            .border_1()
                            .border_color(C_BORDER)
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                let v = view.clone();
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.set_sheet_color(c);
                                    app.sheet_menu = None;
                                    app.sheet_menu_kind = None;
                                    cx.notify();
                                });
                                let _ = window;
                            })
                    })
                    .collect::<Vec<_>>();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_1()
                        .flex().flex_row()
                        .gap_0p5()
                        .children(swatches),
                );
                // Clear color.
                let v2 = view.clone();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_1()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(12.))
                        .text_color(C_MUTED)
                        .child("No Color")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v2.update(cx, |app, cx| {
                                app.view_handle = Some(v2.clone());
                                app.set_sheet_color("");
                                app.sheet_menu = None;
                                app.sheet_menu_kind = None;
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
            SheetMenuKind::Unhide => {
                let hidden: Vec<(u32, String)> = self
                    .wb
                    .sheet_properties()
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| p.state != "visible")
                    .map(|(i, p)| (i as u32, p.name.clone()))
                    .collect();
                if hidden.is_empty() {
                    panel = panel.child(
                        div()
                            .px_2()
                            .py_1()
                            .text_size(px(13.))
                            .text_color(C_MUTED)
                            .child("No hidden sheets"),
                    );
                } else {
                    panel = panel.child(
                        div()
                            .px_2()
                            .py_1()
                            .text_size(px(12.))
                            .text_color(C_MUTED)
                            .child("Unhide sheet:"),
                    );
                    for (idx, name) in hidden {
                        let view = view.clone();
                        panel = panel.child(
                            div()
                                .px_2()
                                .py_1()
                                .hover(|s| s.bg(C_HOVER_BG))
                                .text_size(px(13.))
                                .text_color(C_TEXT)
                                .child(name)
                                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                    view.update(cx, |app, cx| {
                                        app.view_handle = Some(view.clone());
                                        app.unhide_sheet(idx);
                                        app.sheet_menu = None;
                                        app.sheet_menu_kind = None;
                                        cx.notify();
                                    });
                                    let _ = window;
                                }),
                        );
                    }
                }
            }
        }
        panel
    }

    /// Secondary Format panel: font size list, color swatches, number formats.
    pub(super) fn render_sub_panel(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some(sp) = &self.sub_panel else {
            return div();
        };
        // The border picker is a 5-across icon grid plus its two nested rows,
        // so it needs a wider popover than the list panels (batch 19).
        let width = if matches!(sp, SubPanel::Border) {
            226.0
        } else {
            210.0
        };
        let mut panel = div()
            .absolute()
            .top(px(MENU_H))
            .left(px(230.0))
            .w(px(width))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1()
            .px_1();
        match sp {
            SubPanel::FontSize => {
                for size in [8, 10, 11, 12, 13, 14, 16, 18, 20, 24, 28, 32, 36, 48] {
                    let v = view.clone();
                    panel = panel.child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(13.))
                            .text_color(C_TEXT)
                            .child(size.to_string())
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.set_font_size(size);
                                    app.sub_panel = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
            }
            SubPanel::TextColor | SubPanel::FillColor => {
                let is_fill = matches!(sp, SubPanel::FillColor);
                let mut grid_el = div().flex().flex_col().gap_0p5();
                for chunk in STYLE_COLORS.chunks(8) {
                    let mut row_el = div().flex().flex_row().gap_0p5();
                    for &hex in chunk {
                        let bg = color_hex_to_style(hex).unwrap_or(C_PANEL_BG);
                        let v = view.clone();
                        let hex_owned = hex.to_string();
                        row_el = row_el.child(
                            div()
                                .size(px(18.))
                                .rounded_sm()
                                .bg(bg)
                                .border_1()
                                .border_color(C_BORDER)
                                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                    let v2 = v.clone();
                                    v2.update(cx, |app, cx| {
                                        app.view_handle = Some(v2.clone());
                                        if is_fill {
                                            app.set_fill_color(&hex_owned);
                                        } else {
                                            app.set_font_color(&hex_owned);
                                        }
                                        app.sub_panel = None;
                                        cx.notify();
                                    });
                                    let _ = window;
                                }),
                        );
                    }
                    grid_el = grid_el.child(row_el);
                }
                let v = view.clone();
                panel = panel
                    .child(grid_el)
                    .child(div().h(px(6.0)))
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_MUTED)
                            .child("No Color")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                let v2 = v.clone();
                                v2.update(cx, |app, cx| {
                                    app.view_handle = Some(v2.clone());
                                    if is_fill {
                                        app.set_fill_color("");
                                    } else {
                                        app.set_font_color("");
                                    }
                                    app.sub_panel = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                // Batch 20: advanced picker for an arbitrary colour.
                let cur = if is_fill {
                    self.wb.cell_style_view(self.wb.view().row, self.wb.view().column)
                        .fill_color
                } else {
                    self.wb.cell_style_view(self.wb.view().row, self.wb.view().column)
                        .font_color
                };
                let target = if is_fill {
                    AdvColorTarget::Fill
                } else {
                    AdvColorTarget::Font
                };
                let v_adv = view.clone();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(12.))
                        .text_color(C_TEXT)
                        .child("＋ Custom…")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_adv.update(cx, |app, cx| {
                                app.view_handle = Some(v_adv.clone());
                                app.sub_panel = None;
                                app.open_advanced_color(target, &cur);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
            SubPanel::Border => {
                panel = panel.child(self.border_picker(view.clone()));
            }
            SubPanel::NumFmt => {
                for (label, code) in NUM_FMTS {
                    let v = view.clone();
                    let code_owned = code.to_string();
                    panel = panel.child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(13.))
                            .text_color(C_TEXT)
                            .child(label.to_string())
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.set_num_fmt(&code_owned);
                                    app.sub_panel = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                // IronCalc "Custom…" entry: opens the format string prompt.
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                let v_custom = view.clone();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(13.))
                        .text_color(C_TEXT)
                        .child("Custom…")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_custom.update(cx, |app, cx| {
                                app.view_handle = Some(v_custom.clone());
                                app.open_prompt(PromptKind::NumFmt);
                                app.sub_panel = None;
                                app.toolbar_drop = None;
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
        }
        panel
    }

    /// Find / Replace dialog overlay (batch 3).
    pub(super) fn render_toolbar_tooltip(&self, view: Entity<AppView>) -> impl IntoElement {
        let Some((text, x, y)) = &self.tooltip else {
            return div();
        };
        let text = text.clone();
        let tx = x.max(0.0);
        let ty = (y - 36.0).max(2.0);
        let v = view.clone();
        div()
            .absolute()
            .left(px(tx))
            .top(px(ty))
            .bg(hsla(0., 0., 0.15, 0.95))
            .rounded_sm()
            .px_1p5()
            .py_0p5()
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(C_WHITE)
                    .child(text),
            )
            .on_mouse_move(move |_ev, window, cx| {
                v.update(cx, |app, cx| {
                    app.view_handle = Some(v.clone());
                    app.tooltip = None;
                    cx.notify();
                });
                let _ = window;
            })
    }

    /// IronCalc-style merge dropdown: Merge / Merge & Center / Unmerge.
    pub(super) fn render_merge_menu(&self, window: &mut Window, view: Entity<AppView>) -> impl IntoElement {
        if !self.merge_menu {
            return div();
        }
        // Clamp so the 200px panel never overflows the window right edge
        // (VisiGrid-style popup clamp).
        let win_w: f32 = window.fully_visible_bounds().size.width.into();
        let x = self.menu_anchor_x.min(win_w - 220.0).max(8.0);
        let mut panel = div()
            .absolute()
            .top(px(MENU_H + TOOLBAR_H))
            .left(px(x))
            .w(px(200.0))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1();
        let items: Vec<(String, Option<fn(&mut AppView, &mut App)>)> = vec![
            ("Merge Cells".to_string(), Some(|a, _| a.merge_cells())),
            ("Merge & Center".to_string(), Some(|a, _| a.merge_cells_center())),
            ("Unmerge Cells".to_string(), Some(|a, _| a.unmerge_cells())),
        ];
        for (label, action) in items {
            let label = SharedString::from(label);
            let view = view.clone();
            let has_action = action.is_some();
            let action = action.map(|f| f as fn(&mut AppView, &mut App));
            panel = panel.child(
                div()
                    .px_2()
                    .py_1()
                    .hover(|s| s.bg(C_HOVER_BG))
                    .text_size(px(13.))
                    .text_color(if has_action { C_TEXT } else { C_MUTED })
                    .child(label)
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        if let Some(f) = action {
                            view.update(cx, |app, cx| {
                                app.view_handle = Some(view.clone());
                                f(app, &mut *cx);
                                app.merge_menu = false;
                                cx.notify();
                            });
                        }
                        let _ = window;
                    }),
            );
        }
        panel
    }

    /// Toolbar dropdown pickers (batch 8, IronCalc toolbar alignment): the
    /// "123" number-format list and the font / fill color swatch grids.
    /// Reuses the SubPanel content rendering, anchored below the toolbar and
    /// clamped to the window right edge.
    pub(super) fn render_toolbar_dropdown(&self, window: &mut Window, view: Entity<AppView>) -> impl IntoElement {
        let Some(kind) = self.toolbar_drop else {
            return div();
        };
        let win_w: f32 = window.fully_visible_bounds().size.width.into();
        let panel_w = match kind {
            SubPanel::TextColor | SubPanel::FillColor => 190.0,
            SubPanel::Border => 226.0,
            _ => 210.0,
        };
        let x = self.menu_anchor_x.min(win_w - panel_w - 8.0).max(8.0);
        let mut panel = div()
            .absolute()
            .top(px(MENU_H + TOOLBAR_H))
            .left(px(x))
            .w(px(panel_w))
            .bg(C_PANEL_BG)
            .border_1()
            .border_color(C_BORDER)
            .rounded_md()
            .py_1()
            .px_1();
        match kind {
            SubPanel::NumFmt => {
                for (label, code) in NUM_FMTS {
                    let v = view.clone();
                    let code_owned = code.to_string();
                    let (row, col) = self.wb.selected_cell();
                    let cur = self.wb.cell_style_view(row, col).num_fmt;
                    let on = cur == *code;
                    panel = panel.child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded_sm()
                            .when(on, |d| d.bg(C_SELECT_BG))
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(13.))
                            .text_color(C_TEXT)
                            .child(label.to_string())
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.drop_hit = true;
                                    app.set_num_fmt(&code_owned);
                                    app.toolbar_drop = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                }
                // IronCalc "Custom…" entry: opens the format string prompt.
                panel = panel.child(
                    div().h(px(1.0)).mx_2().my_0p5().bg(C_BORDER),
                );
                let v_custom = view.clone();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(13.))
                        .text_color(C_TEXT)
                        .child("Custom…")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_custom.update(cx, |app, cx| {
                                app.view_handle = Some(v_custom.clone());
                                app.drop_hit = true;
                                app.open_prompt(PromptKind::NumFmt);
                                app.toolbar_drop = None;
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
            SubPanel::TextColor | SubPanel::FillColor => {
                let is_fill = matches!(kind, SubPanel::FillColor);
                let mut grid_el = div().flex().flex_col().gap_0p5();
                for chunk in STYLE_COLORS.chunks(8) {
                    let mut row_el = div().flex().flex_row().gap_0p5();
                    for &hex in chunk {
                        let bg = color_hex_to_style(hex).unwrap_or(C_PANEL_BG);
                        let v = view.clone();
                        let hex_owned = hex.to_string();
                        row_el = row_el.child(
                            div()
                                .size(px(18.))
                                .rounded_sm()
                                .bg(bg)
                                .border_1()
                                .border_color(C_BORDER)
                                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                    let v2 = v.clone();
                                    v2.update(cx, |app, cx| {
                                        app.view_handle = Some(v2.clone());
                                        app.drop_hit = true;
                                        if is_fill {
                                            app.set_fill_color(&hex_owned);
                                        } else {
                                            app.set_font_color(&hex_owned);
                                        }
                                        app.toolbar_drop = None;
                                        cx.notify();
                                    });
                                    let _ = window;
                                }),
                        );
                    }
                    grid_el = grid_el.child(row_el);
                }
                let v = view.clone();
                panel = panel
                    .child(grid_el)
                    .child(div().h(px(6.0)))
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .hover(|s| s.bg(C_HOVER_BG))
                            .text_size(px(12.))
                            .text_color(C_MUTED)
                            .child("No Color")
                            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                                let v2 = v.clone();
                                v2.update(cx, |app, cx| {
                                    app.view_handle = Some(v2.clone());
                                    app.drop_hit = true;
                                    if is_fill {
                                        app.set_fill_color("");
                                    } else {
                                        app.set_font_color("");
                                    }
                                    app.toolbar_drop = None;
                                    cx.notify();
                                });
                                let _ = window;
                            }),
                    );
                // Batch 20: arbitrary colour via the advanced picker.
                let cur = if is_fill {
                    self.wb
                        .cell_style_view(self.wb.view().row, self.wb.view().column)
                        .fill_color
                } else {
                    self.wb
                        .cell_style_view(self.wb.view().row, self.wb.view().column)
                        .font_color
                };
                let target = if is_fill {
                    AdvColorTarget::Fill
                } else {
                    AdvColorTarget::Font
                };
                let v_adv = view.clone();
                panel = panel.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_sm()
                        .hover(|s| s.bg(C_HOVER_BG))
                        .text_size(px(12.))
                        .text_color(C_TEXT)
                        .child("＋ Custom…")
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_adv.update(cx, |app, cx| {
                                app.view_handle = Some(v_adv.clone());
                                app.drop_hit = true;
                                app.toolbar_drop = None;
                                app.open_advanced_color(target, &cur);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                );
            }
            SubPanel::Border => {
                panel = panel.child(self.border_picker(view.clone()));
            }
            SubPanel::FontSize => {}
        }
        panel
    }

    pub(super) fn render_toolbar(&self, window: &mut Window, view: Entity<AppView>) -> impl IntoElement {
        let st = self
            .wb
            .cell_style_view(self.wb.view().row, self.wb.view().column);
        let bold = st.bold;
        let italic = st.italic;
        let underline = st.underline;
        let strike = st.strike;
        let size = st.font_size;
        /// Toolbar button content: an SVG glyph, a live font-size readout,
        /// or an IronCalc-style dropdown launcher ("123" number format,
        /// font color, fill color).
        enum TbBtn {
            Icon(&'static [u8]),
            Size(i32),
            Drop(SubPanel),
        }
        /// (content, pressed/active, hover tooltip, action)
        type TbItem = (
            TbBtn,
            bool,
            &'static str,
            Option<fn(&mut AppView, &mut App)>,
        );
        // IronCalc toolbar layout: grouped buttons with dividers.
        let groups: Vec<Vec<TbItem>> = vec![
            // History / Edit
            vec![
                (TbBtn::Icon(icons::UNDO), false, "撤销 Undo", Some(|a, _| { let _ = a.wb.undo(); })),
                (TbBtn::Icon(icons::REDO), false, "重做 Redo", Some(|a, _| { let _ = a.wb.redo(); })),
            ],
            // Format tools
            vec![
                (
                    TbBtn::Icon(icons::PAINT_ROLLER),
                    self.format_painter.is_some(),
                    "格式刷 Format Painter",
                    Some(|a, _| a.toggle_format_painter()),
                ),
                (TbBtn::Icon(icons::REMOVE_FMT), false, "清除格式 Clear Formatting", Some(|a, _| a.clear_formatting())),
            ],
            // Number format
            vec![
                (TbBtn::Icon(icons::DOLLAR), false, "货币格式 Currency", Some(|a, _| a.set_num_fmt("$#,##0.00"))),
                (TbBtn::Icon(icons::PERCENT), false, "百分比 Percent", Some(|a, _| a.set_num_fmt("0.00%"))),
                (TbBtn::Icon(icons::DECIMALS_LEFT), false, "减小数位 Decrease Decimals", Some(|a, _| a.decimals_delta(-1))),
                (TbBtn::Icon(icons::DECIMALS_RIGHT), false, "增小数位 Increase Decimals", Some(|a, _| a.decimals_delta(1))),
                (TbBtn::Drop(SubPanel::NumFmt), false, "数字格式 Number Format", Some(|a, _| a.toggle_toolbar_drop(SubPanel::NumFmt))),
            ],
            // Font size
            vec![
                (TbBtn::Icon(icons::MINUS), false, "减小字号 Decrease Font Size", Some(|a, _| { let _ = a.wb.font_size_delta(-1); })),
                (TbBtn::Size(size), false, "字号 Font Size", None),
                (TbBtn::Icon(icons::PLUS), false, "增大字号 Increase Font Size", Some(|a, _| { let _ = a.wb.font_size_delta(1); })),
            ],
            // Text style
            vec![
                (TbBtn::Icon(icons::BOLD), bold, "加粗 Bold", Some(|a, _| a.set_bold())),
                (TbBtn::Icon(icons::ITALIC), italic, "斜体 Italic", Some(|a, _| a.set_italic())),
                (TbBtn::Icon(icons::UNDERLINE), underline, "下划线 Underline", Some(|a, _| a.toggle_underline())),
                (TbBtn::Icon(icons::STRIKE), strike, "删除线 Strikethrough", Some(|a, _| a.toggle_strike())),
            ],
            // Styles: font color / fill color (IronCalc dropdown launchers),
            // then conditional formatting / themes / named styles / names
            vec![
                (TbBtn::Drop(SubPanel::Border), false, "边框 Borders", Some(|a, _| a.toggle_toolbar_drop(SubPanel::Border))),
                (TbBtn::Drop(SubPanel::TextColor), false, "字体颜色 Font Color", Some(|a, _| a.toggle_toolbar_drop(SubPanel::TextColor))),
                (TbBtn::Drop(SubPanel::FillColor), false, "填充颜色 Fill Color", Some(|a, _| a.toggle_toolbar_drop(SubPanel::FillColor))),
                (TbBtn::Icon(icons::BRUSH), false, "条件格式 Conditional Formatting", Some(|a, _| a.open_cf_panel())),
                (
                    TbBtn::Icon(icons::SWATCH),
                    false,
                    "主题 Themes",
                    Some(|a, _| a.open_drawer(DrawerKind::Themes)),
                ),
                (
                    TbBtn::Icon(icons::TYPE),
                    false,
                    "命名样式 Named Styles",
                    Some(|a, _| a.open_drawer(DrawerKind::NamedStyles)),
                ),
                (
                    TbBtn::Icon(icons::LAYERS),
                    false,
                    "名称管理器 Name Manager",
                    Some(|a, _| a.open_drawer(DrawerKind::NamedRanges)),
                ),
            ],
            // Alignment, wrap, merge
            vec![
                (TbBtn::Icon(icons::ALIGN_LEFT), st.halign == "left", "左对齐 Align Left", Some(|a, _| a.set_h_align("left"))),
                (TbBtn::Icon(icons::ALIGN_CENTER), st.halign == "center", "居中对齐 Align Center", Some(|a, _| a.set_h_align("center"))),
                (TbBtn::Icon(icons::ALIGN_RIGHT), st.halign == "right", "右对齐 Align Right", Some(|a, _| a.set_h_align("right"))),
                (TbBtn::Icon(icons::ALIGN_TOP), st.valign == "top", "顶端对齐 Align Top", Some(|a, _| a.set_v_align("top"))),
                (TbBtn::Icon(icons::ALIGN_MIDDLE), st.valign == "center", "垂直居中 Align Middle", Some(|a, _| a.set_v_align("center"))),
                (TbBtn::Icon(icons::ALIGN_BOTTOM), st.valign == "bottom", "底端对齐 Align Bottom", Some(|a, _| a.set_v_align("bottom"))),
                (TbBtn::Icon(icons::TEXT_WRAP), st.wrap, "自动换行 Wrap Text", Some(|a, _| a.toggle_wrap())),
                (TbBtn::Icon(icons::MERGE), false, "合并单元格 Merge Cells", Some(|a, _| a.toggle_merge_menu())),
            ],
            // Link
            vec![
                (TbBtn::Icon(icons::LINK), false, "插入链接 Insert Link", Some(|a, _| a.open_link_panel())),
            ],
            // View: PNG export / grid lines
            vec![
                (TbBtn::Icon(icons::IMAGE_DOWN), false, "导出选区为 PNG", Some(|a, cx| a.export_selection_png(cx))),
                (
                    TbBtn::Icon(if self.grid_lines { icons::GRID_CHECK } else { icons::GRID_X }),
                    self.grid_lines,
                    "网格线 Grid Lines",
                    Some(|a, _| a.toggle_gridlines()),
                ),
            ],
            // Sheet & view operations (RDS extensions)
            vec![
                (TbBtn::Icon(icons::ROWS), false, "插入行 Insert Row", Some(|a, _| a.insert_row())),
                (TbBtn::Icon(icons::COLUMNS), false, "插入列 Insert Column", Some(|a, _| a.insert_column())),
                (TbBtn::Icon(icons::TRASH), false, "删除行 Delete Row", Some(|a, _| a.delete_row())),
                (TbBtn::Icon(icons::TRASH), false, "删除列 Delete Column", Some(|a, _| a.delete_column())),
                (TbBtn::Icon(icons::EYE_OFF), false, "隐藏选区 Hide", Some(|a, _| a.hide_selection())),
                (TbBtn::Icon(icons::EYE), false, "取消隐藏 Unhide", Some(|a, _| a.unhide_selection())),
                (TbBtn::Icon(icons::SNOWFLAKE), false, "冻结窗格 Freeze Panes", Some(|a, _| a.cycle_freeze())),
                (TbBtn::Icon(icons::GRID_2X2), false, "全选 Select All", Some(|a, _| a.select_all())),
            ],
            // Regional settings
            vec![
                (
                    TbBtn::Icon(icons::GLOBE),
                    false,
                    "区域设置 Regional Settings",
                    Some(|a, _| a.open_drawer(DrawerKind::RegionalSettings)),
                ),
            ],
        ];
        // Estimate the full content width so the IronCalc-style horizontal
        // scroll arrows can appear only while content is actually clipped.
        let mut content_w: f32 = 16.0; // container px_1 padding
        for (gi, group) in groups.iter().enumerate() {
            if gi > 0 {
                content_w += 9.0; // divider: 1px + mx_0p5 both sides
            }
            for (btn, _, _, _) in group {
                content_w += match btn {
                    TbBtn::Icon(_) => 36.0, // 28px button + gap
                    TbBtn::Size(_) => 38.0,
                    TbBtn::Drop(_) => 50.0, // ~44px launcher + gap
                };
            }
        }
        content_w += 16.0 + 90.0; // right padding + Read-only chip
        let win_w: f32 = window.fully_visible_bounds().size.width.into();
        let can_scroll = content_w > win_w - 32.0;
        let show_left = self.toolbar_offset > 0.5;
        let show_right = can_scroll && self.toolbar_offset < (content_w - win_w).max(0.0) - 0.5;
        let mut row = div()
            .absolute()
            .left(px(-self.toolbar_offset))
            .top(px(0.0))
            .flex().flex_row()
            .items_center()
            .gap_0p5();
        for (gi, group) in groups.iter().enumerate() {
            if gi > 0 {
                // IronCalc group divider.
                row = row.child(
                    div().w(px(1.0)).h(px(22.0)).mx_0p5().bg(C_BORDER),
                );
            }
            for (btn, active, tip, action) in group {
                let view = view.clone();
                let action = action.map(|f| f as fn(&mut AppView, &mut App));
                let mut active: bool = *active;
                // A dropdown launcher is active while its picker is open.
                if let TbBtn::Drop(kind) = btn {
                    if self.toolbar_drop == Some(*kind) {
                        active = true;
                    }
                }
                let tip: &'static str = *tip;
                let is_icon = matches!(btn, TbBtn::Icon(_));
                let is_size = matches!(btn, TbBtn::Size(_));
                let is_drop = matches!(btn, TbBtn::Drop(_));
                let v_hover = view.clone();
                let v_exit = view.clone();
                let glyph: AnyElement = match btn {
                    TbBtn::Icon(svg) => icons::icon(svg, active, C_MUTED, C_SELECT_BORDER).into_any_element(),
                    TbBtn::Size(v) => {
                        let editing = self.font_size_edit.is_some();
                        let shown = if let Some(ed) = &self.font_size_edit {
                            ed.clone()
                        } else {
                            v.to_string()
                        };
                        div()
                            .text_size(px(12.))
                            .text_color(if editing { C_SELECT_BORDER } else { C_TEXT })
                            .child(shown)
                            .into_any_element()
                    }
                    TbBtn::Drop(kind) => {
                        let mut g = div().flex().flex_row().items_center().gap_0p5();
                        g = match kind {
                            SubPanel::NumFmt => g
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(if active { C_SELECT_BORDER } else { C_TEXT })
                                        .child("123"),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(if active { C_SELECT_BORDER } else { C_MUTED })
                                        .child("▼"),
                                ),
                            SubPanel::Border => g
                                .child(icons::icon(
                                    icons::BORDER_ALL,
                                    active,
                                    C_MUTED,
                                    C_SELECT_BORDER,
                                ))
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .text_color(if active { C_SELECT_BORDER } else { C_MUTED })
                                        .child("▼"),
                                ),
                            SubPanel::TextColor => {
                                let cur = self.wb.cell_style_view(self.wb.view().row, self.wb.view().column);
                                let line = color_hex_to_style(&cur.font_color)
                                    .unwrap_or(if active { C_SELECT_BORDER } else { C_MUTED });
                                g.child(
                                    div()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(if active { C_SELECT_BORDER } else { C_TEXT })
                                        .child("A"),
                                )
                                .child(
                                    div()
                                        .mt_0p5()
                                        .w(px(18.0))
                                        .h(px(3.0))
                                        .bg(line),
                                )
                            }
                            SubPanel::FillColor => {
                                let cur = self.wb.cell_style_view(self.wb.view().row, self.wb.view().column);
                                let fill = color_hex_to_style(&cur.fill_color)
                                    .unwrap_or(if active { C_SELECT_BORDER } else { C_MUTED });
                                g.child(
                                    div()
                                        .w(px(13.0))
                                        .h(px(13.0))
                                        .border_1()
                                        .border_color(if active { C_SELECT_BORDER } else { C_BORDER })
                                        .bg(fill),
                                )
                                .child(
                                    div()
                                        .mt_0p5()
                                        .w(px(18.0))
                                        .h(px(3.0))
                                        .bg(fill),
                                )
                            }
                            SubPanel::FontSize => g.child("…"),
                        };
                        g.into_any_element()
                    }
                };
                row = row.child(
                    div()
                        .when(is_icon, |d| {
                            d.w(px(28.0)).h(px(28.0)).flex().items_center().justify_center()
                        })
                        .when(is_drop, |d| {
                            d.w(px(44.0)).h(px(28.0)).flex().items_center().justify_center()
                        })
                        .when(!is_icon && !is_drop, |d| d.px_1p5().py_0p5())
                        .when(is_size, |d| d.min_w(px(30.0)))
                        .rounded_sm()
                        .when(active, |d| d.bg(C_SELECT_BG))
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child(glyph)
                        // IronCalc-style hover tooltip.
                        .on_mouse_move(move |ev, window, cx| {
                            v_hover.update(cx, |app, cx| {
                                app.view_handle = Some(v_hover.clone());
                                app.tooltip = Some((
                                    tip.to_string(),
                                    ev.position.x.as_f32(),
                                    ev.position.y.as_f32(),
                                ));
                                cx.notify();
                            });
                            let _ = window;
                        })
                        .on_mouse_exit(move |_ev, window, cx| {
                            v_exit.update(cx, |app, cx| {
                                app.view_handle = Some(v_exit.clone());
                                app.tooltip = None;
                                cx.notify();
                            });
                            let _ = window;
                        })
                        .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                            if let Some(f) = action {
                                view.update(cx, |app, cx| {
                                    app.view_handle = Some(view.clone());
                                    // Remember the click position so toolbar
                                    // dropdowns (merge menu) can anchor below
                                    // the button instead of the window edge.
                                    app.menu_anchor_x = ev.position.x.as_f32();
                                    // Clicking a plain action button closes any
                                    // open toolbar dropdown (batch 8); launcher
                                    // buttons toggle their own picker instead.
                                    if !is_drop {
                                        app.toolbar_drop = None;
                                        app.merge_menu = false;
                                    }
                                    f(app, &mut *cx);
                                    cx.notify();
                                });
                            } else if is_size {
                                // IronCalc font-size box: click enters edit
                                // mode with the current size selected.
                                let v_edit = view.clone();
                                v_edit.update(cx, |app, cx| {
                                    app.view_handle = Some(v_edit.clone());
                                    let (r, c) = app.wb.selected_cell();
                                    app.font_size_edit = Some(
                                        app.wb.cell_style_view(r, c).font_size.to_string(),
                                    );
                                    app.toolbar_drop = None;
                                    cx.notify();
                                });
                            }
                            let _ = window;
                        }),
                );
            }
        }
        row = row
            .child(div().flex_1())
            .child(
                div()
                    .px_1p5()
                    .py_0p5()
                    .rounded_sm()
                    .when(self.read_only, |d| d.bg(C_SELECT_BG))
                    .hover(|s| s.bg(C_HOVER_BG))
                    .text_size(px(12.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(if self.read_only {
                        C_SELECT_BORDER
                    } else {
                        C_MUTED
                    })
                    .child("Read-only")
                    .on_mouse_down(MouseButton::Left, {
                        let v_ro = view.clone();
                        move |_ev, window, cx| {
                            v_ro.update(cx, |app, cx| {
                                app.view_handle = Some(v_ro.clone());
                                app.toggle_read_only();
                                cx.notify();
                            });
                            let _ = window;
                        }
                    }),
            );
        let v_scroll = view.clone();
        let v_l = view.clone();
        let v_r = view.clone();
        div()
            .relative()
            .overflow_hidden()
            .h(px(TOOLBAR_H))
            .px_1()
            .bg(C_MENU_BG)
            .border_b_1()
            .border_color(C_BORDER)
            .child(row)
            .when(show_left, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .h(px(TOOLBAR_H))
                        .w(px(26.0))
                        .flex().items_center().justify_center()
                        .bg(C_PANEL_BG)
                        .border_r_1()
                        .border_color(C_BORDER)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child(icons::icon(
                            icons::CHEVRON_LEFT,
                            false,
                            C_MUTED,
                            C_SELECT_BORDER,
                        ))
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_l.update(cx, |app, cx| {
                                app.view_handle = Some(v_l.clone());
                                app.toolbar_offset = (app.toolbar_offset - 60.0).max(0.0);
                                cx.notify();
                            });
                            let _ = window;
                        }),
                )
            })
            .when(show_right, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(0.0))
                        .top(px(0.0))
                        .h(px(TOOLBAR_H))
                        .w(px(26.0))
                        .flex().items_center().justify_center()
                        .bg(C_PANEL_BG)
                        .border_l_1()
                        .border_color(C_BORDER)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child(icons::icon(
                            icons::CHEVRON_RIGHT,
                            false,
                            C_MUTED,
                            C_SELECT_BORDER,
                        ))
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            v_r.update(cx, |app, cx| {
                                app.view_handle = Some(v_r.clone());
                                app.toolbar_offset += 60.0;
                                cx.notify();
                            });
                            let _ = window;
                        }),
                )
            })
            .on_scroll(move |ev, window, cx| {
                v_scroll.update(cx, |app, cx| {
                    app.view_handle = Some(v_scroll.clone());
                    let dx = match &ev.delta {
                        ScrollDelta::Lines(l) => l.x * 24.0,
                        ScrollDelta::Pixels(p) => {
                            let x: f32 = p.x.into();
                            x
                        }
                    };
                    app.toolbar_offset = (app.toolbar_offset + dx).max(0.0);
                    cx.notify();
                });
                let _ = window;
            })
    }

    // -----------------------------------------------------------------------
    // Batch 5: right drawer (IronCalc RightDrawer, 300-500px, resizable)
    // -----------------------------------------------------------------------

}

/// Draw a miniature sample of an OOXML border line style (batch 19).
///
/// Solid styles are one bar of the style's weight; dashed / dotted styles are
/// rendered as a row of segments so the nine IronCalc line styles stay
/// distinguishable in the picker.
fn line_preview(style: &str, color: Hsla, width: f32) -> AnyElement {
    if style == "double" {
        let mut col = div()
            .flex()
            .flex_col()
            .gap_0p5()
            .h(px(8.0))
            .w(px(width))
            .justify_center();
        col = col
            .child(div().w(px(width)).h(px(1.0)).bg(color))
            .child(div().w(px(width)).h(px(1.0)).bg(color));
        return col.into_any_element();
    }
    let thickness = match style {
        "thick" => 3.0,
        "medium" => 2.0,
        _ => 1.0,
    };
    // (segment width, following gap)
    let segments: Vec<(f32, f32)> = match style {
        "dotted" => vec![(2.0, 2.0); 14],
        "mediumdashed" => vec![(8.0, 3.0); 6],
        "slantdashdot" => (0..5).flat_map(|_| [(7.0, 2.0), (2.0, 2.0)]).collect(),
        "mediumdashdot" => (0..4).flat_map(|_| [(6.0, 2.0), (2.0, 2.0)]).collect(),
        "mediumdashdotdot" => (0..3)
            .flat_map(|_| [(5.0, 2.0), (2.0, 2.0), (2.0, 2.0)])
            .collect(),
        _ => vec![(width, 0.0)],
    };
    let mut row = div().flex().flex_row().items_center().h(px(8.0)).w(px(width));
    for (seg, gap) in segments {
        row = row.child(div().w(px(seg)).h(px(thickness)).bg(color));
        if gap > 0.0 {
            row = row.child(div().w(px(gap)).h(px(1.0)));
        }
    }
    row.into_any_element()
}