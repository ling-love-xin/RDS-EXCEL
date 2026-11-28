//! Main application view: menu bar, formula bar, virtualized grid, sheet
//! tabs and status bar, plus keyboard navigation and cell editing.
//!
//! Split into `src/app/` submodules: types (constants/state types), edit
//! (editing state machine), input (keyboard), actions (menu actions),
//! grid (grid render), bars (toolbar/menus/sidebar), dialogs, drawer.

pub mod actions;
pub mod bars;
pub mod color;
pub mod dialogs;
pub mod drawer;
pub mod edit;
pub mod grid;
pub mod ime;
pub mod input;
pub mod types;

use types::*;

use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder;

use crate::engine::{ArrowDirection, MAX_COLUMNS, PageDirection, WorkbookState};
use crate::icons;
#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuKind {
    File,
    Edit,
    View,
    Insert,
    Format,
    Formulas,
}

/// Column-resize drag state (window coordinates).
#[derive(Clone, Copy)]
struct ColResize {
    col: i32,
    x0: f64,
    w0: f64,
}

/// Row-resize drag state (window coordinates).
#[derive(Clone, Copy)]
struct RowResize {
    row: i32,
    y0: f64,
    h0: f64,
}

/// Sheet-tab rename editing state.
struct RenameState {
    sheet: u32,
    text: String,
}

/// Sheet-tab drag (reorder) state.
#[derive(Clone, Copy)]
struct SheetDrag {
    from: u32,
}

/// Sheet-tab right-click menu.
struct SheetMenu {
    x: f64,
    y: f64,
}

/// Which sidebar workbook item the right-click menu refers to (batch 13).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SidebarItem {
    Current,
    Pinned(usize),
    Recent(usize),
}

/// Sidebar workbook-item right-click menu (IronCalc LeftDrawer parity).
struct SidebarMenu {
    item: SidebarItem,
    x: f64,
    y: f64,
}

/// Snapshot of the formula helper for headless assertions (batch 21).
pub enum HelperState {
    /// Function-name list with the typed prefix and the highlighted row.
    List {
        names: Vec<String>,
        prefix: String,
        selected: usize,
        replace_from: usize,
    },
    /// Signature card: which function and which argument is active.
    Detail {
        name: String,
        active: usize,
        collapsed: bool,
    },
}

/// Formula helper popup (IronCalc `FormulaHelper` parity, batch 21).
enum Completion {
    /// Function-name list: candidates filtered by the typed prefix.
    List {
        names: Vec<String>,
        /// typed prefix, highlighted inside each row (upper-cased).
        prefix: String,
        /// char offset in the edit text where the inserted name replaces text.
        replace_from: usize,
        selected: usize,
    },
    /// Signature card shown while the cursor sits inside a call.
    Detail {
        name: String,
        /// zero-based index of the argument the cursor is in.
        active: usize,
    },
}

/// One sheet-tab position (window coords) recorded during render for drag-drop.
#[derive(Clone, Copy)]
struct TabBound {
    sheet: u32,
    x0: f64,
    x1: f64,
}

/// Context menu items of the sheet tab.
enum SheetMenuKind {
    Sheet(u32),
    Unhide,
}

/// Secondary panel opened from the Format menu (batch 2); also reused as the
/// toolbar dropdown kinds (batch 8).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SubPanel {
    FontSize,
    TextColor,
    FillColor,
    NumFmt,
    /// Border presets (batch 17): all / outer / inner / none / per edge.
    Border,
}

/// Nested submenu of the border picker (batch 19): IronCalc opens the colour
/// palette and the line-style list from two rows of the same popover.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BorderSub {
    Color,
    Style,
}

/// Which palette opened the advanced colour picker (batch 20): the same HSV
/// popover serves the font colour, the fill colour and the border colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdvColorTarget {
    Font,
    Fill,
    Border,
}

/// Advanced colour picker state (batch 20, IronCalc `AdvancedColorPicker`):
/// HSV选择 + hex 输入，改动即时预览。
struct AdvColorState {
    target: AdvColorTarget,
    h: f32,
    s: f32,
    v: f32,
    /// Hex text buffer shown in the field (without the leading `#`).
    hex: String,
    hex_focus: bool,
}

/// Which style toggle to query for menu checkmark display.
enum StyleFlag {
    Bold,
    Italic,
    Underline,
    Strike,
    Wrap,
}

/// Find / Replace dialog state (batch 3).
struct FindState {
    query: String,
    replace: String,
    input: FindInput,
    last_found: Option<(i32, i32)>,
}

/// Which text field of the Find dialog is focused.
#[derive(Clone, Copy)]
enum FindInput {
    Query,
    Replace,
}

/// Fill-handle drag state (batch 3 autofill).
#[derive(Clone, Copy)]
struct FillDrag {
    r0: i32,
    c0: i32,
}

/// Command palette state (VisiGrid-style, Ctrl+K).
struct CommandPalette {
    query: String,
    selected: usize,
}

/// Conditional-formatting dialog state (batch 4).
struct CfPanel {
    rule_type: usize,
    operator: usize,
    value: String,
    fill_idx: Option<usize>,
    font_idx: Option<usize>,
}

/// Defined-name manager dialog state (batch 4).
struct NamesPanel {
    name: String,
    formula: String,
    input: usize,
}

/// Named-style name box state (batch 16). `target` is the style being renamed;
/// `None` means "create a new style from the selected cell".
struct StylePanel {
    name: String,
    target: Option<String>,
}

/// Hyperlink dialog state (batch 4).
struct LinkPanel {
    target: String,
    label: String,
    input: usize,
}

// ---------------------------------------------------------------------------
// Batch 5: IronCalc layout parity types
// ---------------------------------------------------------------------------

/// Right-hand drawer content kinds (IronCalc RightDrawer + VisiGrid Inspector).
#[derive(Clone, Copy, PartialEq, Eq)]
enum DrawerKind {
    ConditionalFormatting,
    NamedRanges,
    NamedStyles,
    Themes,
    RegionalSettings,
    Inspector,
}

impl DrawerKind {
    fn title(&self) -> &'static str {
        match self {
            DrawerKind::ConditionalFormatting => "Conditional Formatting",
            DrawerKind::NamedRanges => "Named Ranges",
            DrawerKind::NamedStyles => "Named Styles",
            DrawerKind::Themes => "Themes",
            DrawerKind::RegionalSettings => "Regional Settings",
            DrawerKind::Inspector => "Cell Inspector",
        }
    }
}

/// Right-click context menu on the grid (cell / column header / row header).
#[derive(Clone, Copy)]
enum GridMenuKind {
    Cell { row: i32, col: i32 },
    Column { col: i32, count: i32 },
    Row { row: i32, count: i32 },
}

/// Position of the grid context menu (window coordinates).
#[derive(Clone, Copy)]
struct GridMenu {
    x: f64,
    y: f64,
}

/// Numeric prompt opened from the grid context menu.
enum PromptKind {
    ColumnWidth { col: i32, count: i32 },
    RowHeight { row: i32, count: i32 },
    /// IronCalc FormatPicker: raw number-format string input.
    NumFmt,
}

/// Numeric prompt state (column width / row height input).
struct PromptState {
    kind: PromptKind,
    text: String,
}

/// Link hover tooltip target (cell position within the grid area).
struct LinkHoverCell {
    row: i32,
    col: i32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    target: String,
    tooltip: String,
    internal: bool,
}

// ---------------------------------------------------------------------------
// Batch 6: interaction enhancement types
// ---------------------------------------------------------------------------

/// Editor state exposed in the formula bar (IronCalc accept/cruise/edit).
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditorMode {
    Ready,
    Edit,
    Cruise,
    Accept,
}

/// Format painter state: source style snapshot + origin range.
struct FormatPaint {
    style: crate::engine::CellStyleView,
    /// VisiGrid locked mode: keep applying until Esc (double-toggle / second
    /// activation switches single-shot -> locked).
    locked: bool,
}
pub struct AppView {
    pub wb: WorkbookState,
    focus: FocusHandle,
    open_menu: Option<MenuKind>,
    grid_lines: bool,
    /// VisiGrid "System" theme: follow the OS dark/light appearance (batch 10).
    theme_system: bool,
    /// Recently opened workbooks (persisted, batch 10 workbook management).
    recent_files: Vec<String>,
    /// Pinned workbook paths shown at the top of the sidebar (batch 13,
    /// IronCalc LeftDrawer "pinned" group, persisted).
    sidebar_pinned: Vec<String>,
    /// Right-click menu on a sidebar workbook item (batch 13).
    sidebar_menu: Option<SidebarMenu>,
    /// Whether the Recent Files flyout is open (rendered over the File menu).
    recent_menu: bool,
    /// Our own entity handle, set by the event callbacks so async file
    /// operations (open/save) can update this view from a background task.
    view_handle: Option<Entity<AppView>>,
    /// Drag / edit state (batch 1: full IronCalc feature parity).
    resize_col: Option<ColResize>,
    resize_row: Option<RowResize>,
    renaming: Option<RenameState>,
    sheet_drag: Option<SheetDrag>,
    sheet_menu: Option<SheetMenu>,
    completion: Option<Completion>,
    /// Formula helper detail card collapsed state. IronCalc remembers this in
    /// a module-level `lastCollapsed`, so it survives between formulas.
    helper_collapsed: bool,
    /// Tab bounds recorded during render (for drag-reorder hit-testing).
    tab_bounds: Vec<TabBound>,
    /// Context menu currently shown (sheet tab menu).
    sheet_menu_kind: Option<SheetMenuKind>,
    /// Secondary Format panel (font size / colors / number format).
    sub_panel: Option<SubPanel>,
    /// Border picker state (batch 19, IronCalc `BorderPicker` parity): the
    /// pressed border type, the line style and colour applied with it, and
    /// which nested submenu (colour / line style) is expanded.
    border_kind: Option<String>,
    border_color: String,
    border_style: String,
    border_sub: Option<BorderSub>,
    /// Advanced colour picker (batch 20) and whether a drag is in progress.
    adv_color: Option<AdvColorState>,
    adv_dragging: bool,
    /// Grid zoom factor (batch 3).
    zoom: f32,
    /// Find / Replace dialog (batch 3).
    find_state: Option<FindState>,
    /// Fill-handle drag for autofill (batch 3).
    fill_drag: Option<FillDrag>,
    /// Mouse-drag selection anchor (VisiGrid-style drag to multi-select).
    drag_select: Option<(i32, i32)>,
    /// Mouse position where a drag-select gesture started (window coords);
    /// used for the Excel-style drag threshold so a click with a tiny wobble
    /// does not turn into a range (batch 9 regression fix).
    drag_origin: Option<(f32, f32)>,
    /// Whether the left button is currently held on the grid (batch 9): the
    /// cell on_mouse_move must only extend the selection while the button is
    /// down, and cell-level mouse_up clears it (real-window mouse_up is not
    /// reliably captured by the grid-level capture_any_mouse_up).
    grid_pressed: bool,
    /// First character typed on a selected cell (batch 18): the editor takes
    /// it from the keydown, and this copy lets the platform's follow-up
    /// `WM_CHAR` be recognised as an echo instead of inserted twice.
    cruise_char: Option<String>,
    /// Row-header drag anchor for multi-row selection (VisiGrid header drag).
    row_header_drag: Option<i32>,
    /// Column-header drag anchor for multi-column selection.
    col_header_drag: Option<i32>,
    /// Command palette (batch 3, VisiGrid-style).
    command_palette: Option<CommandPalette>,
    /// Conditional-formatting dialog (batch 4).
    cf_panel: Option<CfPanel>,
    /// Defined-name manager dialog (batch 4).
    names_panel: Option<NamesPanel>,
    /// Named-style name box (batch 16): create / rename a cell style from the
    /// formatting of the selected cell.
    style_panel: Option<StylePanel>,
    /// Hyperlink dialog (batch 4).
    link_panel: Option<LinkPanel>,
    /// Right drawer (batch 5).
    drawer: Option<DrawerKind>,
    drawer_width: f64,
    drawer_resizing: bool,
    /// Grid right-click menu (batch 5).
    grid_menu: Option<GridMenu>,
    grid_menu_kind: Option<GridMenuKind>,
    /// Numeric prompt (batch 5).
    prompt: Option<PromptState>,
    /// Link hover tooltip (batch 5).
    link_hover: Option<LinkHoverCell>,
    /// Read-only mode (batch 5).
    read_only: bool,
    /// Formula bar editor state (batch 6).
    editor_mode: EditorMode,
    /// Format painter snapshot (batch 6).
    format_painter: Option<FormatPaint>,
    /// Toolbar horizontal scroll offset (px) for narrow windows (batch 6 fix).
    toolbar_offset: f32,
    /// X position (px) of the last clicked menu button, used to anchor the
    /// dropdown below that button instead of the window left edge.
    menu_anchor_x: f32,
    /// Hover tooltip (text, window x, window y), IronCalc-style button hints.
    tooltip: Option<(String, f32, f32)>,
    /// Merge-cell dropdown (IronCalc merge menu): Merge / Merge & Center / Unmerge.
    merge_menu: bool,
    /// Toolbar dropdown (batch 8, IronCalc toolbar alignment): number-format
    /// "123", font color and fill color pickers. Reuses the SubPanel content
    /// rendering, anchored below the toolbar instead of the Format menu.
    toolbar_drop: Option<SubPanel>,
    /// Set when a click landed on a toolbar dropdown item; grid cells check it
    /// (gpui dispatches the same event to overlapping elements) and ignore the
    /// click, then it is cleared on the next mouse-up.
    drop_hit: bool,
    /// Font size box edit state (IronCalc editable font-size input, batch 12).
    font_size_edit: Option<String>,
    /// Name-box dropdown (IronCalc FormulaBarMenu: defined-name navigation).
    name_drop: bool,
    /// Modal error alert (IronCalc Alert dialogs for merge/delete failures).
    alert: Option<(String, String)>,
}

impl AppView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let wb = WorkbookState::new_empty().expect("failed to create workbook");
        let mut app = Self {
            wb,
            focus: cx.focus_handle(),
            open_menu: None,
            grid_lines: true,
            theme_system: false,
            recent_files: Vec::new(),
            recent_menu: false,
            view_handle: None,
            resize_col: None,
            resize_row: None,
            renaming: None,
            sheet_drag: None,
            sheet_menu: None,
            completion: None,
            helper_collapsed: false,
            tab_bounds: Vec::new(),
            sheet_menu_kind: None,
            sub_panel: None,
            border_kind: None,
            border_color: "#000000".to_string(),
            border_style: "thin".to_string(),
            border_sub: None,
            adv_color: None,
            adv_dragging: false,
            zoom: 1.0,
            find_state: None,
            fill_drag: None,
            drag_select: None,
            drag_origin: None,
            grid_pressed: false,
            cruise_char: None,
            row_header_drag: None,
            col_header_drag: None,
            command_palette: None,
            cf_panel: None,
            names_panel: None,
            style_panel: None,
            link_panel: None,
            drawer: None,
            drawer_width: DRAWER_DEFAULT,
            drawer_resizing: false,
            grid_menu: None,
            grid_menu_kind: None,
            prompt: None,
            link_hover: None,
            read_only: false,
            editor_mode: EditorMode::Ready,
            format_painter: None,
            toolbar_offset: 0.0,
            menu_anchor_x: 0.0,
            tooltip: None,
            merge_menu: false,
            toolbar_drop: None,
            drop_hit: false,
            font_size_edit: None,
            name_drop: false,
            alert: None,
            sidebar_pinned: Vec::new(),
            sidebar_menu: None,
        };
        app.load_recent_files();
        app.load_pinned_files();
        // Batch 20 snapshot hook: `RDS_SNAPSHOT=panel` opens the fill palette
        // with the advanced colour popover, `RDS_SNAPSHOT=applied` also paints
        // A1 with the picked colour. Only used to capture UI screenshots.
        match std::env::var("RDS_SNAPSHOT").as_deref() {
            Ok("palette") => app.open_color_palette(true),
            Ok("panel") => {
                app.open_color_palette(true);
                app.open_advanced_color(AdvColorTarget::Fill, "#00A2FF");
            }
            Ok("applied") => {
                let _ = app.wb.set_selected_cell(1, 1);
                app.open_advanced_color(AdvColorTarget::Fill, "#000000");
                app.advanced_color_begin_hex_edit();
                for ch in ['0', '0', 'A', '2', 'F', 'F'] {
                    app.advanced_color_type(Some(ch));
                }
                app.apply_advanced_color();
                let _ = app.wb.set_selected_cell(2, 1);
            }
            // Batch 21: the formula helper, name list and signature card.
            Ok("helper") => {
                let _ = app.wb.set_selected_cell(3, 2);
                app.editor_mode = EditorMode::Edit;
                app.set_formula_text("=SU");
            }
            Ok("helper_detail") => {
                let _ = app.wb.set_selected_cell(3, 2);
                app.editor_mode = EditorMode::Edit;
                app.set_formula_text("=VLOOKUP(B1,");
            }
            // Flip check: a cell low in the window pushes the card upward.
            Ok("helper_low") => {
                let _ = app.wb.set_selected_cell(18, 2);
                app.editor_mode = EditorMode::Edit;
                app.set_formula_text("=SU");
            }
            _ => {}
        }
        app
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    // ---- formula bar content -------------------------------------------

    pub fn formula_text(&self) -> String {
        if let Some(ed) = &self.wb.editing {
            ed.text.clone()
        } else {
            self.wb.selected_content()
        }
    }

    // ---- integration-test accessors ------------------------------------

    pub fn column_width(&self, col: i32) -> f32 {
        self.wb.column_width(col) as f32
    }

    pub fn row_height(&self, row: i32) -> f32 {
        self.wb.row_height(row) as f32
    }

    pub fn selection_range(&self) -> [i32; 4] {
        self.wb.view().range
    }

    /// Whether a toolbar dropdown ("123" / font color / fill color) is open.
    pub fn toolbar_drop_open(&self) -> bool {
        self.toolbar_drop.is_some()
    }

    /// Number-format code of a cell (test accessor).
    pub fn cell_num_fmt(&self, row: i32, col: i32) -> String {
        // Accessor takes 0-based (row, col); engine is 1-based.
        self.wb.cell_style_view(row + 1, col + 1).num_fmt
    }

    /// Anchor x of the last clicked toolbar button (test accessor).
    pub fn toolbar_anchor_x(&self) -> f32 {
        self.menu_anchor_x
    }

    // ---- editing --------------------------------------------------------

}

impl Focusable for AppView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let focus = self.focus.clone();

        // ---- IME / platform text input (batch 18) ------------------------
        // `Window::handle_input` only arms the next frame and must run inside
        // the paint phase, so the registration happens in a `canvas` element's
        // paint callback below. Bounds are computed here because we need the
        // editing cell's window rect.
        let ime_bounds = if self.wb.editing.is_some() && !self.read_only {
            self.editor_bounds(window)
        } else {
            None
        };

        // ---- menu bar + dropdown ----------------------------------------

        let mut bar = div()
            .flex().flex_row()
            .items_center()
            .h(px(MENU_H))
            .px_2()
            .gap_0p5()
            .bg(C_MENU_BG)
            .border_b_1()
            .border_color(C_BORDER)
            .child(
                div()
                    .px_1p5()
                    .py_0p5()
                    .rounded_md()
                    .text_size(px(13.))
                    .text_color(C_MUTED)
                    .child(self.wb.workbook_name()),
            );

        for (kind, label) in [
            (MenuKind::File, "File"),
            (MenuKind::Edit, "Edit"),
            (MenuKind::View, "View"),
            (MenuKind::Insert, "Insert"),
            (MenuKind::Format, "Format"),
            (MenuKind::Formulas, "Formulas"),
        ] {
            if self.read_only {
                continue;
            }
            let is_open = self.open_menu == Some(kind);
            let k = kind;
            let view = view.clone();
            bar = bar.child(
                div()
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .bg(if is_open { C_HOVER_BG } else { C_MENU_BG })
                    .text_size(px(13.))
                    .text_color(C_TEXT)
                    .hover(|s| s.bg(C_HOVER_BG))
                    .child(label)                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        view.update(cx, |app, cx| {
                        app.view_handle = Some(view.clone());
                            app.menu_anchor_x = ev.position.x.as_f32();
                            app.open_menu = if app.open_menu == Some(k) { None } else { Some(k) };
                            app.sub_panel = None;
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );
        }
        bar = bar
            .when(!self.read_only, |b| {
                b.child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_md()
                        .text_size(px(13.))
                        .text_color(C_MUTED)
                        .hover(|s| s.bg(C_HOVER_BG))
                        .child("Commands ⌘K")
                        .on_mouse_down(MouseButton::Left, {
                            let v = view.clone();
                            move |_ev, window, cx| {
                                v.update(cx, |app, cx| {
                                    app.view_handle = Some(v.clone());
                                    app.open_palette();
                                    cx.notify();
                                });
                                let _ = window;
                            }
                        }),
                )
            })
            .when(self.read_only, |b| {
                b.child(
                    div()
                        .px_1p5()
                        .py_0p5()
                        .rounded_md()
                        .bg(C_SELECT_BG)
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(C_SELECT_BORDER)
                        .child("READ-ONLY"),
                )
            })
            .child(div().flex_1());

        // Dropdown panel (absolute below the menu bar).
        let mut dropdown = div();
        if let Some(kind) = self.open_menu {
            dropdown = dropdown.child(self.render_menu_panel(kind, view.clone()));
        }
        if self.recent_menu {
            dropdown = dropdown.child(self.render_recent_menu(view.clone()));
        }

        // ---- toolbar (IronCalc-style single icon row; hidden in read-only) -

        let toolbar: AnyElement = if self.read_only {
            div().into_any_element()
        } else {
            self.render_toolbar(window, view.clone()).into_any_element()
        };

        // ---- formula bar ------------------------------------------------

        let formula_text = self.formula_text();
        let editing = self.wb.editing.is_some();
        let name_ref = self.wb.selection_ref();
        let mode_label = match self.editor_mode {
            EditorMode::Ready => "",
            EditorMode::Edit => "EDIT",
            EditorMode::Cruise => "CRUISE",
            EditorMode::Accept => "ACCEPT",
        };
        let v_formula = view.clone();
        let v_name = view.clone();
        let name_box = div()
            .flex().flex_row().items_center()
            .gap_0p5()
            .px_1p5()
            .py_0p5()
            .rounded_sm()
            .when(self.name_drop, |d| d.bg(C_SELECT_BG))
            .hover(|s| s.bg(C_HOVER_BG))
            .child(
                div()
                    .w(px(60.0))
                    .text_size(px(12.))
                    .text_color(if self.name_drop { C_SELECT_BORDER } else { C_MUTED })
                    .child(name_ref),
            )
            .child(
                div()
                    .text_size(px(9.))
                    .text_color(if self.name_drop { C_SELECT_BORDER } else { C_MUTED })
                    .child("▼"),
            )
            .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                v_name.update(cx, |app, cx| {
                    app.view_handle = Some(v_name.clone());
                    if app.click_was_for_picker() {
                        cx.notify();
                        return;
                    }
                    app.name_drop = !app.name_drop;
                    cx.notify();
                });
                let _ = window;
            });
        let formula = div()
            .flex().flex_row()
            .items_center()
            .h(px(FORMULA_H))
            .px_2()
            .gap_2()
            .border_b_1()
            .border_color(C_BORDER)
            .child(name_box)
            .child(div().flex_none().text_size(px(12.)).text_color(C_MUTED).child("fx"))
            .child(
                div()
                    .flex_none()
                    .w(px(46.0))
                    .text_size(px(9.))
                    .text_color(if editing { C_SELECT_BORDER } else { C_MUTED })
                    .font_weight(FontWeight::BOLD)
                    .child(mode_label),
            )
            .child(
                div()
                    .flex_1()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .bg(if editing { C_PANEL_BG } else { C_HEADER_BG })
                    .text_size(px(13.))
                    .child(render_highlighted(&formula_text))
                    .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                        v_formula.update(cx, |app, cx| {
                            app.view_handle = Some(v_formula.clone());
                            // A click aimed at an open toolbar dropdown / menu
                            // must not leak onto the formula bar and start
                            // editing (batch 17: border preset clicks did).
                            if app.click_was_for_picker() {
                                cx.notify();
                                return;
                            }
                            app.begin_edit();
                            cx.notify();
                        });
                        let _ = window;
                    }),
            );

        // ---- grid --------------------------------------------------------

        let grid = self.render_grid(window, view.clone());

        // ---- sheet tabs --------------------------------------------------

        let props = self.wb.sheet_properties();
        let active = self.wb.sheet();
        let mut tabs = div()
            .flex().flex_row()
            .items_center()
            .h(px(TABS_H))
            .px_2()
            .gap_1()
            .border_t_1()
            .border_color(C_BORDER)
            .bg(C_HEADER_BG)
            .capture_any_mouse_up({
                let v = view.clone();
                move |ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        app.end_sheet_drag(ev.position.x.into());
                        app.end_col_resize();
                        app.end_row_resize();
                        cx.notify();
                    });
                    let _ = window;
                }
            });
        self.tab_bounds.clear();
        let mut tab_x = 8.0f64;
        for (i, prop) in props.iter().enumerate() {
            if prop.state != "visible" {
                continue;
            }
            let i = i as u32;
            let name = prop.name.clone();
            let is_active = i == active;
            let tab_color = match &prop.color {
                ironcalc::base::types::Color::Rgb(s) => color_hex_to_style(s),
                _ => None,
            };
            let w_est = 16.0 + name.chars().count() as f64 * 8.0 + 14.0;
            self.tab_bounds
                .push(TabBound { sheet: i, x0: tab_x, x1: tab_x + w_est });
            tab_x += w_est + 4.0;

            // Rename edit mode for this tab?
            let renaming_text = self
                .renaming
                .as_ref()
                .filter(|r| r.sheet == i)
                .map(|r| r.text.clone());
            let shown = renaming_text.as_deref().unwrap_or(&name).to_string();

            let view = view.clone();
            let v_click = view.clone();
            let v_right = view.clone();
            let v_ren = view.clone();
            let v_drag = view.clone();
            let mut tab_el = div()
                .px_2()
                .py_1()
                .rounded_md()
                .bg(if is_active { C_PANEL_BG } else { C_HEADER_BG })
                .border_1()
                .border_color(if is_active { C_SELECT_BORDER } else { C_BORDER })
                .text_size(px(12.))
                .text_color(C_TEXT);
            // Tab color stripe (top) + label.
            let mut inner = div().flex().flex_col().items_center();
            inner = inner.child(
                div()
                    .w(px(28.0))
                    .h(px(3.0))
                    .mb_0p5()
                    .bg(tab_color.unwrap_or(hsla(0., 0., 0., 0.))),
            );
            inner = inner.child(div().child(shown));
            tab_el = tab_el
                .child(inner)
                .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    let i = i as u32;
                    v_click.update(cx, |app, cx| {
                        app.view_handle = Some(v_click.clone());
                        let _ = app.wb.set_selected_sheet(i);
                        app.wb.editing = None;
                        app.open_menu = None;
                        if ev.click_count >= 2 {
                            app.renaming = Some(RenameState {
                                sheet: i,
                                text: app.wb.sheet_name(i),
                            });
                            app.sheet_drag = None;
                        } else {
                            app.start_sheet_drag(i);
                        }
                        cx.notify();
                    });
                    let _ = window;
                })
                .on_mouse_down(MouseButton::Right, move |ev, window, cx| {
                    v_right.update(cx, |app, cx| {
                        app.view_handle = Some(v_right.clone());
                        if app.read_only {
                            return;
                        }
                        app.sheet_menu = Some(SheetMenu {
                            x: ev.position.x.into(),
                            y: ev.position.y.into(),
                        });
                        app.sheet_menu_kind = Some(SheetMenuKind::Sheet(i as u32));
                        cx.notify();
                    });
                    let _ = window;
                });
            let _ = v_ren;
            let _ = v_drag;
            tabs = tabs.child(tab_el);
        }
        let v_plus = view.clone();
        tabs = tabs.child(
            div()
                .px_1p5()
                .py_1()
                .rounded_md()
                .hover(|s| s.bg(C_HOVER_BG))
                .text_size(px(16.))
                .text_color(C_MUTED)
                .child("+")                .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                    v_plus.update(cx, |app, cx| {
                        app.view_handle = Some(v_plus.clone());
                        if app.read_only {
                            return;
                        }
                        app.insert_sheet();
                        app.open_menu = None;
                        cx.notify();
                    });
                    let _ = window;
                }),
        );
        let v_blank = view.clone();
        tabs = tabs.child(
            div()
                .flex_1()
                .on_mouse_down(MouseButton::Right, move |ev, window, cx| {
                    let v = v_blank.clone();
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        if app.read_only {
                            return;
                        }
                        app.sheet_menu = Some(SheetMenu {
                            x: ev.position.x.into(),
                            y: ev.position.y.into(),
                        });
                        app.sheet_menu_kind = Some(SheetMenuKind::Unhide);
                        cx.notify();
                    });
                    let _ = window;
                }),
        );

        // ---- status bar --------------------------------------------------

        let status = self.wb.status.clone().unwrap_or_default();
        let sheet_name = self.wb.active_sheet_name();
        let sel_status = self.wb.selection_status();
        let sel_value = self.wb.selected_value();
        let dirty = self.wb.dirty;
        let status_bar = div()
            .flex().flex_row()
            .items_center()
            .h(px(STATUS_H))
            .px_2()
            .gap_3()
            .border_t_1()
            .border_color(C_BORDER)
            .bg(C_HEADER_BG)
            .text_size(px(11.))
            .text_color(C_MUTED)
            .child(sel_status)
            .child(sel_value)
            .child(div().flex_1())
            .child(sheet_name)
            .child(if dirty { "●" } else { "" })
            .child(status);

        // ---- root --------------------------------------------------------

        div()
            .size_full()
            .relative()
            .flex().flex_col()
            .bg(C_MENU_BG)
            .child(bar)
            .child(dropdown)
            .child(toolbar)
            .child(formula)
            .child(
                div()
                    .flex_1()
                    .relative()
                    .flex().flex_row()
                    .overflow_hidden()
                    .child(self.render_sidebar(view.clone()))
                    .child(
                        div()
                            .flex_1()
                            .relative()
                            .overflow_hidden()
                            .child(
                                div()
                                    .absolute()
                                    .top(px(0.0))
                                    .left(px(0.0))
                                    .w(px(ROW_HEADER_W))
                                    .h(px(COL_HEADER_H))
                                    .bg(C_HEADER_BG)
                                    .border_r_1()
                                    .border_b_1()
                                    .border_color(C_BORDER)
                                    .on_mouse_down(MouseButton::Left, {
                                        let v = view.clone();
                                        move |_ev, window, cx| {
                                            v.update(cx, |app, cx| {
                                                app.view_handle = Some(v.clone());
                                                app.select_all();
                                                cx.notify();
                                            });
                                            let _ = window;
                                        }
                                    }),
                            )
                            .child(grid)
                            .on_scroll({
                                let v = view.clone();
                                move |ev, window, cx| {
                                    v.update(cx, |app, cx| {
                                        app.view_handle = Some(v.clone());
                                        app.scroll_by(ev.delta);
                                        cx.notify();
                                    });
                                    let _ = window;
                                }
                            }),
                    )
                    .child(self.render_drawer(window, view.clone())),
            )
            .child(tabs)
            .child(status_bar)
            .child(self.render_sheet_menu(view.clone()))
            .child(self.render_sub_panel(view.clone()))
            .child(self.render_find_dialog(view.clone()))
            .child(self.render_command_palette(view.clone()))
            .child(self.render_link_dialog(view.clone()))
            .child(self.render_grid_menu(view.clone()))
            .child(self.render_link_tooltip(view.clone()))
            .child(self.render_prompt_dialog(window, view.clone()))
            .child(self.render_name_drop(view.clone()))
            .child(self.render_alert(view.clone()))
            .child(self.render_toolbar_tooltip(view.clone()))
            .child(self.render_merge_menu(window, view.clone()))
            .child(self.render_toolbar_dropdown(window, view.clone()))
            .child(self.render_advanced_color(window, view.clone()))
            .child(self.render_sidebar_menu(view.clone()))
            .child(match ime_bounds {
                Some(bounds) => {
                    let v = view.clone();
                    let f = focus.clone();
                    canvas(
                        |_bounds, _window, _cx| (),
                        move |_bounds, _, window, cx| {
                            window.handle_input(
                                &f,
                                ElementInputHandler::new(bounds, v.clone()),
                                cx,
                            );
                        },
                    )
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .w(px(0.0))
                    .h(px(0.0))
                    .into_any_element()
                }
                None => div().w(px(0.0)).h(px(0.0)).into_any_element(),
            })
            .track_focus(&focus)
            .on_mouse_move({
                let v = view.clone();
                move |ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        if app.drawer_resizing {
                            let wx: f64 = ev.position.x.into();
                            app.drawer_width = (DRAWER_MAX - wx).clamp(DRAWER_MIN, DRAWER_MAX);
                            cx.notify();
                        }
                    });
                    let _ = window;
                }
            })
            .capture_any_mouse_up({
                let v = view.clone();
                move |_ev, window, cx| {
                    v.update(cx, |app, _cx| {
                        app.view_handle = Some(v.clone());
                        app.drawer_resizing = false;
                        app.drop_hit = false;
                    });
                    let _ = window;
                }
            })
            .on_key_down({
                let v = view.clone();
                move |ev, window, cx| {
                    v.update(cx, |app, cx| {
                        app.view_handle = Some(v.clone());
                        app.on_key_down(ev, window, cx);
                    });
                }
            })
    }
}
#[cfg(test)]
mod tests {
    use super::{autoscroll_step, autoscroll_step_for, autoscroll_overshoot};

    const ORIGIN: (f32, f32) = (92.0, 148.0);
    const SIZE: (f32, f32) = (800.0, 600.0);

    #[test]
    fn inside_the_grid_does_not_scroll() {
        assert_eq!(autoscroll_step((400.0, 400.0), ORIGIN, SIZE), (0, 0));
        // Exactly on the edges is still inside.
        assert_eq!(autoscroll_step((92.0, 148.0), ORIGIN, SIZE), (0, 0));
        assert_eq!(autoscroll_step((892.0, 748.0), ORIGIN, SIZE), (0, 0));
    }

    #[test]
    fn past_an_edge_scrolls_toward_it() {
        assert_eq!(autoscroll_step((400.0, 749.0), ORIGIN, SIZE), (1, 0)); // below
        assert_eq!(autoscroll_step((400.0, 147.0), ORIGIN, SIZE), (-1, 0)); // above
        assert_eq!(autoscroll_step((893.0, 400.0), ORIGIN, SIZE), (0, 1)); // right
        assert_eq!(autoscroll_step((91.0, 400.0), ORIGIN, SIZE), (0, -1)); // left
        assert_eq!(autoscroll_step((950.0, 800.0), ORIGIN, SIZE), (3, 3)); // diagonal
    }

    #[test]
    fn further_out_is_faster_up_to_a_cap() {
        let slow = autoscroll_step((400.0, 760.0), ORIGIN, SIZE).0;
        let fast = autoscroll_step((400.0, 850.0), ORIGIN, SIZE).0;
        assert!(fast > slow, "{fast} should exceed {slow}");
        assert_eq!(autoscroll_step((400.0, 10_000.0), ORIGIN, SIZE).0, 20);
        assert_eq!(autoscroll_step((10_000.0, 400.0), ORIGIN, SIZE).1, 5);
        // Outside the window entirely (negative coordinates) still works.
        assert_eq!(autoscroll_step((400.0, -10_000.0), ORIGIN, SIZE).0, -20);
    }

    #[test]
    fn step_for_and_overshoot_match_visigrid() {
        assert_eq!(autoscroll_overshoot(400.0, 100.0, 300.0), 0.0);
        assert_eq!(autoscroll_overshoot(99.0, 100.0, 300.0), -1.0);
        assert_eq!(autoscroll_overshoot(401.0, 100.0, 300.0), 1.0);
        assert_eq!(autoscroll_step_for(0.0, 20), 0);
        assert_eq!(autoscroll_step_for(24.0, 20), 2);
        assert_eq!(autoscroll_step_for(-24.0, 20), -2);
    }
}
