//! Keyboard/shortcut handling and dialog open/close
//! (split from app.rs).
use super::*;
use gpui_kit::*;

impl AppView {
    pub(super) fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<AppView>) {
        let k = &ev.keystroke;
        let m = k.modifiers;
        let key = k.key.as_str();
        let editing = self.wb.editing.is_some();

        if m.control || m.platform {
            self.on_shortcut(key, m, &mut *cx);
            cx.notify();
            return;
        }

        // Sheet-tab rename mode has priority.
        if self.renaming.is_some() {
            match key {
                "enter" => {
                    let name = self.renaming.take().map(|r| r.text).unwrap_or_default();
                    if !name.is_empty() {
                        self.rename_active_sheet(&name);
                    }
                }
                "escape" => self.renaming = None,
                "backspace" => {
                    if let Some(r) = &mut self.renaming {
                        r.text.pop();                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt {
                            if let Some(r) = &mut self.renaming {
                                r.text.push_str(ch);
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Find / Replace dialog captures typing while open.
        if self.find_state.is_some() {
            match key {
                "escape" => self.find_state = None,
                "enter" => {
                    if self.find_state.as_ref().is_some_and(|f| matches!(f.input, FindInput::Replace)) {
                        self.replace_current();
                    } else {
                        self.find_next();
                    }
                }
                "tab" => {
                    if let Some(f) = &mut self.find_state {
                        f.input = match f.input {
                            FindInput::Query => FindInput::Replace,
                            FindInput::Replace => FindInput::Query,
                        };
                    }
                }
                "backspace" => {
                    if let Some(f) = &mut self.find_state {
                        match f.input {
                            FindInput::Query => {
                                f.query.pop();
                            }
                            FindInput::Replace => {
                                f.replace.pop();
                            }
                        }
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            if let Some(f) = &mut self.find_state {
                                match f.input {
                                    FindInput::Query => f.query.push_str(ch),
                                    FindInput::Replace => f.replace.push_str(ch),
                                }
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Command palette captures typing while open.
        if self.command_palette.is_some() {
            match key {
                "escape" => self.command_palette = None,
                "enter" => {
                    self.run_palette(&mut *cx);
                    self.command_palette = None;
                }
                "arrowdown" => {
                    if let Some(p) = &mut self.command_palette {
                        p.selected += 1;
                    }
                }
                "arrowup" => {
                    if let Some(p) = &mut self.command_palette {
                        p.selected = p.selected.saturating_sub(1);
                    }
                }
                "backspace" => {
                    if let Some(p) = &mut self.command_palette {
                        p.query.pop();
                        p.selected = 0;
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            if let Some(p) = &mut self.command_palette {
                                p.query.push_str(ch);
                                p.selected = 0;
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Conditional-formatting dialog captures typing while open.
        if self.cf_panel.is_some() {
            match key {
                "escape" => self.cf_panel = None,
                "enter" => {
                    self.add_cf_rule();
                }
                "backspace" => {
                    if let Some(p) = &mut self.cf_panel {
                        p.value.pop();
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            if let Some(p) = &mut self.cf_panel {
                                p.value.push_str(ch);
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Advanced colour picker (batch 20): Escape closes it, Enter applies,
        // and while the hex field has focus it swallows hex typing.
        if let Some(a) = &self.adv_color {
            let in_hex = a.hex_focus;
            if key == "escape" {
                self.cancel_advanced_color();
                cx.notify();
                return;
            }
            if in_hex {
                match key {
                    "enter" => self.apply_advanced_color(),
                    "backspace" => self.advanced_color_type(None),
                    _ => {
                        if let Some(ch) = &k.key_char {
                            if !m.alt && !m.control {
                                if let Some(c) = ch.chars().next() {
                                    self.advanced_color_type(Some(c));
                                }
                            }
                        }
                    }
                }
                cx.notify();
                return;
            }
        }

        // Named-style name box captures typing while active (batch 16).
        if self.style_panel.is_some() {
            match key {
                "escape" => self.style_panel = None,
                "enter" => self.commit_style_name(),
                "backspace" => {
                    if let Some(p) = &mut self.style_panel {
                        p.name.pop();
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            if let Some(p) = &mut self.style_panel {
                                p.name.push_str(ch);
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Name-manager dialog captures typing while open.
        if self.names_panel.is_some() {
            match key {
                "escape" => self.names_panel = None,
                "enter" => {
                    self.add_named_range();
                }
                "tab" => {
                    if let Some(p) = &mut self.names_panel {
                        p.input = 1 - p.input;
                    }
                }
                "backspace" => {
                    if let Some(p) = &mut self.names_panel {
                        if p.input == 0 {
                            p.name.pop();
                        } else {
                            p.formula.pop();
                        }
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            if let Some(p) = &mut self.names_panel {
                                if p.input == 0 {
                                    p.name.push_str(ch);
                                } else {
                                    p.formula.push_str(ch);
                                }
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Hyperlink dialog captures typing while open.
        if self.link_panel.is_some() {
            match key {
                "escape" => self.link_panel = None,
                "enter" => {
                    self.set_link_now();
                }
                "tab" => {
                    if let Some(p) = &mut self.link_panel {
                        p.input = 1 - p.input;
                    }
                }
                "backspace" => {
                    if let Some(p) = &mut self.link_panel {
                        if p.input == 0 {
                            p.target.pop();
                        } else {
                            p.label.pop();
                        }
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            if let Some(p) = &mut self.link_panel {
                                if p.input == 0 {
                                    p.target.push_str(ch);
                                } else {
                                    p.label.push_str(ch);
                                }
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Column-width / row-height prompt captures typing while open.
        if self.prompt.is_some() {
            match key {
                "escape" => self.prompt = None,
                "enter" => self.apply_prompt(),
                "backspace" => {
                    if let Some(p) = &mut self.prompt {
                        p.text.pop();
                    }
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt && !m.control {
                            // IronCalc FormatPicker accepts any format string;
                            // numeric prompts accept digits and a dot only.
                            let allowed = match self.prompt.as_ref().map(|p| &p.kind) {
                                Some(PromptKind::NumFmt) => true,
                                _ => ch.chars()
                                    .all(|c| c.is_ascii_digit() || c == '.'),
                            };
                            if allowed {
                                if let Some(p) = &mut self.prompt {
                                    p.text.push_str(ch);
                                }
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // IronCalc editable font-size box (batch 12): digits, backspace,
        // Enter applies (clamped 1-400), Escape reverts, arrows step ±1
        // (Shift ±10) applying immediately.
        if self.font_size_edit.is_some() {
            match key {
                "enter" => {
                    let text = self.font_size_edit.take().unwrap_or_default();
                    let n: i32 = text.trim().parse().unwrap_or(0);
                    let n = n.clamp(1, 400);
                    let _ = self.wb.set_font_size(n);
                    self.wb.status = Some(format!("Font size set to {n}"));
                }
                "escape" => self.font_size_edit = None,
                "backspace" => {
                    if let Some(ed) = &mut self.font_size_edit {
                        ed.pop();
                    }
                }
                "arrowup" | "arrowdown" => {
                    let up = key == "arrowup";
                    let step = if m.shift { 10 } else { 1 };
                    let delta = if up { step } else { -step };
                    let cur: i32 = self
                        .font_size_edit
                        .as_deref()
                        .and_then(|s| s.trim().parse().ok())
                        .unwrap_or(10);
                    let next = (cur + delta).clamp(1, 400);
                    let _ = self.wb.set_font_size(next);
                    self.font_size_edit = Some(next.to_string());
                    self.wb.status = Some(format!("Font size {next}"));
                }
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt
                            && !m.control
                            && ch.chars().all(|c| c.is_ascii_digit())
                        {
                            if let Some(ed) = &mut self.font_size_edit {
                                if ed.len() < 4 {
                                    ed.push_str(ch);
                                }
                            }
                        }
                    }
                }
            }
            cx.notify();
            return;
        }

        // Esc closes the grid right-click menu and the right drawer.
        if key == "escape" {
            if self.sidebar_menu.is_some() {
                self.sidebar_menu = None;
                cx.notify();
                return;
            }
            if self.grid_menu.is_some() {
                self.grid_menu = None;
                self.grid_menu_kind = None;
                cx.notify();
                return;
            }
            // Esc closes the name-box dropdown (batch 12).
            if self.name_drop {
                self.name_drop = false;
                cx.notify();
                return;
            }
            if self.drawer.is_some() {
                self.drawer = None;
                cx.notify();
                return;
            }
            // Esc exits format painter mode (batch 6).
            if self.format_painter.take().is_some() {
                self.wb.status = Some("Format painter off".to_string());
                cx.notify();
                return;
            }
        }

        if editing {
            // Formula completion popup: arrows select, Enter/Tab insert.
            if self.completion.is_some() {
                match key {
                    "arrowdown" => {
                        let c = self.completion.as_mut().unwrap();
                        if c.selected + 1 < c.items.len() {
                            c.selected += 1;
                        }
                        cx.notify();
                        return;
                    }
                    "arrowup" => {
                        let c = self.completion.as_mut().unwrap();
                        if c.selected > 0 {
                            c.selected -= 1;
                        }
                        cx.notify();
                        return;
                    }
                    "enter" | "tab" => {
                        self.insert_completion();
                        cx.notify();
                        return;
                    }
                    "escape" => {
                        self.completion = None;
                        cx.notify();
                        return;
                    }
                    _ => {}
                }
            }
            match key {
                "enter" => {
                    if m.control {
                        // Ctrl+Enter (VisiGrid fill-selection): commit the
                        // current input into the anchor cell and fill it
                        // across the whole selection.
                        if self.wb.editing.is_some() {
                            let [r1, c1, r2, c2] = self.wb.view().range;
                            self.commit_edit();
                            let _ = self.wb.fill_selection(r1, c1, r2, c2);
                        }
                    } else if m.shift {
                        // Shift+Enter: commit and move up (Excel / VisiGrid).
                        self.commit_edit();
                        self.move_selection(ArrowDirection::Up, false);
                    } else if m.alt {
                        // Alt+Enter: newline inside the cell (VisiGrid
                        // cell.newLine, Excel Alt+Enter).
                        self.insert_text("\n");
                    } else {
                        self.commit_edit();
                        self.move_selection(ArrowDirection::Down, false);
                    }
                }
                "f4" => self.cycle_ref_absolute(),
                "tab" => {
                    // Shift+Tab: commit and move left (IronCalc keyboard).
                    if m.shift {
                        self.commit_edit();
                        self.move_selection(ArrowDirection::Left, false);
                    } else {
                        self.commit_edit();
                        self.move_selection(ArrowDirection::Right, false);
                    }
                }
                "home" => {
                    if let Some(ed) = &mut self.wb.editing {
                        ed.cursor_utf16 = 0;
                    }
                }
                "end" => {
                    if let Some(ed) = &mut self.wb.editing {
                        ed.cursor_utf16 = ed.text.encode_utf16().count();
                    }
                }
                "escape" => self.cancel_edit(),
                "backspace" => self.delete_backward(),
                "delete" => self.delete_forward(),
                "arrowleft" => self.move_cursor(ArrowDirection::Left),
                "arrowright" => self.move_cursor(ArrowDirection::Right),
                "arrowup" | "arrowdown" => {
                    self.commit_edit();
                    let dir = if key == "arrowup" {
                        ArrowDirection::Up
                    } else {
                        ArrowDirection::Down
                    };
                    self.move_selection(dir, false);
                }
                _ => {
                    // Printable input belongs to the platform text handler
                    // while editing (batch 18): `WM_CHAR` reaches
                    // `EntityInputHandler::replace_text_in_range`, and an IME
                    // swallows those keydowns, so inserting `key_char` here
                    // would leave the pinyin letters in front of the pre-edit.
                    // Any keystroke also retires the pending echo of the key
                    // that opened the editor (its `WM_CHAR` is already in).
                    self.cruise_char = None;
                }
            }
        } else {
            match key {
                "arrowup" | "arrowdown" => {
                    if m.alt {
                        // Alt+ArrowUp/ArrowDown — previous / next sheet
                        // (IronCalc keyboard navigation).
                        self.switch_sheet_relative(key == "arrowup");
                    } else {
                        let dir = if key == "arrowup" {
                            ArrowDirection::Up
                        } else {
                            ArrowDirection::Down
                        };
                        self.move_selection(dir, m.shift);
                    }
                }
                "arrowleft" => self.move_selection(ArrowDirection::Left, m.shift),
                "arrowright" => self.move_selection(ArrowDirection::Right, m.shift),
                "enter" => {
                    if m.shift {
                        self.move_selection(ArrowDirection::Up, false);
                    } else {
                        self.move_selection(ArrowDirection::Down, false);
                    }
                }
                "tab" => {
                    // Shift+Tab: move left (IronCalc keyboard).
                    if m.shift {
                        self.move_selection(ArrowDirection::Left, false);
                    } else {
                        self.move_selection(ArrowDirection::Right, false);
                    }
                }
                // Home / End: first / last column of the current row
                // (IronCalc keyboard; Ctrl+Home stays at A1).
                "home" => {
                    let (row, _) = self.wb.selected_cell();
                    let _ = self.wb.set_selected_cell(row, 1);
                }
                "end" => {
                    let (row, _) = self.wb.selected_cell();
                    let _ = self.wb.set_selected_cell(row, MAX_COLUMNS);
                }
                // Shift+Space: select the current row (IronCalc keyboard).
                " " | "space" => {
                    if m.shift {
                        let (row, _) = self.wb.selected_cell();
                        let _ = self.wb.select_row(row);
                    }
                }
                "pageup" => {
                    let _ = self.wb.page(PageDirection::Up);
                }
                "pagedown" => {
                    let _ = self.wb.page(PageDirection::Down);
                }
                "delete" => {
                    let _ = self.wb.clear_selection();
                }
                "backspace" => {
                    self.begin_edit();
                    if let Some(ed) = &mut self.wb.editing {
                        ed.text.clear();
                        ed.cursor_utf16 = 0;
                    }
                }
                "f2" => self.begin_edit(),
                _ => {
                    if let Some(ch) = &k.key_char {
                        if !m.alt {
                            // Typing on a selected cell opens the editor and
                            // takes this first character. Remember it: the
                            // platform will still deliver the matching
                            // `WM_CHAR`, which must not insert a second copy.
                            self.begin_edit();
                            self.insert_text(ch);
                            self.cruise_char = Some(ch.clone());
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    pub(super) fn on_shortcut(&mut self, key: &str, m: Modifiers, cx: &mut App) {
        // Read-only: allow only view/copy/navigate/save/open shortcuts.
        if self.read_only {
            match key {
                "c" | "f" | "h" | "k" | "0" | "home" | "end" | "a" | "arrowup" | "arrowdown"
                | "arrowleft" | "arrowright" | "pageup" | "pagedown" | "s" | "o" | " "
                | "space" => {}
                _ => return,
            }
        }
        match key {
            "s" => self.save(cx),
            "o" => self.open(cx),
            "z" => {
                if m.shift {
                    let _ = self.wb.redo();
                } else {
                    let _ = self.wb.undo();
                }
            }
            "y" => {
                let _ = self.wb.redo();
            }
            "c" => self.copy(cx),
            "x" => self.cut(cx),
            "v" => self.paste(cx),
            "b" => {
                self.set_bold();
            }
            "i" => {
                self.set_italic();
            }
            "u" => {
                self.toggle_underline();
            }
            "=" => {
                if m.shift {
                    self.font_size_delta(1);
                }
            }
            "-" => {
                self.font_size_delta(-1);
            }
            "d" => {
                let _ = self.wb.fill_down();
            }
            "r" => {
                let _ = self.wb.fill_right();
            }
            "f" => {
                self.open_find(false);
            }
            "h" => {
                self.open_find(true);
            }
            "k" => {
                self.open_palette();
            }
            ";" => {
                if m.shift {
                    // Ctrl+Shift+; — current time.
                    self.insert_now();
                } else {
                    // Ctrl+; — today's date.
                    self.insert_today();
                }
            }
            "`" => self.copy_from_above(),
            "n" => {
                if m.shift {
                    // Ctrl+Shift+N — name a range (VisiGrid).
                    self.open_names_panel();
                }
            }
            "0" => {
                self.zoom = 1.0;
            }
            "home" => self.goto_home(),
            // Ctrl+End — jump to the data edge (IronCalc navigation).
            "end" => {
                let _ = self.wb.navigate_edge(ArrowDirection::Right);
            }
            // Ctrl+Space — select the current column (IronCalc keyboard).
            " " | "space" => {
                if !m.shift {
                    let (_, col) = self.wb.selected_cell();
                    let _ = self.wb.select_column(col);
                }
            }
            "a" => {
                if !m.shift && !m.alt {
                    self.select_all_smart();
                }
            }
            "arrowup" | "arrowdown" | "arrowleft" | "arrowright" => {
                let dir = match key {
                    "arrowup" => ArrowDirection::Up,
                    "arrowdown" => ArrowDirection::Down,
                    "arrowleft" => ArrowDirection::Left,
                    _ => ArrowDirection::Right,
                };
                if m.shift {
                    // Ctrl+Shift+Arrow (VisiGrid extend_jump_selection):
                    // jump to the data edge, then extend the selection to it.
                    let _ = self.wb.navigate_edge(dir);
                    let v = self.wb.view();
                    let _ = self.wb.area_selecting(v.row, v.column);
                } else {
                    let _ = self.wb.navigate_edge(dir);
                }
            }
            _ => {}
        }
    }

    // ---- batch 3: find/replace, palette, freeze, zoom, hide --------------

    pub(super) fn open_find(&mut self, with_replace: bool) {
        self.command_palette = None;
        self.open_menu = None;
        self.find_state = Some(FindState {
            query: String::new(),
            replace: String::new(),
            input: if with_replace {
                FindInput::Replace
            } else {
                FindInput::Query
            },
            last_found: None,
        });
    }

    pub(super) fn close_find(&mut self) {
        self.find_state = None;
    }

    pub(super) fn find_next(&mut self) {
        let Some(fs) = &mut self.find_state else {
            return;
        };
        let from = fs.last_found.unwrap_or((0, 0));
        if let Some((r, c)) = self.wb.find_next(&fs.query, from.0, from.1) {
            let _ = self.wb.set_selected_cell(r, c);
            fs.last_found = Some((r, c));
        }
    }

    pub(super) fn replace_current(&mut self) {
        let Some(fs) = &mut self.find_state else {
            return;
        };
        let replaced = self.wb.replace_current(&fs.query, &fs.replace);
        if replaced {
            fs.last_found = None;
        }
        self.find_next();
    }

    pub(super) fn replace_all(&mut self) {
        let Some(fs) = &mut self.find_state else {
            return;
        };
        let n = self.wb.replace_all(&fs.query, &fs.replace);
        if n > 0 {
            fs.last_found = None;
            self.wb.status = Some(format!("Replaced {n} cell(s)"));
        }
    }

    pub(super) fn open_palette(&mut self) {
        self.find_state = None;
        self.open_menu = None;
        self.command_palette = Some(CommandPalette {
            query: String::new(),
            selected: 0,
        });
    }

    /// All command-palette entries: (label, action).
    pub(super) fn palette_commands(&self) -> Vec<(String, Box<dyn Fn(&mut AppView, &mut App)>)> {
        let mut cmds: Vec<(String, Box<dyn Fn(&mut AppView, &mut App)>)> = vec![
            ("New Workbook".into(), Box::new(|a, _| a.new_workbook())),
            ("Open...".into(), Box::new(|a, cx| a.open(cx))),
            ("Save".into(), Box::new(|a, cx| a.save(cx))),
            ("Save As...".into(), Box::new(|a, cx| a.save_as(cx))),
            ("Undo".into(), Box::new(|a, _| {
                let _ = a.wb.undo();
            })),
            ("Redo".into(), Box::new(|a, _| {
                let _ = a.wb.redo();
            })),
            ("Cut".into(), Box::new(|a, cx| a.cut(cx))),
            ("Copy".into(), Box::new(|a, cx| a.copy(cx))),
            ("Paste".into(), Box::new(|a, cx| a.paste(cx))),
            ("Find...".into(), Box::new(|a, _| a.open_find(false))),
            ("Replace...".into(), Box::new(|a, _| a.open_find(true))),
            ("Clear Contents".into(), Box::new(|a, _| {
                let _ = a.wb.clear_selection();
            })),
            ("Clear Formatting".into(), Box::new(|a, _| a.clear_formatting())),
            ("Insert Sheet".into(), Box::new(|a, _| a.insert_sheet())),
            ("Duplicate Sheet".into(), Box::new(|a, _| a.duplicate_sheet())),
            ("Delete Sheet".into(), Box::new(|a, _| a.delete_sheet())),
            ("Rename Sheet".into(), Box::new(|a, _| {
                let s = a.wb.sheet();
                a.renaming = Some(RenameState {
                    sheet: s,
                    text: a.wb.sheet_name(s),
                });
            })),
            ("Hide Sheet".into(), Box::new(|a, _| a.hide_sheet())),
            ("Insert Row".into(), Box::new(|a, _| a.insert_row())),
            ("Insert Column".into(), Box::new(|a, _| a.insert_column())),
            ("Delete Row".into(), Box::new(|a, _| a.delete_row())),
            ("Delete Column".into(), Box::new(|a, _| a.delete_column())),
            ("Hide Row/Column".into(), Box::new(|a, _| a.hide_selection())),
            ("Unhide Row/Column".into(), Box::new(|a, _| a.unhide_selection())),
            ("Merge Cells".into(), Box::new(|a, _| a.merge_cells())),
            ("Merge & Center".into(), Box::new(|a, _| a.merge_cells_center())),
            ("Unmerge Cells".into(), Box::new(|a, _| a.unmerge_cells())),
            ("Bold".into(), Box::new(|a, _| a.set_bold())),
            ("Italic".into(), Box::new(|a, _| a.set_italic())),
            ("Underline".into(), Box::new(|a, _| a.toggle_underline())),
            ("StrikeThrough".into(), Box::new(|a, _| a.toggle_strike())),
            ("Align Left".into(), Box::new(|a, _| a.set_h_align("left"))),
            ("Align Center".into(), Box::new(|a, _| a.set_h_align("center"))),
            ("Align Right".into(), Box::new(|a, _| a.set_h_align("right"))),
            ("Align Top".into(), Box::new(|a, _| a.set_v_align("top"))),
            ("Align Middle".into(), Box::new(|a, _| a.set_v_align("center"))),
            ("Align Bottom".into(), Box::new(|a, _| a.set_v_align("bottom"))),
            ("Wrap Text".into(), Box::new(|a, _| a.toggle_wrap())),
            ("Freeze First Row".into(), Box::new(|a, _| a.freeze_first_row())),
            ("Freeze First Column".into(), Box::new(|a, _| a.freeze_first_col())),
            (
                "Freeze Top Row and First Column".into(),
                Box::new(|a, _| a.freeze_both()),
            ),
            ("Unfreeze".into(), Box::new(|a, _| a.unfreeze())),
            ("Zoom In".into(), Box::new(|a, _| a.zoom_in())),
            ("Zoom Out".into(), Box::new(|a, _| a.zoom_out())),
            ("Reset Zoom (100%)".into(), Box::new(|a, _| a.zoom_reset())),
            ("Toggle Gridlines".into(), Box::new(|a, _| a.toggle_gridlines())),
            (
                "Conditional Formatting...".into(),
                Box::new(|a, _| a.open_cf_panel()),
            ),
            ("Name Manager...".into(), Box::new(|a, _| a.open_names_panel())),
            ("Hyperlink...".into(), Box::new(|a, _| a.open_link_panel())),
            ("Named Styles...".into(), Box::new(|a, _| {
                a.open_drawer(DrawerKind::NamedStyles);
            })),
            ("Theme...".into(), Box::new(|a, _| {
                a.open_drawer(DrawerKind::Themes);
            })),
            ("Cell Inspector".into(), Box::new(|a, _| {
                a.open_drawer(DrawerKind::Inspector);
            })),
            ("Format Painter".into(), Box::new(|a, _| a.toggle_format_painter())),
            ("Export Selection as PNG...".into(), Box::new(|a, cx| a.export_selection_png(cx))),
            ("Exit".into(), Box::new(|a, cx| a.exit(cx))),
        ];

        // Dynamic entries (batch 16): everything the static table cannot know —
        // workbook structure and the styles stored in the document.
        for sheet in 0..self.wb.sheet_count() as u32 {
            let label = format!("Go to sheet {} ({})", sheet + 1, self.wb.sheet_name(sheet));
            cmds.push((
                label,
                Box::new(move |a, _| {
                    let _ = a.wb.set_selected_sheet(sheet);
                }),
            ));
        }
        for name in self.wb.named_styles() {
            let label = format!("Apply style: {name}");
            cmds.push((
                label,
                Box::new(move |a, _| a.apply_named_style(&name)),
            ));
        }
        for name in self.wb.builtin_named_styles() {
            let label = format!("Apply built-in style: {name}");
            cmds.push((
                label,
                Box::new(move |a, _| a.apply_named_style(&name)),
            ));
        }
        cmds
    }

    /// Execute the currently selected palette command.
    pub(super) fn run_palette(&mut self, cx: &mut App) {
        let idx = self
            .command_palette
            .as_ref()
            .map(|p| p.selected)
            .unwrap_or(0);
        self.run_palette_at(idx, cx);
    }

    /// Execute the palette command at `idx` of the currently filtered list.
    pub(super) fn run_palette_at(&mut self, idx: usize, cx: &mut App) {
        let q = self
            .command_palette
            .as_ref()
            .map(|p| p.query.clone())
            .unwrap_or_default()
            .to_lowercase();
        let items: Vec<_> = self
            .palette_commands()
            .into_iter()
            .filter(|(label, _)| label.to_lowercase().contains(&q))
            .collect();
        if let Some(item) = items.get(idx) {
            self.command_palette = None;
            let action = &item.1;
            action(self, cx);
        }
    }

    // ---- batch 4: conditional formatting / names / links / themes ---------

    pub(super) fn open_cf_panel(&mut self) {
        self.find_state = None;
        self.command_palette = None;
        self.names_panel = None;
        self.link_panel = None;
        self.open_menu = None;
        self.sub_panel = None;
        self.cf_panel = Some(CfPanel {
            rule_type: 0,
            operator: 0,
            value: String::new(),
            fill_idx: None,
            font_idx: None,
        });
        self.drawer = Some(DrawerKind::ConditionalFormatting);
    }

    pub(super) fn open_names_panel(&mut self) {
        self.find_state = None;
        self.command_palette = None;
        self.cf_panel = None;
        self.link_panel = None;
        self.open_menu = None;
        self.sub_panel = None;
        self.names_panel = Some(NamesPanel {
            name: String::new(),
            formula: String::new(),
            input: 0,
        });
        self.drawer = Some(DrawerKind::NamedRanges);
    }

    pub(super) fn open_drawer(&mut self, kind: DrawerKind) {
        self.find_state = None;
        self.command_palette = None;
        self.link_panel = None;
        self.open_menu = None;
        self.sub_panel = None;
        if kind != DrawerKind::NamedStyles {
            self.style_panel = None;
        }
        match kind {
            DrawerKind::ConditionalFormatting => {
                if self.cf_panel.is_none() {
                    self.cf_panel = Some(CfPanel {
                        rule_type: 0,
                        operator: 0,
                        value: String::new(),
                        fill_idx: None,
                        font_idx: None,
                    });
                }
            }
            DrawerKind::NamedRanges => {
                if self.names_panel.is_none() {
                    self.names_panel = Some(NamesPanel {
                        name: String::new(),
                        formula: String::new(),
                        input: 0,
                    });
                }
            }
            _ => {}
        }
        self.drawer = Some(kind);
    }

}
