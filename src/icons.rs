//! RDS-EXCEL toolbar icon set.
//!
//! Lucide stroke icons (MIT license, see `assets/icons/LICENSE-LUCIDE`) are
//! embedded at compile time and rendered as inline SVG via
//! `gpui_component::Icon::data`, so no asset registration is required. The
//! three alignment icons are hand-drawn three-line glyphs in the VisiGrid
//! style (text-alignment semantics, not layout-alignment).

use gpui_kit::component::Icon;
use gpui_kit::*;

pub const UNDO: &[u8] = include_bytes!("../assets/icons/undo-2.svg");
pub const REDO: &[u8] = include_bytes!("../assets/icons/redo-2.svg");
pub const BOLD: &[u8] = include_bytes!("../assets/icons/bold.svg");
pub const ITALIC: &[u8] = include_bytes!("../assets/icons/italic.svg");
pub const UNDERLINE: &[u8] = include_bytes!("../assets/icons/underline.svg");
pub const STRIKE: &[u8] = include_bytes!("../assets/icons/strikethrough.svg");
pub const DOLLAR: &[u8] = include_bytes!("../assets/icons/dollar-sign.svg");
pub const PERCENT: &[u8] = include_bytes!("../assets/icons/percent.svg");
pub const MERGE: &[u8] = include_bytes!("../assets/icons/table-cells-merge.svg");
pub const SPLIT: &[u8] = include_bytes!("../assets/icons/table-cells-split.svg");
pub const REMOVE_FMT: &[u8] = include_bytes!("../assets/icons/remove-formatting.svg");
pub const BORDER_ALL: &[u8] = include_bytes!("../assets/icons/border-all.svg");
pub const PALETTE: &[u8] = include_bytes!("../assets/icons/palette.svg");
pub const TYPE: &[u8] = include_bytes!("../assets/icons/type.svg");
pub const SWATCH: &[u8] = include_bytes!("../assets/icons/swatch-book.svg");
pub const LAYERS: &[u8] = include_bytes!("../assets/icons/layers.svg");
pub const LINK: &[u8] = include_bytes!("../assets/icons/link-2.svg");
pub const GLOBE: &[u8] = include_bytes!("../assets/icons/globe.svg");
pub const ROWS: &[u8] = include_bytes!("../assets/icons/rows-3.svg");
pub const COLUMNS: &[u8] = include_bytes!("../assets/icons/columns-3.svg");
pub const TRASH: &[u8] = include_bytes!("../assets/icons/trash.svg");
pub const EYE_OFF: &[u8] = include_bytes!("../assets/icons/eye-off.svg");
pub const EYE: &[u8] = include_bytes!("../assets/icons/eye.svg");
pub const SNOWFLAKE: &[u8] = include_bytes!("../assets/icons/snowflake.svg");
pub const GRID_2X2: &[u8] = include_bytes!("../assets/icons/grid-2x2.svg");
pub const BRUSH: &[u8] = include_bytes!("../assets/icons/brush.svg");
pub const PAINT_ROLLER: &[u8] = include_bytes!("../assets/icons/paint-roller.svg");
pub const IMAGE_DOWN: &[u8] = include_bytes!("../assets/icons/image-down.svg");
pub const MINUS: &[u8] = include_bytes!("../assets/icons/minus.svg");
pub const PLUS: &[u8] = include_bytes!("../assets/icons/plus.svg");
pub const TEXT_WRAP: &[u8] = include_bytes!("../assets/icons/text-wrap.svg");
pub const ARROW_UP_TO_LINE: &[u8] = include_bytes!("../assets/icons/arrow-up-to-line.svg");
pub const ARROW_DOWN_TO_LINE: &[u8] = include_bytes!("../assets/icons/arrow-down-to-line.svg");
pub const GRID_CHECK: &[u8] = include_bytes!("../assets/icons/grid-2x2-check.svg");
pub const GRID_X: &[u8] = include_bytes!("../assets/icons/grid-2x2-x.svg");
pub const DECIMALS_LEFT: &[u8] = include_bytes!("../assets/icons/decimals-arrow-left.svg");
pub const DECIMALS_RIGHT: &[u8] = include_bytes!("../assets/icons/decimals-arrow-right.svg");
pub const CHEVRON_LEFT: &[u8] = include_bytes!("../assets/icons/chevron-left.svg");
pub const CHEVRON_RIGHT: &[u8] = include_bytes!("../assets/icons/chevron-right.svg");

/// Left-aligned text: three lines anchored left with varying lengths.
pub const ALIGN_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h16"/><path d="M4 12h20"/><path d="M4 18h11"/></svg>"#;
/// Centered text: three lines centered with varying lengths.
pub const ALIGN_CENTER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M6 6h12"/><path d="M2 12h20"/><path d="M6 18h12"/></svg>"#;
/// Right-aligned text: three lines anchored right with varying lengths.
pub const ALIGN_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h16"/><path d="M2 12h20"/><path d="M9 18h11"/></svg>"#;
/// Top-aligned text: three lines anchored to the top with decreasing lengths.
pub const ALIGN_TOP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h16"/><path d="M4 12h11"/><path d="M4 18h7"/></svg>"#;
/// Middle-aligned text: three lines centered vertically.
pub const ALIGN_MIDDLE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h7"/><path d="M4 12h16"/><path d="M4 18h7"/></svg>"#;
/// Bottom-aligned text: three lines anchored to the bottom with increasing lengths.
pub const ALIGN_BOTTOM: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h7"/><path d="M4 12h11"/><path d="M4 18h16"/></svg>"#;

// ---- border picker glyphs (batch 19, IronCalc BorderPicker parity) --------
// Each icon draws the cell frame faintly (dashed) plus the edges the preset
// targets, so All / Inner / CenterH / CenterV / Outer / edges / None stay
// distinguishable at 16 px.

/// Outer border only: a solid frame.
pub const BORDER_OUTER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2"/></svg>"#;
/// Inner borders: dashed frame plus the inner cross.
pub const BORDER_INNER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M12 3v18"/><path d="M3 12h18"/></svg>"#;
/// Inner horizontal lines only.
pub const BORDER_CENTER_H: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M3 12h18"/></svg>"#;
/// Inner vertical lines only.
pub const BORDER_CENTER_V: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M12 3v18"/></svg>"#;
/// No borders: dashed frame only.
pub const BORDER_NONE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/></svg>"#;
/// Top edge only.
pub const BORDER_TOP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M3 3h18"/></svg>"#;
/// Bottom edge only.
pub const BORDER_BOTTOM: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M3 21h18"/></svg>"#;
/// Left edge only.
pub const BORDER_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M3 3v18"/></svg>"#;
/// Right edge only.
pub const BORDER_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect width="18" height="18" x="3" y="3" rx="2" stroke-dasharray="2 3"/><path d="M21 3v18"/></svg>"#;
/// Line-style menu glyph: three strokes of different weights.
pub const LINE_STYLE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 7h16"/><path d="M4 12h16" stroke-width="1.4"/><path d="M4 17h16" stroke-dasharray="4 3"/></svg>"#;

/// Build a toolbar icon button glyph.
///
/// `active` switches the stroke color from the muted text color to the
/// selection accent, mirroring the IronCalc icon-button active state.
pub fn icon(svg: &'static [u8], active: bool, text: Hsla, accent: Hsla) -> Icon {
    Icon::default()
        .data(svg)
        .w(px(16.0))
        .h(px(16.0))
        .text_color(if active { accent } else { text })
}
