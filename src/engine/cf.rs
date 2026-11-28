//! Conditional formatting rules and the live preview evaluator.
//!
//! Split out of `engine.rs` (batch 16): the methods below belong to
//! `impl WorkbookState`; shared types and helpers stay in `engine.rs`.

use super::*;

impl WorkbookState {
    /// Evaluate a *pending* conditional-formatting rule (as typed in the
    /// panel) against one cell without touching the engine. `rule_type` is the
    /// engine spelling ("cellis"/"text"/"duplicates"/"unique"/"blanks"/
    /// "notblanks"/"errors"/"noerrors"), `op` the operator spelling
    /// (">", "<", "=", ... / "contains", "begins", "ends", "equals").
    pub fn cf_preview_matches(
        &self,
        row: i32,
        col: i32,
        rule_type: &str,
        op: &str,
        value: &str,
    ) -> bool {
        match rule_type {
            "cellis" => {
                let n = self.cell_number(row, col);
                let target: f64 = value.trim().parse().unwrap_or(f64::NAN);
                if let Some(n) = n {
                    if target.is_nan() {
                        return false;
                    }
                    return match op {
                        ">" => n > target,
                        "<" => n < target,
                        ">=" => n >= target,
                        "<=" => n <= target,
                        "!=" | "<>" => (n - target).abs() > f64::EPSILON,
                        _ => (n - target).abs() <= f64::EPSILON,
                    };
                }
                // Non-numeric: fall back to case-insensitive text equality.
                match op {
                    "!=" | "<>" => !self.display_value(row, col).eq_ignore_ascii_case(value),
                    ">" | ">=" | "<" | "<=" => false,
                    _ => self.display_value(row, col).eq_ignore_ascii_case(value),
                }
            }
            "text" => {
                let d = self.display_value(row, col);
                let v = value.to_lowercase();
                match op {
                    "begins" | "begins with" => d.to_lowercase().starts_with(&v),
                    "ends" | "ends with" => d.to_lowercase().ends_with(&v),
                    "equals" => d.eq_ignore_ascii_case(value),
                    _ => d.to_lowercase().contains(&v),
                }
            }
            "blanks" => self
                .model
                .get_model()
                .is_empty_cell(self.sheet(), row, col)
                .unwrap_or(true),
            "notblanks" => !self
                .model
                .get_model()
                .is_empty_cell(self.sheet(), row, col)
                .unwrap_or(true),
            "errors" => self.cell_is_error(row, col),
            "noerrors" => !self.cell_is_error(row, col) && !self.cell_is_empty(row, col),
            "duplicates" | "unique" => {
                // Needs the whole range; handled by cf_preview_count.
                false
            }
            _ => false,
        }
    }

    /// Count how many cells in the range match a pending CF rule (used by the
    /// panel's live match counter; capped to bound the cost on huge ranges).
    pub fn cf_preview_count(
        &self,
        rule_type: &str,
        op: &str,
        value: &str,
        r1: i32,
        c1: i32,
        r2: i32,
        c2: i32,
    ) -> usize {
        let (r1, r2) = (r1.min(r2), r1.max(r2));
        let (c1, c2) = (c1.min(c2), c1.max(c2));
        let mut count = 0usize;
        let mut seen = 0usize;
        const CAP: usize = 200_000;
        for r in r1..=r2 {
            for c in c1..=c2 {
                seen += 1;
                if seen > CAP {
                    return count;
                }
                match rule_type {
                    "duplicates" => {
                        // Value appears more than once within the range.
                        let v = self.display_value(r, c);
                        if !v.is_empty()
                            && (r1..=r2).any(|rr| {
                                (c1..=c2)
                                    .any(|cc| (rr != r || cc != c) && self.display_value(rr, cc) == v)
                            })
                        {
                            count += 1;
                        }
                    }
                    "unique" => {
                        let v = self.display_value(r, c);
                        if !v.is_empty()
                            && !(r1..=r2).any(|rr| {
                                (c1..=c2)
                                    .any(|cc| (rr != r || cc != c) && self.display_value(rr, cc) == v)
                            })
                        {
                            count += 1;
                        }
                    }
                    _ => {
                        if self.cf_preview_matches(r, c, rule_type, op, value) {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}

impl WorkbookState {
    /// All CF rules of the active sheet, for the UI list.
    pub fn cf_rules(&self) -> Vec<CfRuleView> {
        self.model
            .get_conditional_formatting_list(self.sheet())
            .unwrap_or_default()
            .into_iter()
            .map(|v| {
                let (kind, detail) = cf_rule_desc(&v.cf_rule);
                CfRuleView {
                    index: v.index,
                    range: v.range,
                    priority: v.priority,
                    kind,
                    detail,
                }
            })
            .collect()
    }

    /// Add a CF rule to the active sheet. `rule_type` is one of
    /// "cellis"/"text"/"duplicates"/"unique"/"blanks"/"notblanks"/"errors"/
    /// "noerrors"/"abovemean"/"belowmean". `range` is an Excel range like
    /// "A1:B10". `fill_hex`/`font_hex` are "#RRGGBB" (empty = unset).
    pub fn add_cf_rule(
        &mut self,
        rule_type: &str,
        operator: &str,
        value: &str,
        range: &str,
        fill_hex: &str,
        font_hex: &str,
    ) -> Result<(), String> {
        let dxf = Dxf {
            fill: if fill_hex.is_empty() {
                None
            } else {
                Some(Fill {
                    color: Color::Rgb(fill_hex.to_string()),
                })
            },
            font: if font_hex.is_empty() {
                None
            } else {
                Some(DxfFont {
                    color: Color::Rgb(font_hex.to_string()),
                    ..Default::default()
                })
            },
            ..Default::default()
        };
        let rule: CfRuleInput = match rule_type {
            "cellis" => CfRuleInput::CellIs {
                operator: value_operator(operator),
                formula: value.to_string(),
                formula2: None,
                format: dxf,
                stop_if_true: false,
            },
            "text" => CfRuleInput::Text {
                operator: text_operator(operator),
                value: value.to_string(),
                format: dxf,
                stop_if_true: false,
            },
            "duplicates" => CfRuleInput::DuplicateValues {
                format: dxf,
                stop_if_true: false,
            },
            "unique" => CfRuleInput::UniqueValues {
                format: dxf,
                stop_if_true: false,
            },
            "blanks" => CfRuleInput::Blanks {
                format: dxf,
                stop_if_true: false,
            },
            "notblanks" => CfRuleInput::NotBlanks {
                format: dxf,
                stop_if_true: false,
            },
            "errors" => CfRuleInput::Errors {
                format: dxf,
                stop_if_true: false,
            },
            "noerrors" => CfRuleInput::NoErrors {
                format: dxf,
                stop_if_true: false,
            },
            "abovemean" => CfRuleInput::AboveAverage {
                format: dxf,
                stop_if_true: false,
            },
            "belowmean" => CfRuleInput::BelowAverage {
                format: dxf,
                stop_if_true: false,
            },
            _ => return Err(format!("unsupported rule type: {rule_type}")),
        };
        self.model
            .add_conditional_formatting(self.sheet(), range, rule)?;
        self.dirty = true;
        Ok(())
    }

    pub fn delete_cf_rule(&mut self, index: u32) -> Result<(), String> {
        self.model
            .delete_conditional_formatting(self.sheet(), index)?;
        self.dirty = true;
        Ok(())
    }

    pub fn clear_cf_rules(&mut self) {
        loop {
            let list = self
                .model
                .get_conditional_formatting_list(self.sheet())
                .unwrap_or_default();
            if list.is_empty() {
                break;
            }
            let idx = list[0].index as u32;
            if self.model.delete_conditional_formatting(self.sheet(), idx).is_err() {
                break;
            }
        }
        self.dirty = true;
    }

    pub fn raise_cf_priority(&mut self, index: u32) -> Result<(), String> {
        self.model
            .raise_conditional_formatting_priority(self.sheet(), index)?;
        self.dirty = true;
        Ok(())
    }

    pub fn lower_cf_priority(&mut self, index: u32) -> Result<(), String> {
        self.model
            .lower_conditional_formatting_priority(self.sheet(), index)?;
        self.dirty = true;
        Ok(())
    }

    /// Live CF preview for a cell: returns the Dxf fill/font colors of the
    /// highest-priority matching rule, if any. CellIs / Text / Blanks /
    /// NotBlanks / Errors / NoErrors rules are evaluated locally (the engine
    /// evaluates CF internally but does not export per-cell results); the
    /// other rule kinds (Formula, Duplicate, ColorScale, DataBar, ...) are
    /// managed but not previewed.
    pub fn cf_style_for(&self, row: i32, col: i32) -> Option<CfHit> {
        let sheet = self.sheet();
        let rules = self
            .model
            .get_conditional_formatting_list(sheet)
            .ok()?;
        for v in rules {
            if !range_contains(&v.range, row, col) {
                continue;
            }
            let content = self
                .model
                .get_cell_content(sheet, row, col)
                .unwrap_or_default();
            let display = self
                .model
                .get_formatted_cell_value(sheet, row, col)
                .unwrap_or_default();
            let matched = match &v.cf_rule {
                CfRule::CellIs {
                    operator,
                    formula,
                    formula2,
                    ..
                } => cell_is_match(operator, &content, formula, formula2.as_deref()),
                CfRule::Text { operator, value, .. } => text_match(operator, &display, value),
                CfRule::Blanks { .. } => content.is_empty(),
                CfRule::NotBlanks { .. } => !content.is_empty(),
                CfRule::Errors { .. } => display.starts_with('#') && display.contains("ERR"),
                CfRule::NoErrors { .. } => !(display.starts_with('#') && display.contains("ERR")),
                // Duplicate / Unique need a scan of the rule's own range; both
                // are cheap for the range sizes a user picks by hand (guard
                // against pathological ranges in the helper).
                CfRule::DuplicateValues { .. } => {
                    !display.is_empty()
                        && count_value_in_range(&self.model, sheet, &v.range, &display) > 1
                }
                CfRule::UniqueValues { .. } => {
                    !display.is_empty()
                        && count_value_in_range(&self.model, sheet, &v.range, &display) == 1
                }
                _ => false,
            };
            if matched {
                if let Ok(Some(dxf)) = self
                    .model
                    .get_dxf_for_conditional_formatting(sheet, v.index as u32)
                {
                    let fill = dxf
                        .fill
                        .as_ref()
                        .map(|f| color_to_hex(&f.color))
                        .unwrap_or_default();
                    let font = dxf
                        .font
                        .as_ref()
                        .map(|f| color_to_hex(&f.color))
                        .unwrap_or_default();
                    if !fill.is_empty() || !font.is_empty() {
                        return Some(CfHit { fill, font });
                    }
                }
            }
        }
        None
    }
}
