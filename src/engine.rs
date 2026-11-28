//! Engine layer: wraps the IronCalc `UserModel` (engine + selection/scrolling
//! view state) and holds the application-level state (editing, clipboard,
//! dirty flag) used by the UI.

use std::ops::Range;
use std::path::PathBuf;

use ironcalc::base::cf_types::{CfRule, CfRuleInput, TextOperator, ValueOperator};
use ironcalc::base::expressions::parser::ExpectedTokens;
use ironcalc::base::expressions::types::Area;
use ironcalc::base::types::{
    Color, Dxf, DxfFont, Fill, Link, MergedCell, SheetProperties, StyleIncludes, Theme,
};
use ironcalc::base::worksheet::NavigationDirection;
use ironcalc::base::UserModel;

mod lifecycle;
mod view;
mod sheets;
mod edit;
mod clipboard;
mod styles;
mod layout;
mod fill;
mod search;
mod cf;
mod names;
mod regional;

/// A copy of the engine's selected-view state (the `SelectedView` type itself
/// is not re-exported from `ironcalc::base`, so we mirror its public fields).
#[derive(Clone, Copy, Debug)]
pub struct ViewInfo {
    pub sheet: u32,
    pub row: i32,
    pub column: i32,
    pub range: [i32; 4],
    pub top_row: i32,
    pub left_column: i32,
}

/// Column width in Excel units -> pixels: `units * 9.0`.
pub const COLUMN_WIDTH_FACTOR: f64 = 9.0;
/// Row height in Excel points -> pixels: `points * 1.5625`.
pub const ROW_HEIGHT_FACTOR: f64 = 1.5625;

/// Current in-cell editing state (a single line of text + UTF-16 cursor).
#[derive(Clone, Debug, Default)]
pub struct EditState {
    pub text: String,
    /// Cursor position measured in UTF-16 code units.
    pub cursor_utf16: usize,
    /// Active IME composing range (UTF-16), if any.
    pub marked_range: Option<Range<usize>>,
}

impl EditState {
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor_utf16 = text.encode_utf16().count();
        Self {
            text,
            cursor_utf16,
            marked_range: None,
        }
    }

    /// Number of UTF-16 code units of the whole text.
    pub fn len_utf16(&self) -> usize {
        self.text.encode_utf16().count()
    }

    /// Byte offset in `self.text` for a UTF-16 offset (clamped).
    pub fn byte_offset(&self, utf16_offset: usize) -> usize {
        let mut n = 0usize;
        for (i, c) in self.text.char_indices() {
            if n >= utf16_offset {
                return i;
            }
            n += c.len_utf16();
        }
        self.text.len()
    }

    /// UTF-16 offset for a byte offset (clamped).
    pub fn utf16_offset(&self, byte_offset: usize) -> usize {
        self.text[..byte_offset.min(self.text.len())]
            .encode_utf16()
            .count()
    }

    /// Byte offset of the Nth character (0-based char index).
    pub fn char_to_byte(&self, char_index: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_index)
            .map(|(i, _)| i)
            .unwrap_or(self.text.len())
    }

    /// Number of characters in the text.
    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }
}

/// The application workbook state: engine model + view state.
pub struct WorkbookState {
    pub model: UserModel<'static>,
    pub file_path: Option<PathBuf>,
    pub editing: Option<EditState>,
    /// Internal clipboard as TSV text (display values of the copied range).
    pub clipboard: Option<String>,
    pub dirty: bool,
    pub status: Option<String>,
}

/// A conditional-formatting rule shown in the UI list.
pub struct CfRuleView {
    pub index: usize,
    pub range: String,
    pub priority: u32,
    pub kind: String,
    pub detail: String,
}

/// A previewed conditional-formatting hit on a cell (batch 4).
#[derive(Clone, Default)]
pub struct CfHit {
    pub fill: String,
    pub font: String,
}

/// The five Excel built-in themes IronCalc ships with.
pub fn builtin_themes() -> Vec<(String, Theme)> {
    let t = |name: &str,
             dk1: &str,
             lt1: &str,
             dk2: &str,
             lt2: &str,
             a1: &str,
             a2: &str,
             a3: &str,
             a4: &str,
             a5: &str,
             a6: &str,
             h: &str| Theme {
        name: name.to_string(),
        dk1: dk1.to_string(),
        lt1: lt1.to_string(),
        dk2: dk2.to_string(),
        lt2: lt2.to_string(),
        accent1: a1.to_string(),
        accent2: a2.to_string(),
        accent3: a3.to_string(),
        accent4: a4.to_string(),
        accent5: a5.to_string(),
        accent6: a6.to_string(),
        hlink: h.to_string(),
        fol_hlink: h.to_string(),
    };
    vec![
        (
            "Office".to_string(),
            t(
                "Office",
                "FF000000", "FFFFFFFF", "FF44546A", "FFE7E6E6", "FF4472C4", "FFED7D31",
                "FFA5A5A5", "FFFFC000", "FF5B9BD5", "FF70AD47", "FF0563C1",
            ),
        ),
        (
            "Darks".to_string(),
            t(
                "Darks",
                "FF000000", "FF3C3C3C", "FF262626", "FF505050", "FF1F4E79", "FF2E75B6",
                "FF9DC3E6", "FFB4C7E7", "FF44546A", "FF8FAADC", "FF4472C4",
            ),
        ),
        (
            "Violet".to_string(),
            t(
                "Violet",
                "FF4B1F6F", "FFFFFBFE", "FF7030A0", "FFEDEAF1", "FF7A3DB8", "FF954FBF",
                "FFB28DD2", "FF5E2A8C", "FF9C6BC8", "FFE0CCF2", "FF7030A0",
            ),
        ),
        (
            "Green".to_string(),
            t(
                "Green",
                "FF14351F", "FFFFFCF0", "FF375623", "FFEFF2EC", "FF70AD47", "FF9BBB59",
                "FFA9D18E", "FF548235", "FFC6EFCE", "FFE2EFDA", "FF548235",
            ),
        ),
        (
            "Red".to_string(),
            t(
                "Red",
                "FF3B1A10", "FFFFF8F2", "FF703642", "FFF2E6E9", "FFC00000", "FFED7D31",
                "FFE36C09", "FF984807", "FFBF8F00", "FFE8DCCF", "FF984807",
            ),
        ),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowDirection {
    Up,
    Down,
    Left,
    Right,
}

/// A snapshot of a cell's visual style for the grid renderer.
#[derive(Clone, Default)]
pub struct CellStyleView {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub font_size: i32,
    pub font_color: String, // "#RRGGBB" or ""
    pub fill_color: String, // "#RRGGBB" or ""
    pub halign: String,     // "general"/"left"/"center"/"right"/...
    pub valign: String,     // "bottom"/"top"/"center"/...
    pub wrap: bool,
    pub num_fmt: String,
    /// (color hex, style name) per side; None = no border.
    pub border_top: Option<(String, String)>,
    pub border_bottom: Option<(String, String)>,
    pub border_left: Option<(String, String)>,
    pub border_right: Option<(String, String)>,
}

/// A snapshot of one cell for the Cell Inspector (batch 10).
#[derive(Clone, Default)]
pub struct CellInspect {
    pub row: i32,
    pub col: i32,
    pub value: String,   // formatted display value
    pub formula: String, // raw input / formula text, "" when none
    pub kind: String,    // Empty / Number / Text / Logical / Error / Array / Mixed
    pub num_fmt: String,
    pub font: String, // "Calibri 11" style summary
    pub fill: String, // "#RRGGBB" or ""
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub align: String, // "general left" style summary
    pub wrap: bool,
    pub merged: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageDirection {
    Up,
    Down,
}

/// Convert a 1-based column number to its Excel name (1 -> "A", 27 -> "AA").
pub fn column_name(mut col: i32) -> String {
    if col < 1 {
        col = 1;
    }
    let mut name = String::new();
    while col > 0 {
        let rem = (col - 1) % 26;
        name.insert(0, (b'A' + rem as u8) as char);
        col = (col - 1) / 26;
    }
    name
}

/// Parse "#RRGGBB" into RGB bytes (PNG export helper).
fn parse_hex(s: &str) -> Option<[u8; 3]> {
    if s.len() == 7 && s.starts_with('#') {
        let v = u32::from_str_radix(&s[1..], 16).ok()?;
        Some([
            ((v >> 16) & 0xff) as u8,
            ((v >> 8) & 0xff) as u8,
            (v & 0xff) as u8,
        ])
    } else {
        None
    }
}

/// Hex color with a fallback to a neutral grid grey.
fn hex(s: &str) -> [u8; 3] {
    parse_hex(s).unwrap_or([196, 196, 196])
}

/// Draw a single line of text into the PNG pixmap, honouring the cell's
/// alignment and color, clipped to the cell bounds.
fn draw_png_text(
    pixmap: &mut tiny_skia::Pixmap,
    font: &fontdue::Font,
    text: &str,
    px: f32,
    x0: i32,
    y0: i32,
    cw: i32,
    rh: i32,
    st: &CellStyleView,
) {
    use tiny_skia::{FilterQuality, Paint, Pattern, Rect, SpreadMode, Transform};
    // Measure the full run width.
    let mut advance: f32 = 0.0;
    for ch in text.chars() {
        advance += font.rasterize(ch, px).0.advance_width;
    }
    let cell_w = cw as f32;
    let pad = 2.0;
    let mut pen_x = match st.halign.as_str() {
        "center" | "centerContinuous" | "distributed" | "justify" | "fill" => {
            ((cell_w - advance) / 2.0).max(pad)
        }
        "right" => (cell_w - advance - pad).max(pad),
        _ => pad,
    };
    let color = parse_hex(&st.font_color).unwrap_or([30, 30, 30]);
    let baseline = match st.valign.as_str() {
        "top" | "distributed" | "justify" => pad + px * 0.8,
        "center" => (rh as f32 / 2.0) + px * 0.35,
        _ => (rh as f32) - pad - px * 0.15,
    };
    for ch in text.chars() {
        let (m, cov) = font.rasterize(ch, px);
        if m.width == 0 || m.height == 0 {
            pen_x += m.advance_width;
            continue;
        }
        let gw = m.width as u32;
        let gh = m.height as u32;
        let mut buf = vec![0u8; (gw * gh * 4) as usize];
        for (i, &a) in cov.iter().enumerate() {
            buf[i * 4] = (color[0] as u32 * a as u32 / 255) as u8;
            buf[i * 4 + 1] = (color[1] as u32 * a as u32 / 255) as u8;
            buf[i * 4 + 2] = (color[2] as u32 * a as u32 / 255) as u8;
            buf[i * 4 + 3] = a;
        }
        let Some(mut glyph) = tiny_skia::Pixmap::new(gw, gh) else {
            pen_x += m.advance_width;
            continue;
        };
        glyph.data_mut().copy_from_slice(&buf);
        let gx = pen_x + m.xmin as f32;
        let gy = baseline + m.ymin as f32;
        let cell_rect = Rect::from_xywh(x0 as f32, y0 as f32, cw as f32, rh as f32);
        let rect = Rect::from_xywh(gx + x0 as f32, gy + y0 as f32, gw as f32, gh as f32);
        let (Some(cell_rect), Some(rect)) = (cell_rect, rect) else {
            pen_x += m.advance_width;
            continue;
        };
        let Some(rect) = rect.intersect(&cell_rect) else {
            pen_x += m.advance_width;
            continue;
        };
        let mut paint = Paint::default();
        paint.shader = Pattern::new(
            glyph.as_ref(),
            SpreadMode::Pad,
            FilterQuality::Nearest,
            1.0,
            Transform::identity(),
        );
        pixmap.fill_rect(rect, &paint, Transform::identity(), None);
        pen_x += m.advance_width;
    }
}

/// Case-insensitive replace of every occurrence of `from` in `s` with `to`.
fn replace_ci(s: &str, from: &str, to: &str) -> String {
    if from.is_empty() {
        return s.to_string();
    }
    let lower_s: Vec<char> = s.to_lowercase().chars().collect();
    let lower_from: Vec<char> = from.to_lowercase().chars().collect();
    let src: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < src.len() {
        let mut matched = true;
        for (j, fc) in lower_from.iter().enumerate() {
            if i + j >= lower_s.len() || lower_s[i + j] != *fc {
                matched = false;
                break;
            }
        }
        if matched {
            out.push_str(to);
            i += lower_from.len();
        } else {
            out.push(src[i]);
            i += 1;
        }
    }
    out
}

/// Convert an Excel column name ("A", "AA") to a 1-based column number.
pub fn column_number(name: &str) -> i32 {
    name.chars()
        .filter(|c| c.is_ascii_alphabetic())
        .fold(0, |acc, c| acc * 26 + (c.to_ascii_uppercase() as i32 - b'A' as i32 + 1))
}

/// Excel grid limits (same as the engine).
pub const MAX_ROWS: i32 = 1_048_576;
pub const MAX_COLUMNS: i32 = 16_384;

// ---------------------------------------------------------------------------
// Batch 4 module-level helpers
// ---------------------------------------------------------------------------

/// Color -> "#RRGGBB" (theme/indexed colors yield "").
fn color_to_hex(c: &Color) -> String {
    match c {
        Color::Rgb(s) => s.clone(),
        _ => String::new(),
    }
}

/// Human description of a CF rule for the rules panel.
fn cf_rule_desc(rule: &CfRule) -> (String, String) {
    match rule {
        CfRule::CellIs { operator, formula, formula2, .. } => (
            "Cell Is".to_string(),
            format!("{} {} {}", operator_label(operator), formula, formula2.as_deref().unwrap_or("")),
        ),
        CfRule::Text { operator, value, .. } => (
            "Text".to_string(),
            format!("{} \"{}\"", text_operator_label(operator), value),
        ),
        CfRule::Formula { formula, .. } => ("Formula".to_string(), formula.clone()),
        CfRule::ColorScale { .. } => ("Color Scale".to_string(), String::new()),
        CfRule::DataBar { .. } => ("Data Bar".to_string(), String::new()),
        CfRule::IconSet { .. } => ("Icon Set".to_string(), String::new()),
        CfRule::IconRating { .. } => ("Icon Rating".to_string(), String::new()),
        CfRule::DuplicateValues { .. } => ("Duplicate Values".to_string(), String::new()),
        CfRule::UniqueValues { .. } => ("Unique Values".to_string(), String::new()),
        CfRule::Blanks { .. } => ("Blanks".to_string(), String::new()),
        CfRule::NotBlanks { .. } => ("Not Blanks".to_string(), String::new()),
        CfRule::Errors { .. } => ("Errors".to_string(), String::new()),
        CfRule::NoErrors { .. } => ("No Errors".to_string(), String::new()),
        CfRule::AboveAverage { .. } => ("Above Average".to_string(), String::new()),
        CfRule::BelowAverage { .. } => ("Below Average".to_string(), String::new()),
        CfRule::Top10 { rank, percent, .. } => (
            "Top 10".to_string(),
            format!("{}{}", rank, if *percent { "%" } else { "" }),
        ),
        CfRule::Bottom10 { rank, percent, .. } => (
            "Bottom 10".to_string(),
            format!("{}{}", rank, if *percent { "%" } else { "" }),
        ),
        CfRule::TimePeriod { time_period, .. } => (
            "Time Period".to_string(),
            format!("{time_period:?}"),
        ),
    }
}

fn operator_label(op: &ValueOperator) -> &'static str {
    match op {
        ValueOperator::Equal => "=",
        ValueOperator::GreaterThan => ">",
        ValueOperator::GreaterThanOrEqual => ">=",
        ValueOperator::LessThan => "<",
        ValueOperator::LessThanOrEqual => "<=",
        ValueOperator::NotEqual => "<>",
        ValueOperator::Between => "between",
        ValueOperator::NotBetween => "not between",
    }
}

fn value_operator(s: &str) -> ValueOperator {
    match s {
        ">=" => ValueOperator::GreaterThanOrEqual,
        "<=" => ValueOperator::LessThanOrEqual,
        "<>" => ValueOperator::NotEqual,
        ">" => ValueOperator::GreaterThan,
        "<" => ValueOperator::LessThan,
        _ => ValueOperator::Equal,
    }
}

fn text_operator_label(op: &TextOperator) -> &'static str {
    match op {
        TextOperator::Contains => "contains",
        TextOperator::DoesNotContain => "does not contain",
        TextOperator::BeginsWith => "begins with",
        TextOperator::EndsWith => "ends with",
        TextOperator::Equals => "equals",
    }
}

fn text_operator(s: &str) -> TextOperator {
    match s {
        "notcontains" => TextOperator::DoesNotContain,
        "begins" => TextOperator::BeginsWith,
        "ends" => TextOperator::EndsWith,
        "equals" => TextOperator::Equals,
        _ => TextOperator::Contains,
    }
}

/// Does `range` ("A1", "A1:B5", "1:3", "B:D") contain (row, col)?
fn range_contains(range: &str, row: i32, col: i32) -> bool {    let mut parts = range.split(':');
    let start = parts.next().unwrap_or("").trim();
    let end = parts.next().map(|s| s.trim()).unwrap_or(start);
    let (r1, c1) = parse_ref(start);
    let (r2, c2) = parse_ref(end);
    let r1 = if r1 == 0 { 1 } else { r1 };
    let c1 = if c1 == 0 { 1 } else { c1 };
    let r2 = if r2 == 0 { MAX_ROWS } else { r2 };
    let c2 = if c2 == 0 { MAX_COLUMNS } else { c2 };
    row >= r1 && row <= r2 && col >= c1 && col <= c2
}

/// How many cells inside `range` show `value` (Duplicate/Unique preview).
/// Ranges larger than 20k cells are treated as "no match" so a whole-column
/// rule cannot stall the frame.
fn count_value_in_range(
    model: &UserModel<'static>,
    sheet: u32,
    range: &str,
    value: &str,
) -> usize {
    let mut parts = range.split(':');
    let start = parts.next().unwrap_or("").trim();
    let end = parts.next().map(|s| s.trim()).unwrap_or(start);
    let (r1, c1) = parse_ref(start);
    let (r2, c2) = parse_ref(end);
    let r1 = if r1 == 0 { 1 } else { r1 };
    let c1 = if c1 == 0 { 1 } else { c1 };
    let r2 = if r2 == 0 { MAX_ROWS } else { r2 };
    let c2 = if c2 == 0 { MAX_COLUMNS } else { c2 };
    let cells = (r2 - r1 + 1) as i64 * (c2 - c1 + 1) as i64;
    if cells <= 0 || cells > 20_000 {
        return 0;
    }
    let mut count = 0usize;
    for r in r1..=r2 {
        for c in c1..=c2 {
            if let Ok(shown) = model.get_formatted_cell_value(sheet, r, c) {
                if shown == value {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Parse "A1"/"B5"/"3"/"C" -> (row, col); 0 = unspecified dimension.
fn parse_ref(s: &str) -> (i32, i32) {
    let s = s.trim();
    if s.is_empty() {
        return (0, 0);
    }
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits: String = s.chars().skip_while(|c| c.is_ascii_alphabetic()).collect();
    let col = if letters.is_empty() {
        0
    } else {
        column_number(&letters)
    };
    let row = digits.parse::<i32>().unwrap_or(0);
    (row, col)
}

/// Numeric comparison for CellIs CF rules; non-numeric comparisons fall back
/// to string comparison.
fn cell_is_match(op: &ValueOperator, content: &str, formula: &str, formula2: Option<&str>) -> bool {
    let a = content.trim().parse::<f64>();
    let b = formula.trim().parse::<f64>();
    match (a, b) {
        (Ok(x), Ok(y)) => match op {
            ValueOperator::Equal => x == y,
            ValueOperator::GreaterThan => x > y,
            ValueOperator::GreaterThanOrEqual => x >= y,
            ValueOperator::LessThan => x < y,
            ValueOperator::LessThanOrEqual => x <= y,
            ValueOperator::NotEqual => x != y,
            ValueOperator::Between => formula2
                .and_then(|f| f.trim().parse::<f64>().ok())
                .map(|hi| x >= y && x <= hi)
                .unwrap_or(false),
            ValueOperator::NotBetween => formula2
                .and_then(|f| f.trim().parse::<f64>().ok())
                .map(|hi| x < y || x > hi)
                .unwrap_or(false),
        },
        _ => match op {
            ValueOperator::Equal => content == formula,
            ValueOperator::NotEqual => content != formula,
            ValueOperator::Between => formula2
                .map(|hi| content >= formula.trim() && content <= hi.trim())
                .unwrap_or(false),
            _ => false,
        },
    }
}

fn text_match(op: &TextOperator, display: &str, value: &str) -> bool {
    let d = display.to_lowercase();
    let v = value.to_lowercase();
    match op {
        TextOperator::Contains => d.contains(&v),
        TextOperator::DoesNotContain => !d.contains(&v),
        TextOperator::BeginsWith => d.starts_with(&v),
        TextOperator::EndsWith => d.ends_with(&v),
        TextOperator::Equals => d == v,
    }
}

/// Common function names for formula auto-completion (the engine implements
/// 497 functions; this is the frequently-used subset shown in the UI).
const FUNCTION_NAMES: &[&str] = &[
    "ABS", "ACOS", "AND", "ASIN", "ATAN", "AVERAGE", "AVERAGEIF", "AVERAGEIFS", "CEILING",
    "CHAR", "CHOOSE", "CODE", "COLUMN", "CONCAT", "CONCATENATE", "COUNT", "COUNTA", "COUNTBLANK",
    "COUNTIF", "COUNTIFS", "DATE", "DATEDIF", "DAY", "DAYS", "DEGREES", "ERROR.TYPE", "EXACT",
    "EXP", "FALSE", "FIND", "FLOOR", "FORMAT", "HLOOKUP", "HOUR", "IF", "IFERROR", "IFNA",
    "IFS", "INDEX", "INDIRECT", "INT", "ISBLANK", "ISERROR", "ISEVEN", "ISNUMBER", "ISODD",
    "LEFT", "LEN", "LN", "LOG", "LOG10", "LOOKUP", "LOWER", "MATCH", "MAX", "MAXIFS", "MEDIAN",
    "MID", "MIN", "MINIFS", "MINUTE", "MOD", "MONTH", "NOT", "NOW", "OFFSET", "OR", "PI",
    "POWER", "PRODUCT", "PROPER", "QUOTIENT", "RADIANS", "RAND", "RANDBETWEEN", "RANK", "REPT",
    "RIGHT", "ROUND", "ROUNDDOWN", "ROUNDUP", "ROW", "SEARCH", "SECOND", "SIGN", "SIN", "SQRT",
    "STDEV", "STDEVP", "SUBSTITUTE", "SUM", "SUMIF", "SUMIFS", "SUMPRODUCT", "SUMSQ", "TAN",
    "TEXT", "TIME", "TODAY", "TRIM", "TRUE", "TRUNC", "UPPER", "VALUE", "VAR", "VLOOKUP",
    "WEEKDAY", "XLOOKUP", "YEAR",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_export_works() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_selected_cell(1, 1).unwrap();
        wb.set_input(1, 1, "Hello").unwrap();
        wb.set_selection_style("font.b", "true").unwrap();
        wb.set_selection_style("font.color", "#FF0000").unwrap();
        wb.set_selected_cell(2, 2).unwrap();
        wb.set_input(2, 2, "=1+2").unwrap();
        wb.set_selection_style("fill.color", "#FFC000").unwrap();
        wb.set_selected_cell(1, 1).unwrap();
        wb.area_selecting(2, 2).unwrap();
        let path = std::env::temp_dir().join("rds_png_test.png");
        let p = path.to_string_lossy().to_string();
        wb.export_selection_png(&p).expect("png export");
        let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(len > 100, "png too small: {len}");
    }

    #[test]
    fn clipboard_json_roundtrip() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_selected_cell(1, 1).unwrap();
        wb.set_input(1, 1, "42").unwrap();
        wb.set_selection_style("font.b", "true").unwrap();
        wb.set_selected_cell(2, 2).unwrap();
        wb.set_input(2, 2, "hello").unwrap();
        wb.set_selected_cell(1, 1).unwrap();
        wb.area_selecting(2, 2).unwrap();
        let json = wb.selection_json();
        assert!(json.contains("bold") == false); // style keys are short
        // Paste into a fresh workbook at a different origin.
        let mut wb2 = WorkbookState::new_empty().expect("wb2");
        wb2.set_selected_cell(5, 5).unwrap();
        wb2.paste_json(&json).expect("paste json");
        assert_eq!(wb2.display_value(5, 5), "42");
        assert_eq!(wb2.display_value(6, 6), "hello");
        let st = wb2.cell_style_view(5, 5);
        assert!(st.bold, "style should round-trip");
    }

    #[test]
    fn num_fmt_style_roundtrip() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_selected_cell(1, 1).unwrap();
        wb.set_input(1, 1, "42").unwrap();
        wb.set_num_fmt("0.00").unwrap();
        assert_eq!(wb.cell_style_view(1, 1).num_fmt, "0.00");
        wb.set_num_fmt("0%").unwrap();
        assert_eq!(wb.cell_style_view(1, 1).num_fmt, "0%");
        wb.set_num_fmt("").unwrap();
        assert_eq!(wb.cell_style_view(1, 1).num_fmt, "");
    }

    #[test]
    fn num_fmt_on_empty_cell() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_selected_cell(1, 1).unwrap();
        wb.set_num_fmt("0.00").unwrap();
        assert_eq!(wb.cell_style_view(1, 1).num_fmt, "0.00", "empty cell keeps num_fmt");
    }

    #[test]
    fn border_presets_write_through_style() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_selected_cell(1, 1).unwrap();
        wb.area_selecting(2, 2).unwrap();

        // All borders: every cell in the block gets all four sides.
        wb.set_selection_border("all", "thin", "#000000").expect("all borders");
        let a1 = wb.cell_style_view(1, 1);
        assert!(a1.border_top.is_some(), "A1 top");
        assert!(a1.border_left.is_some(), "A1 left");
        let b2 = wb.cell_style_view(2, 2);
        assert!(b2.border_bottom.is_some(), "B2 bottom");
        assert_eq!(a1.border_top.as_ref().unwrap().1, "thin", "style name survives");

        // No borders clears them again.
        wb.set_selection_border("none", "thin", "#000000").expect("no borders");
        assert!(wb.cell_style_view(1, 1).border_top.is_none(), "A1 top cleared");
        assert!(wb.cell_style_view(2, 2).border_bottom.is_none(), "B2 bottom cleared");

        // Outer border on a single cell: colour and line style survive the round trip.
        wb.set_selected_cell(1, 1).unwrap();
        wb.set_selection_border("outer", "medium", "#FF0000").expect("outer border");
        let st = wb.cell_style_view(1, 1);
        assert_eq!(st.border_left.as_ref().unwrap().1, "medium");
        assert_eq!(st.border_left.as_ref().unwrap().0, "#FF0000", "color applied");

        // A single-edge preset leaves the other sides untouched.
        wb.set_selection_border("bottom", "thick", "#0000FF").expect("bottom border");
        let st = wb.cell_style_view(1, 1);
        assert_eq!(st.border_bottom.as_ref().unwrap().1, "thick");
        assert_eq!(st.border_top.as_ref().unwrap().1, "medium", "top unchanged");

        // Unknown presets are rejected instead of silently doing nothing.
        assert!(wb.set_selection_border("diagonal", "thin", "#000000").is_err());
    }

    #[test]
    fn named_style_crud() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_selected_cell(1, 1).unwrap();
        wb.set_input(1, 1, "x").unwrap();
        wb.set_selection_style("fill.color", "#FFC000").unwrap();
        wb.set_selection_style("font.b", "true").unwrap();

        wb.create_named_style_from_selection("Warn").expect("create");
        assert!(wb.named_styles().iter().any(|n| n == "Warn"), "style created");

        wb.rename_named_style("Warn", "Alert").expect("rename");
        assert!(wb.named_styles().iter().any(|n| n == "Alert"), "renamed");
        assert!(!wb.named_styles().iter().any(|n| n == "Warn"), "old name gone");

        wb.set_selected_cell(2, 2).unwrap();
        wb.set_input(2, 2, "y").unwrap();
        wb.apply_named_style("Alert").expect("apply");
        assert!(wb.cell_style_view(2, 2).bold, "style applied from definition");

        wb.delete_named_style("Alert").expect("delete");
        assert!(!wb.named_styles().iter().any(|n| n == "Alert"), "deleted");
    }

    #[test]
    fn cf_duplicate_and_unique_preview() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_input(1, 1, "7").unwrap();
        wb.set_input(2, 1, "7").unwrap();
        wb.set_input(3, 1, "9").unwrap();

        wb.clear_cf_rules();
        wb.add_cf_rule("duplicates", "", "", "A1:A3", "#FFC7CE", "")
            .expect("add duplicates");
        assert!(wb.cf_style_for(1, 1).is_some(), "7 (row 1) is a duplicate");
        assert!(wb.cf_style_for(2, 1).is_some(), "7 (row 2) is a duplicate");
        assert!(wb.cf_style_for(3, 1).is_none(), "9 is unique");

        wb.clear_cf_rules();
        wb.add_cf_rule("unique", "", "", "A1:A3", "#C6EFCE", "")
            .expect("add unique");
        assert!(wb.cf_style_for(3, 1).is_some(), "9 is unique");
        assert!(wb.cf_style_for(1, 1).is_none(), "7 is not unique");
    }

    #[test]
    fn save_uses_temp_file_and_keeps_target() {
        let mut wb = WorkbookState::new_empty().expect("workbook");
        wb.set_input(1, 1, "first").unwrap();
        let dir = std::env::temp_dir();
        let target = dir.join("rds_atomic_save.xlsx");
        let tmp = dir.join("rds_atomic_save.rds-tmp.xlsx");
        let _ = std::fs::remove_file(&target);
        let _ = std::fs::remove_file(&tmp);

        wb.save(Some(target.clone())).expect("first save");
        let first_len = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        assert!(first_len > 0, "target written");

        wb.set_input(2, 2, "second").unwrap();
        wb.save(Some(target.clone())).expect("overwrite save");
        assert!(std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0) > 0, "target still there");
        assert!(!tmp.exists(), "temp file cleaned up");

        // The overwritten file must still open (i.e. it is a valid workbook).
        let reopened = WorkbookState::open(target.clone()).expect("reopen");
        assert_eq!(reopened.display_value(1, 1), "first");
    }
}
