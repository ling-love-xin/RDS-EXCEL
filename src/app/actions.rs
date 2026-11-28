//! Menu actions: styles, sheets, files, prompts, freeze
//! (split from app.rs).
use super::*;
use super::types::*;
use gpui_kit::*;

impl AppView {
    // ---- named styles (batch 16) ----------------------------------------

    /// Open the name box to create a style from the selected cell.
    pub fn open_style_panel(&mut self) {
        self.style_panel = Some(StylePanel {
            name: String::new(),
            target: None,
        });
    }

    /// Open the name box pre-filled to rename `name`.
    pub fn rename_style_panel(&mut self, name: &str) {
        self.style_panel = Some(StylePanel {
            name: name.to_string(),
            target: Some(name.to_string()),
        });
    }

    /// Enter in the name box: create or rename.
    pub fn commit_style_name(&mut self) {
        let Some(p) = &self.style_panel else {
            return;
        };
        let name = p.name.trim().to_string();
        let target = p.target.clone();
        if name.is_empty() {
            self.wb.status = Some("Style name required".to_string());
            return;
        }
        let result = match target {
            Some(old) => self
                .wb
                .rename_named_style(&old, &name)
                .map(|_| format!("Style renamed to {name}")),
            None => self
                .wb
                .create_named_style_from_selection(&name)
                .map(|_| format!("Style {name} created")),
        };
        match result {
            Ok(msg) => {
                self.wb.status = Some(msg);
                self.style_panel = None;
            }
            Err(e) => self.wb.status = Some(format!("Style error: {e}")),
        }
    }

    pub fn delete_style(&mut self, name: &str) {
        match self.wb.delete_named_style(name) {
            Ok(()) => self.wb.status = Some(format!("Style {name} deleted")),
            Err(e) => self.wb.status = Some(format!("Style error: {e}")),
        }
    }

    pub(super) fn open_link_panel(&mut self) {
        self.find_state = None;
        self.command_palette = None;
        self.cf_panel = None;
        self.names_panel = None;
        self.open_menu = None;
        self.link_panel = Some(LinkPanel {
            target: String::new(),
            label: String::new(),
            input: 0,
        });
    }

    pub(super) fn cf_rule_type_name(&self) -> &'static str {
        const TYPES: &[&str] = &[
            "Cell Is",
            "Text",
            "Duplicates",
            "Unique",
            "Blanks",
            "Not Blanks",
            "Errors",
            "No Errors",
            "Above Average",
            "Below Average",
        ];
        TYPES[self
            .cf_panel
            .as_ref()
            .map(|p| p.rule_type.min(TYPES.len() - 1))
            .unwrap_or(0)]
    }

    pub(super) fn cf_operator_name(&self) -> &'static str {
        const OPS: &[&str] = &["=", ">", "<", ">=", "<=", "<>"];
        const TOPS: &[&str] = &["contains", "begins with", "ends with", "equals"];
        let Some(p) = &self.cf_panel else {
            return "=";
        };
        if p.rule_type == 0 {
            OPS[p.operator.min(OPS.len() - 1)]
        } else {
            TOPS[p.operator.min(TOPS.len() - 1)]
        }
    }

    /// The engine spellings (rule_type, operator) for the CF rule being typed
    /// in the panel; shared by the live preview and `add_cf_rule`.
    pub(super) fn pending_cf_params(&self) -> (String, String) {
        let rule_type = self.cf_rule_type_name();
        let operator = self.cf_operator_name().to_string();
        let engine_type = match rule_type {
            "Cell Is" => "cellis",
            "Text" => "text",
            "Duplicates" => "duplicates",
            "Unique" => "unique",
            "Blanks" => "blanks",
            "Not Blanks" => "notblanks",
            "Errors" => "errors",
            "No Errors" => "noerrors",
            "Above Average" => "abovemean",
            "Below Average" => "belowmean",
            _ => "cellis",
        };
        let op = if engine_type == "cellis" {
            operator
        } else {
            match operator.as_str() {
                "begins with" => "begins".to_string(),
                "ends with" => "ends".to_string(),
                "equals" => "equals".to_string(),
                _ => "contains".to_string(),
            }
        };
        (engine_type.to_string(), op)
    }

    pub(super) fn add_cf_rule(&mut self) {
        let Some(p) = &self.cf_panel else {
            return;
        };
        let value = p.value.clone();
        let fill = self
            .cf_panel
            .as_ref()
            .and_then(|p| p.fill_idx)
            .map(|i| STYLE_COLORS[i.min(STYLE_COLORS.len() - 1)].to_string())
            .unwrap_or_default();
        let font = self
            .cf_panel
            .as_ref()
            .and_then(|p| p.font_idx)
            .map(|i| STYLE_COLORS[i.min(STYLE_COLORS.len() - 1)].to_string())
            .unwrap_or_default();
        let range = self.wb.selection_status();
        let (engine_type, op) = self.pending_cf_params();
        let result = self
            .wb
            .add_cf_rule(&engine_type, &op, &value, &range, &fill, &font);
        match result {
            Ok(()) => {
                self.wb.status = Some("Conditional formatting rule added".to_string());
                if let Some(p) = &mut self.cf_panel {
                    p.value.clear();
                }
            }
            Err(e) => {
                self.wb.status = Some(format!("CF error: {e}"));
            }
        }
    }

    pub(super) fn delete_cf_rule(&mut self, index: u32) {
        let _ = self.wb.delete_cf_rule(index);
    }

    pub(super) fn clear_cf_rules(&mut self) {
        self.wb.clear_cf_rules();
    }

    pub(super) fn add_named_range(&mut self) {
        let Some(p) = &self.names_panel else {
            return;
        };
        let name = p.name.trim().to_string();
        let formula = p.formula.trim().to_string();
        if name.is_empty() || formula.is_empty() {
            self.wb.status = Some("Name and formula required".to_string());
            return;
        }
        match self.wb.add_defined_name(&name, None, &formula) {
            Ok(()) => {
                self.wb.status = Some(format!("Defined name {name} added"));
                if let Some(p) = &mut self.names_panel {
                    p.name.clear();
                    p.formula.clear();
                }
            }
            Err(e) => {
                self.wb.status = Some(format!("Name error: {e}"));
            }
        }
    }

    pub(super) fn delete_named_range(&mut self, name: &str) {
        let _ = self.wb.delete_defined_name(name, None);
    }

    pub(super) fn set_link_now(&mut self) {
        let Some(p) = &self.link_panel else {
            return;
        };
        let target = p.target.trim().to_string();
        if target.is_empty() {
            self.wb.status = Some("Target required".to_string());
            return;
        }
        let label = if p.label.trim().is_empty() {
            None
        } else {
            Some(p.label.trim().to_string())
        };
        match self.wb.set_link(&target, label.as_deref()) {
            Ok(()) => {
                self.wb.status = Some("Hyperlink set".to_string());
                self.link_panel = None;
            }
            Err(e) => {
                self.wb.status = Some(format!("Link error: {e}"));
            }
        }
    }

    pub(super) fn delete_link_now(&mut self) {
        let _ = self.wb.delete_link();
        self.wb.status = Some("Hyperlink removed".to_string());
    }

    /// Is the style name box open?
    pub fn style_panel_open(&self) -> bool {
        self.style_panel.is_some()
    }

    /// Text currently in the style name box (`None` when the box is closed).
    pub fn style_panel_name(&self) -> Option<String> {
        self.style_panel.as_ref().map(|p| p.name.clone())
    }

    /// Replace the text in the style name box (the keyboard path appends
    /// characters; this sets the whole value).
    pub fn set_style_panel_name(&mut self, name: &str) {
        if let Some(p) = &mut self.style_panel {
            p.name = name.to_string();
        }
    }

    pub fn apply_named_style(&mut self, name: &str) {
        match self.wb.apply_named_style(name) {
            Ok(()) => {
                self.wb.status = Some(format!("Applied style {name}"));
            }
            Err(e) => {
                self.wb.status = Some(format!("Style error: {e}"));
            }
        }
    }

    pub(super) fn set_theme(&mut self, name: &str) {
        match self.wb.set_theme(name) {
            Ok(()) => {
                self.wb.status = Some(format!("Theme set to {name}"));
            }
            Err(e) => {
                self.wb.status = Some(format!("Theme error: {e}"));
            }
        }
    }

    pub(super) fn freeze_first_row(&mut self) {
        let _ = self.wb.set_frozen_rows(1);
        let _ = self.wb.set_frozen_cols(0);
    }

    pub(super) fn freeze_first_col(&mut self) {
        let _ = self.wb.set_frozen_rows(0);
        let _ = self.wb.set_frozen_cols(1);
    }

    pub(super) fn freeze_both(&mut self) {
        let _ = self.wb.set_frozen_rows(1);
        let _ = self.wb.set_frozen_cols(1);
    }

    pub(super) fn unfreeze(&mut self) {
        let _ = self.wb.unfreeze();
    }

    pub(super) fn zoom_in(&mut self) {
        self.zoom = (self.zoom * 1.25).min(4.0);
    }

    pub(super) fn zoom_out(&mut self) {
        self.zoom = (self.zoom / 1.25).max(0.25);
    }

    pub(super) fn zoom_reset(&mut self) {
        self.zoom = 1.0;
    }

    pub(super) fn hide_selection(&mut self) {
        let _ = self.wb.hide_selection();
    }

    pub(super) fn unhide_selection(&mut self) {
        let _ = self.wb.unhide_selection();
    }

    // ---- clipboard ------------------------------------------------------

    pub(super) fn copy(&mut self, cx: &mut App) {
        if self.wb.copy_selection().is_ok() {
            let payload = format!("RDSX1:{}", self.wb.selection_json());
            cx.write_to_clipboard(ClipboardItem::new_string(payload));
        }
    }

    pub(super) fn cut(&mut self, cx: &mut App) {
        if self.read_only {
            return;
        }
        if self.wb.cut_selection().is_ok() {
            let payload = format!("RDSX1:{}", self.wb.selection_json());
            cx.write_to_clipboard(ClipboardItem::new_string(payload));
        }
    }

    pub(super) fn paste(&mut self, cx: &mut App) {
        if self.read_only {
            return;
        }
        if let Some(item) = cx.read_from_clipboard() {
            if let Some(text) = item.text() {
                if let Some(payload) = text.strip_prefix("RDSX1:") {
                    let _ = self.wb.paste_json(payload);
                    return;
                }
                if !text.is_empty() {
                    let _ = self.wb.paste_csv(&text);
                    return;
                }
            }
        }
        let _ = self.wb.paste();
    }

    // ---- files ----------------------------------------------------------

    pub(super) fn save(&mut self, cx: &mut App) {
        if self.wb.file_path.is_some() {
            match self.wb.save(None) {
                Ok(_) => {}
                Err(e) => self.wb.status = Some(e),
            }
            return;
        }
        let Some(view) = self.view_handle.clone() else {
            return;
        };
        let rx = cx.prompt_for_new_path(std::path::Path::new("."), Some("Book1.xlsx"));
        cx.spawn(async move |cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                cx.update(|app| {
                    view.update(app, |this, cx| {
                        match this.wb.save(Some(path)) {
                            Ok(p) => this.wb.status = Some(format!("Saved {}", p.display())),
                            Err(e) => this.wb.status = Some(e),
                        }
                        cx.notify();
                    });
                });
            }
        })
        .detach();
    }

    pub(super) fn save_as(&mut self, cx: &mut App) {
        let Some(view) = self.view_handle.clone() else {
            return;
        };
        let rx = cx.prompt_for_new_path(std::path::Path::new("."), Some("Book1.xlsx"));
        cx.spawn(async move |cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                cx.update(|app| {
                    view.update(app, |this, cx| {
                        match this.wb.save(Some(path)) {
                            Ok(p) => this.wb.status = Some(format!("Saved {}", p.display())),
                            Err(e) => this.wb.status = Some(e),
                        }
                        cx.notify();
                    });
                });
            }
        })
        .detach();
    }

    pub(super) fn open(&mut self, cx: &mut App) {
        let Some(view) = self.view_handle.clone() else {
            return;
        };
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from("Open workbook")),
        });
        cx.spawn(async move |cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(path) = paths.into_iter().next() {
                    cx.update(|app| {
                        view.update(app, |this, cx| {
                            match WorkbookState::open(path.clone()) {
                                Ok(wb) => {
                                    this.wb = wb;
                                    this.wb.status = Some(format!("Opened {}", path.display()));
                                    this.push_recent(&path.display().to_string());
                                    this.reset_view();
                                }
                                Err(e) => this.wb.status = Some(e),
                            }
                            cx.notify();
                        });
                    });
                }
            }
        })
        .detach();
    }

    pub(super) fn new_workbook(&mut self) {
        match WorkbookState::new_empty() {
            Ok(wb) => {
                self.wb = wb;
            }
            Err(e) => self.wb.status = Some(e),
        }
        self.reset_view();
    }

    // ---- batch 10: workbook management (recent files, view reset) ---------

    /// Persisted recent-file list location (user profile dir).
    pub(super) fn recent_file_path() -> std::path::PathBuf {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_else(|_| ".".to_string());
        std::path::Path::new(&home).join(".rds-excel-recent.txt")
    }

    pub(super) fn load_recent_files(&mut self) {
        let p = Self::recent_file_path();
        if let Ok(s) = std::fs::read_to_string(p) {
            self.recent_files = s
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect();
            self.recent_files.truncate(8);
        }
    }

    /// Pinned-workbook path file (sidebar "pinned" group, batch 13).
    pub(super) fn pinned_file_path() -> std::path::PathBuf {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap_or_else(|_| ".".to_string());
        std::path::Path::new(&home).join(".rds-excel-pinned.txt")
    }

    pub(super) fn load_pinned_files(&mut self) {
        let p = Self::pinned_file_path();
        if let Ok(s) = std::fs::read_to_string(p) {
            self.sidebar_pinned = s
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .collect();
        }
    }

    pub(super) fn save_pinned_files(&self) {
        let p = Self::pinned_file_path();
        let mut s = String::new();
        for f in &self.sidebar_pinned {
            s.push_str(f);
            s.push('\n');
        }
        let _ = std::fs::write(p, s);
    }

    pub(super) fn toggle_pin(&mut self, path: &str) {
        if let Some(pos) = self.sidebar_pinned.iter().position(|p| p == path) {
            self.sidebar_pinned.remove(pos);
        } else {
            self.sidebar_pinned.insert(0, path.to_string());
        }
        self.save_pinned_files();
    }

    pub(super) fn save_recent_files(&self) {
        let p = Self::recent_file_path();
        let mut s = String::new();
        for f in &self.recent_files {
            s.push_str(f);
            s.push('\n');
        }
        let _ = std::fs::write(p, s);
    }

    pub(super) fn push_recent(&mut self, path: &str) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_string());
        self.recent_files.truncate(8);
        self.save_recent_files();
    }

    /// Open a workbook by path directly (used by the Recent Files flyout).
    pub(super) fn open_path(&mut self, path: &str) {
        match WorkbookState::open(path) {
            Ok(wb) => {
                self.wb = wb;
                self.wb.status = Some(format!("Opened {path}"));
                self.push_recent(path);
            }
            Err(e) => self.wb.status = Some(e),
        }
        self.reset_view();
    }

    /// Bring the UI state back to a clean slate after opening/creating a
    /// workbook: reset zoom, close all overlays and panels, select A1.
    pub(super) fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.find_state = None;
        self.command_palette = None;
        self.cf_panel = None;
        self.names_panel = None;
        self.link_panel = None;
        self.open_menu = None;
        self.sub_panel = None;
        self.drawer = None;
        self.renaming = None;
        self.recent_menu = false;
        self.theme_system = false;
        let _ = self.wb.scroll_to(1, 1);
        let _ = self.wb.set_selected_cell(1, 1);
    }

    // ---- actions --------------------------------------------------------

    pub(super) fn insert_sheet(&mut self) {
        let _ = self.wb.add_sheet();
    }

    pub(super) fn duplicate_sheet(&mut self) {
        let _ = self.wb.duplicate_sheet();
    }

    pub(super) fn delete_sheet(&mut self) {
        let _ = self.wb.delete_sheet();
    }

    pub(super) fn insert_row(&mut self) {
        let (row, _) = self.wb.selected_cell();
        if let Err(e) = self.wb.insert_rows(row, 1) {
            self.alert = Some(("Insert Row".into(), format!("Could not insert row: {e}")));
        }
    }

    pub(super) fn delete_row(&mut self) {
        let (row, _) = self.wb.selected_cell();
        if let Err(e) = self.wb.delete_rows(row, 1) {
            self.alert = Some(("Delete Row".into(), format!("Could not delete row: {e}")));
        }
    }

    pub(super) fn insert_column(&mut self) {
        let (_, col) = self.wb.selected_cell();
        if let Err(e) = self.wb.insert_columns(col, 1) {
            self.alert = Some(("Insert Column".into(), format!("Could not insert column: {e}")));
        }
    }

    pub(super) fn delete_column(&mut self) {
        let (_, col) = self.wb.selected_cell();
        if let Err(e) = self.wb.delete_columns(col, 1) {
            self.alert = Some(("Delete Column".into(), format!("Could not delete column: {e}")));
        }
    }

    pub(super) fn set_bold(&mut self) {
        let _ = self.wb.toggle_bold();
    }

    pub(super) fn set_italic(&mut self) {
        let _ = self.wb.toggle_italic();
    }

    // ---- style actions (batch 2) ------------------------------------------

    pub(super) fn toggle_underline(&mut self) {
        let _ = self.wb.toggle_underline();
    }

    pub(super) fn toggle_strike(&mut self) {
        let _ = self.wb.toggle_strike();
    }

    pub(super) fn set_font_size(&mut self, size: i32) {
        let _ = self.wb.set_font_size(size);
    }

    pub(super) fn font_size_delta(&mut self, delta: i32) {
        let _ = self.wb.font_size_delta(delta);
    }

    pub(super) fn set_font_color(&mut self, color: &str) {
        let _ = self.wb.set_font_color(color);
    }

    pub(super) fn set_fill_color(&mut self, color: &str) {
        let _ = self.wb.set_fill_color(color);
    }

    /// Alt+ArrowUp/ArrowDown — previous / next sheet (IronCalc keyboard).
    pub(super) fn switch_sheet_relative(&mut self, up: bool) {
        let n = self.wb.sheet_count();
        if n <= 1 {
            return;
        }
        let cur = self.wb.sheet() as usize;
        let next = if up {
            cur.saturating_sub(1)
        } else {
            (cur + 1).min(n - 1)
        };
        if next != cur {
            let _ = self.wb.set_selected_sheet(next as u32);
        }
    }

    pub(super) fn set_h_align(&mut self, align: &str) {
        let _ = self.wb.set_h_align(align);
    }

    pub(super) fn set_v_align(&mut self, align: &str) {
        let _ = self.wb.set_v_align(align);
    }

    pub(super) fn toggle_wrap(&mut self) {
        let (row, col) = self.wb.selected_cell();
        let st = self.wb.cell_style_view(row, col);
        let _ = self.wb.set_wrap_text(!st.wrap);
    }

    pub(super) fn set_num_fmt(&mut self, fmt: &str) {
        let _ = self.wb.set_num_fmt(fmt);
    }

    /// Toggle a toolbar dropdown (batch 8): "123" number format, font color,
    /// fill color. Opens below the toolbar at the last clicked button x.
    pub(super) fn toggle_toolbar_drop(&mut self, kind: SubPanel) {
        self.toolbar_drop = if self.toolbar_drop == Some(kind) {
            None
        } else {
            Some(kind)
        };
        // The border picker's nested colour / line-style submenu belongs to
        // the popover, so it closes with it (batch 19).
        self.border_sub = None;
        if self.toolbar_drop.is_none() {
            self.reset_border_picker();
        }
        self.merge_menu = false;
    }

    /// Clear the transient border-picker state when its popover closes,
    /// matching IronCalc's reset of pressed type / colour / line style.
    pub(super) fn reset_border_picker(&mut self) {
        self.border_kind = None;
        self.border_sub = None;
        self.border_color = "#000000".to_string();
        self.border_style = "thin".to_string();
    }

    /// Increase/decrease decimal places of the current number format
    /// (IronCalc toolbar DecimalsArrowLeft/Right behavior).
    pub(super) fn decimals_delta(&mut self, delta: i32) {
        let (row, col) = self.wb.selected_cell();
        let fmt = self.wb.cell_style_view(row, col).num_fmt;
        let next = adjust_decimal_places(&fmt, delta);
        let _ = self.wb.set_num_fmt(&next);
    }

    pub(super) fn clear_formatting(&mut self) {
        let _ = self.wb.clear_formatting();
    }

    /// Returns `true` when this click actually belongs to a picker that is
    /// open (or has just acted), so the caller must not treat it as a click
    /// on its own surface. Closes the open pickers as a side effect (batch 17:
    /// a border-preset click used to leak through to the formula bar and
    /// start editing).
    pub(super) fn click_was_for_picker(&mut self) -> bool {
        if self.drop_hit {
            self.drop_hit = false;
            return true;
        }
        let open = self.toolbar_drop.is_some()
            || self.sub_panel.is_some()
            || self.merge_menu
            || self.name_drop
            || self.adv_color.is_some();
        if open {
            self.toolbar_drop = None;
            self.sub_panel = None;
            self.merge_menu = false;
            self.name_drop = false;
            // Batch 20 popover behaves like IronCalc's backdrop: an outside
            // click closes it and is swallowed instead of reaching the sheet.
            self.cancel_advanced_color();
            self.reset_border_picker();
        }
        open
    }

    /// Apply a border preset to the selection (batch 17). `kind` is the
    /// Excel preset name ("all" / "outer" / "inner" / "centerh" / "centerv" /
    /// edge names / "none"), `style_name` the OOXML line style and `color`
    /// the `#RRGGBB` border colour (batch 19 makes both user-selectable).
    pub fn apply_border(&mut self, kind: &str, style_name: &str, color: &str) {
        match self.wb.set_selection_border(kind, style_name, color) {
            Ok(()) => {
                self.border_style = style_name.to_string();
                if !color.trim().is_empty() {
                    self.border_color = color.trim().to_string();
                }
                self.wb.status = Some(format!(
                    "Border: {kind} ({style_name}, {})",
                    self.border_color
                ));
            }
            Err(e) => {
                self.wb.status = Some(format!("Border failed: {e}"));
            }
        }
    }

    /// IronCalc `BorderPicker` toggle: clicking the already-pressed border
    /// type clears the selection's borders; any other type applies with the
    /// picker's current colour and line style (batch 19).
    pub fn toggle_border(&mut self, kind: &str) {
        if kind == "none" {
            self.border_kind = None;
            self.apply_border("none", &self.border_style.clone(), &self.border_color.clone());
            return;
        }
        let next = if self.border_kind.as_deref() == Some(kind) {
            "none"
        } else {
            kind
        };
        self.border_kind = if next == "none" {
            None
        } else {
            Some(next.to_string())
        };
        let style = self.border_style.clone();
        let color = self.border_color.clone();
        self.apply_border(next, &style, &color);
    }

    /// Select the border line style; re-applies when a border type is pressed.
    pub fn set_border_style(&mut self, style_name: &str) {
        self.border_style = style_name.to_string();
        self.border_sub = None;
        if let Some(kind) = self.border_kind.clone() {
            let color = self.border_color.clone();
            self.apply_border(&kind, style_name, &color);
        }
    }

    /// Select the border colour; re-applies when a border type is pressed.
    pub fn set_border_color(&mut self, hex: &str) {
        self.border_color = hex.to_string();
        self.border_sub = None;
        if let Some(kind) = self.border_kind.clone() {
            let style = self.border_style.clone();
            self.apply_border(&kind, &style, hex);
        }
    }

    /// Opens the text / fill colour palette (test + snapshot hook for batch 20).
    pub fn open_color_palette(&mut self, fill: bool) {
        self.toolbar_drop = Some(if fill {
            SubPanel::FillColor
        } else {
            SubPanel::TextColor
        });
        self.border_sub = None;
    }

    /// Test/automation accessors for the border picker state (batch 19).
    pub fn border_state(&self) -> (Option<String>, String, String) {
        (
            self.border_kind.clone(),
            self.border_style.clone(),
            self.border_color.clone(),
        )
    }

    /// Whether the current selection already has the given style toggle.
    pub(super) fn has_style(&self, which: StyleFlag) -> bool {
        let (row, col) = self.wb.selected_cell();
        let st = self.wb.cell_style_view(row, col);
        match which {
            StyleFlag::Bold => st.bold,
            StyleFlag::Italic => st.italic,
            StyleFlag::Underline => st.underline,
            StyleFlag::Strike => st.strike,
            StyleFlag::Wrap => st.wrap,
        }
    }

    // ---- sheet management ------------------------------------------------

    pub(super) fn rename_active_sheet(&mut self, name: &str) {
        let _ = self.wb.rename_sheet(name);
    }

    pub(super) fn hide_sheet(&mut self) {
        let _ = self.wb.hide_active_sheet();
    }

    pub(super) fn unhide_sheet(&mut self, sheet: u32) {
        let _ = self.wb.unhide_sheet(sheet);
    }

    pub(super) fn set_sheet_color(&mut self, color: &str) {
        let _ = self.wb.set_sheet_color(color);
    }

    // ---- merge -----------------------------------------------------------

    pub(super) fn merge_cells(&mut self) {
        if let Err(e) = self.wb.merge_selection() {
            self.alert = Some((
                "Merge Cells".to_string(),
                format!("Could not merge the selected cells: {e}"),
            ));
        }
    }

    pub(super) fn merge_cells_center(&mut self) {
        if let Err(e) = self.wb.merge_selection_center() {
            self.alert = Some((
                "Merge & Center".to_string(),
                format!("Could not merge the selected cells: {e}"),
            ));
        }
    }

    pub(super) fn unmerge_cells(&mut self) {
        if let Err(e) = self.wb.unmerge_selection() {
            self.alert = Some((
                "Unmerge Cells".to_string(),
                format!("Could not unmerge the selected cells: {e}"),
            ));
        }
    }

    // ---- selection helpers ----------------------------------------------

    pub(super) fn select_all(&mut self) {
        let _ = self.wb.select_all();
    }

    /// Excel-style Ctrl+A (VisiGrid select_all): the first press inside a
    /// data block selects the current data region; a second press (or Ctrl+A
    /// outside any data) selects the whole sheet.
    pub(super) fn select_all_smart(&mut self) {
        let v = self.wb.view();
        let (r1, c1, r2, c2) = self.current_region(v.row, v.column);
        let region_multi = r1 != r2 || c1 != c2;
        let range = v.range;
        let is_range = range[0] != range[2] || range[1] != range[3];
        if region_multi && !(is_range && range == [r1, c1, r2, c2]) {
            let _ = self.wb.select_range(r1, c1, r2, c2);
        } else {
            let _ = self.wb.select_all();
        }
    }

    /// The contiguous non-empty rectangle containing (row, col), growing in
    /// all four directions until each neighbouring row/column in the current
    /// span is empty. Falls back to the single cell when it has no data.
    /// Scan is capped to bound the cost on huge data blocks.
    pub(super) fn current_region(&self, row: i32, col: i32) -> (i32, i32, i32, i32) {
        let has = |r: i32, c: i32| !self.wb.display_value(r, c).trim().is_empty();
        let mut r1 = row;
        let mut r2 = row;
        let mut c1 = col;
        let mut c2 = col;
        if !has(row, col) {
            return (row, col, row, col);
        }
        let mut guard = 0;
        loop {
            let mut grown = false;
            if r1 > 1 && (c1..=c2).any(|c| has(r1 - 1, c)) {
                r1 -= 1;
                grown = true;
            }
            if r2 < 1048576 && (c1..=c2).any(|c| has(r2 + 1, c)) {
                r2 += 1;
                grown = true;
            }
            if c1 > 1 && (r1..=r2).any(|r| has(r, c1 - 1)) {
                c1 -= 1;
                grown = true;
            }
            if c2 < 16384 && (r1..=r2).any(|r| has(r, c2 + 1)) {
                c2 += 1;
                grown = true;
            }
            guard += 1;
            if !grown || guard > 64 {
                break;
            }
        }
        (r1, c1, r2, c2)
    }

    pub(super) fn select_row(&mut self, row: i32) {
        let _ = self.wb.select_row(row);
    }

    pub(super) fn select_column(&mut self, col: i32) {
        let _ = self.wb.select_column(col);
    }

    // ---- column / row resize (drag) -------------------------------------

    pub(super) fn start_col_resize(&mut self, col: i32, x: f64) {
        let w0 = self.wb.column_width(col);
        self.resize_col = Some(ColResize { col, x0: x, w0 });
    }

    pub(super) fn update_col_resize(&mut self, x: f64) {
        if let Some(rs) = self.resize_col {
            let w = (rs.w0 + (x - rs.x0)).max(8.0);
            let _ = self.wb.set_column_width(rs.col, w);
        }
    }

    pub(super) fn end_col_resize(&mut self) {
        self.resize_col = None;
    }

    pub(super) fn start_row_resize(&mut self, row: i32, y: f64) {
        let h0 = self.wb.row_height(row);
        self.resize_row = Some(RowResize { row, y0: y, h0 });
    }

    pub(super) fn update_row_resize(&mut self, y: f64) {
        if let Some(rs) = self.resize_row {
            let h = (rs.h0 + (y - rs.y0)).max(4.0);
            let _ = self.wb.set_row_height(rs.row, h);
        }
    }

    pub(super) fn end_row_resize(&mut self) {
        self.resize_row = None;
    }

    // ---- sheet tab drag (reorder) ---------------------------------------

    pub(super) fn start_sheet_drag(&mut self, from: u32) {
        self.sheet_drag = Some(SheetDrag { from });
    }

    pub(super) fn end_sheet_drag(&mut self, x: f64) {
        if let Some(d) = self.sheet_drag.take() {
            let mut target = None;
            for tb in &self.tab_bounds {
                if x >= tb.x0 && x < tb.x1 {
                    target = Some(tb.sheet);
                    break;
                }
            }
            if let Some(t) = target {
                if t != d.from {
                    let _ = self.wb.move_sheet_by_index(d.from, t);
                }
            }
        }
    }

    pub(super) fn toggle_gridlines(&mut self) {
        self.grid_lines = !self.grid_lines;
    }

    /// Toggle the IronCalc-style merge dropdown (Merge / Merge & Center / Unmerge).
    pub(super) fn toggle_merge_menu(&mut self) {
        self.merge_menu = !self.merge_menu;
    }

    pub(super) fn exit(&mut self, cx: &mut App) {
        cx.quit();
    }

    // ---- grid geometry --------------------------------------------------

    /// Visible columns: frozen columns pinned left, then the scroll window.
    pub(super) fn update_link_hover(&mut self, window: &mut Window, wx: f32, wy: f32) -> bool {
        let hit = if self.wb.editing.is_some() || self.read_only {
            None
        } else {
            let gy = wy - GRID_TOP;
            let gx = wx;
            if gy < COL_HEADER_H || gx < ROW_HEADER_W {
                None
            } else {
                match (self.row_at_y(gy), self.col_at_x(gx)) {
                    (Some(r), Some(c)) => {
                        if let Some((target, tooltip, internal)) = self.wb.link_at(r, c) {
                            if let (Some((x, w)), Some((y, h))) = (
                                self.col_geometry(window, c),
                                self.row_geometry(window, r),
                            ) {
                                Some(LinkHoverCell {
                                    row: r,
                                    col: c,
                                    x,
                                    y,
                                    w,
                                    h,
                                    target,
                                    tooltip,
                                    internal,
                                })
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            }
        };
        let changed = match (&self.link_hover, &hit) {
            (None, None) => false,
            (Some(a), Some(b)) => {
                a.row != b.row || a.col != b.col || a.target != b.target
            }
            _ => true,
        };
        self.link_hover = hit;
        changed
    }

    /// Follow a hyperlink: internal links navigate the workbook, external
    /// links open in the system browser.
    pub(super) fn follow_link(&mut self, target: &str, internal: bool, cx: &mut App) {
        self.link_hover = None;
        if internal {
            // "Sheet2!B3" or "Sheet2" → switch sheet and select the cell.
            let (sheet_part, cell_part) = match target.split_once('!') {
                Some((s, c)) => (s.trim(), Some(c.trim().to_string())),
                None => (target.trim(), None),
            };
            let sheets = self.wb.sheet_properties();
            if let Some(idx) = sheets.iter().position(|p| p.name == sheet_part) {
                let idx = idx as u32;
                let _ = self.wb.set_selected_sheet(idx);
                if let Some(cell) = cell_part {
                    if let Some((row, col)) = parse_cell_ref(&cell) {
                        let _ = self.wb.set_selected_cell(row, col);
                    }
                }
            } else if let Some(cell) = cell_part {
                if let Some((row, col)) = parse_cell_ref(&cell) {
                    let _ = self.wb.set_selected_cell(row, col);
                }
            }
            self.wb.status = Some(format!("Linked to {target}"));
            return;
        }
        // External URL / mailto: open with the system default handler.
        let url = target.to_string();
        cx.spawn(async move |_cx| {
            let _ = std::process::Command::new("cmd")
                .arg("/c")
                .arg("start")
                .arg("")
                .arg(&url)
                .spawn();
        })
        .detach();
        self.wb.status = Some(format!("Opening {target}"));
    }

    // ---- batch 5: prompt dialog & mode toggles -----------------------------

    pub(super) fn open_prompt(&mut self, kind: PromptKind) {
        let text = match kind {
            PromptKind::ColumnWidth { col, .. } => {
                format!("{}", self.wb.column_width(col))
            }
            PromptKind::RowHeight { row, .. } => {
                format!("{}", self.wb.row_height(row))
            }
            PromptKind::NumFmt => {
                let st = self.wb.cell_style_view(self.wb.view().row, self.wb.view().column);
                st.num_fmt
            }
        };
        self.prompt = Some(PromptState { kind, text });
    }

    pub(super) fn apply_prompt(&mut self) {
        let Some(p) = self.prompt.take() else {
            return;
        };
        match p.kind {
            PromptKind::ColumnWidth { col, count } => {
                let value: f64 = p.text.parse().unwrap_or(0.0);
                for c in col..col + count {
                    let _ = self.wb.set_column_width(c, value);
                }
                self.wb.status = Some(format!("Column width set to {value}"));
            }
            PromptKind::RowHeight { row, count } => {
                let value: f64 = p.text.parse().unwrap_or(0.0);
                for r in row..row + count {
                    let _ = self.wb.set_row_height(r, value);
                }
                self.wb.status = Some(format!("Row height set to {value}"));
            }
            PromptKind::NumFmt => {
                self.set_num_fmt(p.text.trim());
            }
        }
    }

    pub(super) fn toggle_read_only(&mut self) {
        self.read_only = !self.read_only;
        // Leave transient UI while read-only is active.
        if self.read_only {
            self.grid_menu = None;
            self.grid_menu_kind = None;
            self.drawer = None;
            self.prompt = None;
            self.sub_panel = None;
            self.find_state = None;
            self.command_palette = None;
            self.renaming = None;
            self.open_menu = None;
            self.wb.editing = None;
        }
        self.wb.status = Some(if self.read_only {
            "Read-only mode: editing disabled".to_string()
        } else {
            "Read-only mode off".to_string()
        });
    }

    /// Cycle the freeze setting: first row → first column → both → none.
    pub(super) fn cycle_freeze(&mut self) {
        let (fr, fc) = (self.wb.frozen_rows(), self.wb.frozen_cols());
        match (fr > 0, fc > 0) {
            (false, false) => self.freeze_first_row(),
            (true, false) => self.freeze_first_col(),
            (false, true) => self.freeze_both(),
            (true, true) => self.unfreeze(),
        }
    }
}

/// Parse an absolute cell reference like "A1" or "$B$3" into (row, col).
fn parse_cell_ref(s: &str) -> Option<(i32, i32)> {
    let s = s.replace('$', "");
    let split = s
        .char_indices()
        .find(|(_, c)| c.is_ascii_digit())
        .map(|(i, _)| i)?;
    let (letters, digits) = (&s[..split], &s[split..]);
    if letters.is_empty() || digits.is_empty() {
        return None;
    }
    let mut col = 0i32;
    for ch in letters.chars() {
        col = col * 26 + (ch.to_ascii_uppercase() as i32 - 'A' as i32 + 1);
    }
    let row: i32 = digits.parse().ok()?;
    Some((row, col))
}

