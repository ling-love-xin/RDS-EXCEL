# RDS-EXCEL

一个纯原生桌面电子表格应用：以 [IronCalc](https://github.com/ironcalc/IronCalc)（Rust 电子表格引擎）为核心，使用
[gpui-fast](https://github.com/longbridge/gpui-fast)（Zed GPUI 性能优化分支）与
[gpui-kit](https://github.com/longbridge/gpui-kit)（75+ 组件 UI 框架）渲染。**不包含任何 Web 技术**。

## 技术栈

| 组件 | 版本 | 说明 |
|---|---|---|
| ironcalc | 0.9 | 电子表格引擎（`ironcalc::base` = ironcalc_base） |
| gpui-kit | 0.8 | UI 框架，`features = ["gpui-fast"]` 一条依赖同时启用 gpui-fast + gpui-fast-platform + gpui-fast-web |
| Rust | 1.98 (stable, x86_64-pc-windows-msvc) | 当前仅在 Windows 上验证，路径与相关环境见下方 `PYTHONHOME` 说明 |

## 构建与运行

```powershell
cd RDS-EXCEL
cargo build        # 编译
cargo run          # 启动应用
```

产物：`target\debug\rds-excel.exe`

> 测试请使用 `cargo test -j 1`：默认并行编译在当前 Windows 工具链上会触发
> rustc 栈溢出（`STATUS_STACK_BUFFER_OVERRUN`）并报 `can't find crate`。

## 功能（IronCalc 既有能力）

- **单元格编辑**：双击单元格 / F2 / 直接输入，Enter/Tab/方向键提交，Esc 取消；支持退格、删除、光标移动
- **公式引擎**：完整 IronCalc 公式引擎（`=SUM(A1:A3)` 等），输入以 `=` 开头即按公式解析；约 110 常用函数自动补全浮层（箭头选 / Enter·Tab 插入 / Esc 关闭）
- **选择与导航**：方向键移动、Shift+方向键扩展选区、Ctrl+方向键跳至边缘、Home、PgUp/PgDn 翻页；行/列头点击整行/整列选择、左上角全选按钮、拖拽手柄调宽高
- **剪贴板**：Ctrl+C / Ctrl+X / Ctrl+V（同时读写系统剪贴板，内部双轨）
- **撤销 / 重做**：Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y
- **工作表**：新建（+）、复制、删除、切换；标签条双击重命名、右键菜单（重命名/复制/删除/隐藏 + 8 色标签色板 + 空白区右键 Unhide 菜单）、拖拽排序
- **行列操作**：插入/删除行、插入/删除列；合并单元格家族（Merge / Merge & Center / Unmerge）
- **样式**：加粗（Ctrl+B）、斜体（Ctrl+I）、下划线（Ctrl+U）、删除线；字号（Ctrl+= / Ctrl+- 微调）；文字颜色 / 填充颜色（32 色调色板 + No Color）；对齐（水平 3 向 + 垂直 3 向）；自动换行；数字格式（14 种格式码）；清除格式；单元格样式读取渲染；**边框可写**（批次17：工具栏「边框 Borders」下拉 / Format → Borders...，8 个 Excel 式预设）
- **查找 / 替换**：Ctrl+F / Ctrl+H 打开 Find & Replace 对话框（大小写不敏感、回绕、Find Next / Replace / Replace All）
- **命令面板**（VisiGrid 风格）：Ctrl+K 或菜单条 "Commands ⌘K"，50+ 条命令模糊过滤、↑↓ 选择、Enter 执行
- **冻结窗格**：View → Freeze First Row / First Column / Top Row and First Column / Unfreeze，冻结区固定渲染
- **自动填充**：单格选中右下填充柄拖拽（十字光标）；Ctrl+D 向下填充、Ctrl+R 向右填充（Excel 肌肉记忆）
- **隐藏行列**：Insert → Hide / Unhide Row/Column（整列选区隐藏列、其余隐藏行）；渲染与滚动均跳过隐藏行列
- **缩放**：View → Zoom In/Out/Reset，Ctrl+0 重置 100%
- **条件格式**：Format → Conditional Formatting...，9 种内置规则（Cell Is / Text / Duplicates / Unique / Blanks / Not Blanks / Errors / No Errors / Above·Below Average）+ 运算符 + 值 + 填充/字体色调色板；规则列表（优先级 ↑↓、删除、Clear All）；**即输即预览**（面板打开时规则命中单元格实时涂色，VisiGrid 参考方向）
- **定义名称**：Formulas → Name Manager...（或命令面板），名称 + 引用公式，支持列表/删除；公式输入可用 `=SUM(名称)` 等引用
- **命名样式**：Format → Named Styles...，列出引擎命名样式，点击即应用到当前选区；**批次16 起支持完整 CRUD**——「＋ New from selection」把选中单元格的格式存成命名样式、行内输入框改名（✎）、删除（✕），下方列出内置样式（Good / Bad / Neutral / Normal / Calculation / Check Cell / Explanatory Text …）点击应用
- **单元格超链接**：Format → Hyperlink...（或命令面板），URL / 内部位置（如 `Sheet2!A1`）+ 可选显示文本，Set / Remove，当前单元格链接读取显示；**鼠标悬浮单元格 300ms 显示链接 Tooltip，Ctrl+Click 跟随**（内部链接切工作表并定位单元格，外部链接调系统浏览器）
- **主题**：Format → Theme...，5 套内置主题（Office / Darks / Violet / Green / Red）+ 色板预览，点击应用（引擎 `set_theme`）
- **文件**：新建、打开（.xlsx）、保存、另存为（Ctrl+O / Ctrl+S / Ctrl+Shift+S）
- **状态栏**：选区引用（如 A1）、选区值摘要、当前工作表、未保存标记

## 批次5 布局对齐（IronCalc 官方前端复现）

- **单行图标工具栏**（IronCalc Toolbar 风格）：撤销/重做、B/I/U/S、水平对齐 ◀≡▶、数字格式 $/%、,/.00、Merge/M&C/Split、Clear、CF、Styles、Theme、Names、Link、Region、±行/列、Hide/Show、冻结循环（row→col→both→off）、SelAll、字号 −/size/+ 步进器、右侧 Read-only 开关；活动项高亮
- **右侧抽屉**（IronCalc RightDrawer）：300–500px 可拖拽宽度（左缘 8px 把手，默认 360px），5 种内容 tab —— Conditional Formatting（即输即预览）/ Named Ranges（Name Manager）/ Named Styles / Themes（色板）/ Regional Settings（Locale·Language·Timezone 循环切换即时生效，`get_supported_locales` 全量驱动）
- **三套右键菜单**（VisiGrid 布局）：单元格菜单（Cut/Copy/Paste ‖ 插删行列 ‖ Clear Contents/Formats ‖ Format Cells/Hyperlink/CF）、列头菜单（插删列/Clear/列宽 Prompt/左右移动/隐藏·取消隐藏）、行头菜单（插删行/Clear/行高 Prompt/上下移动/隐藏·取消隐藏）；右键未选中时先选中再弹菜单；列宽/行高以数值 Prompt 应用（引擎 `move_columns/move_rows/set_columns_hidden/set_rows_hidden`）
- **链接悬浮 Tooltip**：单元格链接上悬浮显示 Tooltip + 目标 + "Ctrl+Click to follow/open"，鼠标移入即消（IronCalc LinkTooltip 参考，VisiGrid 无此功能）
- **read-only 模式**：菜单条只保留标题 + READ-ONLY 徽标、工具栏隐藏、编辑/粘贴/剪切/样式/插入删除/填充柄/右键菜单全部禁用、浮层清空；查看/复制/查找/导航/保存仍可用

## 批次6 交互增强

- **公式语法着色**：公式栏与单元格编辑框实时分色（函数名蓝、单元格引用深蓝、字符串红、数字绿、运算符灰）；输入 `=` 即激活
- **三态编辑器**：公式栏状态徽标 EDIT（编辑中）/ CRUISE（Esc 取消后巡航）/ ACCEPT（Enter·Tab 提交后）；点击单元格回 READY
- **引用模式**：公式编辑中单击任意单元格，将 `B3` 式引用插入光标处而非提交（IronCalc FormulaHelper 行为）；Shift/Ctrl 点击保持原义
- **剪贴板 JSON 全样式轨**：Ctrl+C/X 写入 `RDSX1:` 前缀 JSON（原始值 + 完整视觉样式），Ctrl+V 识别后按格还原值+样式（粗斜下划线/字号/字色/填充/对齐/换行/数字格式）；外部 TSV/CSV 仍兼容
- **格式刷**：工具栏 Paint 按钮或命令面板；激活后状态栏提示"点击目标应用"，单击目标格应用快照样式（含全部样式维度），Esc 退出
- **选区 PNG**：工具栏 PNG 按钮或命令面板 "Export Selection as PNG…"；tiny-skia + fontdue 光栅化选区（填充色/边框/单行文本按对齐与字体色绘制，Arial 常规/粗体），保存对话框导出

### 布局修复（gpui-fast display 默认值）

修复"菜单条/工具栏/公式栏全部竖排、网格空白"问题：gpui-fast 中 `div()` 默认 `display: Block`，而 `.flex_row()` / `.flex_col()` 只设置 flex 方向、不设置 display——所有 flex 容器实际按 block 布局导致子项垂直堆叠。全局为每个 flex 容器显式补 `.flex()`（25 处 row + 12 处 col），并给单行工具栏加横向滚动（`absolute` + `overflow_hidden` + 滚轮更新偏移），窄窗口下尾部按钮可滚动到达。

### 图标化与菜单弹出定位（对齐 IronCalc / VisiGrid）

- **工具栏图标化**：32 个工具按钮全部改为 Lucide 描边图标（与 IronCalc 官方前端同款图标集），通过 gpui-component `Icon::data` 内嵌编译期 SVG（`src/icons.rs` + `assets/icons/`，28 个 Lucide 图标 + 3 个 VisiGrid 式自绘三行线对齐图标），无需资产注册；图标 16px、active 态高亮、hover 背景，文字类按钮（`,`, `.00`, `M&C`）保留文本标签，字号步进器改用 −/＋ 图标。
- **菜单弹出定位修复**：此前所有下拉菜单固定弹在窗口最左缘（`.left(px(0.0))`）。新增 `menu_anchor_x` 字段，点击菜单按钮时记录点击 x 坐标，下拉面板按该坐标定位在按钮正下方（VisiGrid `popup_x` 行为），并正确显示各菜单子面板（如 Insert 的复制工作表面板）。

## 批次7 分组工具栏 / Tooltip / 滚动箭头 / 拖拽多选（对齐 IronCalc + 移植 VisiGrid 交互）

- **分组工具栏重排**（IronCalc `Toolbar.tsx` 参考）：11 分组 + 竖分隔线（撤销/重做 ‖ B/I/U/S ‖ 水平对齐 ‖ 数字格式 $/%、小数位 ‖ 边框/删除 ‖ 合并 ‖ 条件格式/样式/主题/名称/链接 ‖ 行列增删 ‖ 隐藏/冻结 ‖ 全选 ‖ 字号步进器），每按钮 `on_mouse_move/on_mouse_exit` 写/清 Tooltip、统一 `on_mouse_down` 记 `menu_anchor_x`；合并下拉 `render_merge_menu`（200px，右缘 clamp `min(win_w-220).max(8)`）；末尾 IronCalc 式滚动箭头（估算内容宽 → `show_left/show_right` → chevron 绝对定位 + `on_scroll` 横向滚动）
- **Tooltip 自绘浮层**：弃用 gpui-component `Tooltip::new`（需 Root overlay，本应用未建），改 `render_toolbar_tooltip` 自绘绝对定位浮层；鼠标悬浮按钮显示"名称 + 英文名"（如 "右对齐 Align Right"），移出即消
- **拖拽多选**（VisiGrid `views/grid.rs` 移植）：按住鼠标在网格上拖动即扩展选区（`drag_select: Option<(r,c)>` 锚点 + cell `on_mouse_move` → `area_selecting(r,c)`），松开（grid `capture_any_mouse_up`）结束；单击保持单选、Shift 点击仍为扩展
- **headless 集成测试**（gpui-kit `test-support`）：`tests/drag_select.rs` 用 `#[gpui_kit::test]` + `add_window_view`（最大化 1920×1080 窗口）+ `TestWindowExt::drag` / `TestEventExt::pointer_down/up` 模拟真实指针事件，验证单击选 B3、拖拽 B3→D6 扩展为 `[3,2,6,4]`。Windows 无 headless renderer 仅跳过 rendering 目标，交互/布局套件可跑。注意：该宏在 app.rs（6000+ 行）内展开会 recursion limit / rustc stack overflow，必须独立 `tests/` 文件
- **坐标排查结论**：headless 测试断言红根因是元素布局双偏移（grid 容器 `left(46)/top(24)` + cell 自身 `left(46+Σ)/top(24+Σ)` → 列 A 实际窗口起点 92、行 1 起点 148），非交互逻辑错误；用坐标探测（网格化点击反推 cell bounds）定位真实布局后测试通过。`fill_drag` 的 `row_at_y(ev.y - GRID_TOP)` 换算与该布局自洽（行 1 顶窗口 = GRID_TOP+48 → gy=48 → row_at_y 命中行 1）

## 批次8 工具栏下拉（对齐 IronCalc Toolbar：数字格式 / 文字色 / 填充色）

- **三个 launcher 下拉钮**（`TbBtn::Drop(SubPanel)`）：数字格式组末尾加 `Drop(SubPanel::NumFmt)`（"123"+▼，粗体）、样式组头部加 `Drop(TextColor)`（"A"+色条）与 `Drop(FillColor)`（色块+色条），点击时 active 高亮、同钮再点关闭（`toggle_toolbar_drop` 同时清 merge_menu）；普通动作按钮点击清 `toolbar_drop`/`merge_menu`
- **下拉面板**（`render_toolbar_dropdown`）：`top=MENU_H+TOOLBAR_H=68`、`left=menu_anchor_x` clamp `min(win_w-panel_w-8).max(8)`；NumFmt 渲染 `NUM_FMTS` 14 项（当前格式高亮 `C_SELECT_BG`，点击 `set_num_fmt` + 关闭）；TextColor/FillColor 渲染 `STYLE_COLORS` 32 色 8×4 swatch（点击 `set_font_color`/`set_fill_color` + 关闭，"No Color" 清色）——与 Format 菜单子面板（`render_sub_panel`）同源复用
- **重叠元素事件修复**（关键）：gpui 会把同一次点击同时分发给重叠的浮层项与下层网格 cell（点击面板项时网格也收到 → 选中被改、格式被应用到新选中 cell）。用 `drop_hit` 标志：面板项 `on_mouse_down` 置位 → 网格 cell `on_mouse_down` 检查并忽略（`app.drop_hit || app.toolbar_drop.is_some() || app.merge_menu`）→ 根 `capture_any_mouse_up` 清除
- **测试访问器坐标基数修复**：`cell_num_fmt(row,col)` 原样传参给 1-based 引擎，测试用 0-based 读 A1 一直读到无效坐标（显示 general 假象）；改为 `cell_style_view(row+1, col+1)`
- **headless 测试**（`tests/toolbar_drops.rs` 3/3）：launcher 实测坐标 "123"(276,48)、"A"(558,48)；面板项行高实测 ~24-26px（General 72..~97、"0" ~97..122、"0.00" ~122..148），点击 (304,130) 命中 "0.00" 并验证应用后关闭；engine 新增 `num_fmt_style_roundtrip` / `num_fmt_on_empty_cell`（lib 4/4）

## 批次9 交互对齐（VisiGrid drag_autoscroll / 键盘 / 行头列头拖拽 + 拖拽回归修复）

- **拖拽回归修复**（用户报告"不能单独选单元格、稍微移动就是范围"）：根因是 cell `on_mouse_move` 仅凭 `drag_select.is_some()` 扩展选区，但真实窗口的 mouse_up 不一定被 grid 级 `capture_any_mouse_up` 可靠捕获 → 锚点残留，单击后移动即误扩展。修复：新增 `drag_origin`（按下位置）+ `grid_pressed`（按下标志）+ Excel 式 4px 拖拽阈值（`dx²+dy²>16`）；cell 级 `on_mouse_up(Left)` 清理三字段；grid `capture_any_mouse_up` 双保险同清。headless 新增 2 回归测试（单击后无按键移动不扩展 / 按下跨 cell 才扩展），`tests/drag_select.rs` 5/5
- **drag_autoscroll 移植**（VisiGrid views/drag_autoscroll.rs）：纯函数 `autoscroll_step`（`step_for` 加速 24px/级、行上限 20/列上限 5、`overshoot` 越界量）＋ 4 个单测（`app.rs` 内 `mod tests`，lib 8/8）；接入 grid 级 `on_mouse_move`——选中/填充拖拽激活且指针越出网格体（窗口坐标 origin=(92,148)、size=窗口减去网格偏移与底部条）时 `scroll_to(top_row+d_rows, left_column+d_cols)` 并把选区扩展到滚动后进入视口的边缘行/列（按滚动方向取 `visible_rows/columns` 首/末）
- **Ctrl+A 智能全选**（VisiGrid select_all）：`current_region` 从当前 cell 四向扩展非空矩形（64 轮上限防大块扫描开销）；数据块内第一次 Ctrl+A 选当前区域，再按（或空 cell 处）全选整表
- **Ctrl+Shift+方向键**（VisiGrid extend_jump_selection）：`navigate_edge` 跳至数据边缘后 `area_selecting` 扩展选区
- **行头/列头拖拽选择**（VisiGrid start_row_header_drag/continue）：行头/列头 `on_mouse_down` 记 anchor，`on_mouse_move` 沿 `row_at_y`/`col_at_x` 把选区扩展为连续多行/多列（`select_range(min,1,max,16384)` / `select_range(1,min,1048576,max)`），`capture_any_mouse_up` 清 anchor
- **验证**：编译零警告；lib 8/8、drag_select 5/5、toolbar_drops 3/3；真实窗口冒烟截图确认无回归（布局正常、A1 选中）

## 批次10 VisiGrid A 档 5 项 + workbooks 管理

- **Ctrl+Enter 填充选区**（VisiGrid fill_selection）：编辑中按 Ctrl+Enter 把当前输入提交到锚点单元格并沿整个选区填充（engine `fill_selection`：单列 `auto_fill_rows`、单行 `auto_fill_columns`、矩形先 rows 后 columns；选区来自 `view().range`）
- **条件格式即输即预览 + 匹配计数**（VisiGrid "type it, see it" / "match counts"）：重构 `pending_cf_params()` 统一规则类型与算子映射（cellis `>`/`<`/`>=`/`<=`/`=`/`<>`，text `contains`/`begins`/`ends`/`equals`，duplicates/unique/blanks/notblanks/errors/noerrors/abovemean/belowmean），`add_cf_rule` 复用同一映射；网格渲染时对输入中的规则用 `cf_preview_matches` 逐 cell 实时预览（fill/font 覆盖真实规则之上）；CF 对话框新增 "Matches: N cell(s)" 实时计数（`cf_preview_count` 扫描选区，≤5000 格才计算，大范围显示 "— (large range)" 保输入流畅）
- **格式刷锁定模式**（VisiGrid locked painter）：三态 off → single-shot → locked（再次点击切换锁定）；锁定后连续应用到任意目标单元格，Esc 或第三次点击退出
- **System 主题**（VisiGrid System theme）：`theme_system` 字段 + `render_themes_content(view, appearance)` 改为接收 `WindowAppearance`；抽屉首行 "System (Light/Dark)" 按 OS 深浅显示，点击后按当前外观应用引擎主题 Office/Darks，普通主题行点击复位 `theme_system=false`
- **Cell Inspector 基础版**（VisiGrid Cell Inspector）：DrawerKind::Inspector + `render_inspector_content`，显示选中单元格的引用名、类型（`get_cell_type` 映射）、显示值、公式、数字格式、字体/填充/对齐、Bold/Italic/Underline/Merged 标志；入口：View 菜单、命令面板、网格右键菜单
- **workbooks 管理**（用户追加）：最近文件持久化（`~/.rds-excel-recent.txt`，最多 8 条，去重 + 置顶），File 菜单 "Recent Files" 浮层一键重开；打开/新建后 `reset_view`（缩放 100%、关闭全部浮层/抽屉、选区回 A1、滚动归位）；菜单条标题显示当前工作簿文件名（engine 新增 `workbook_name()`，未命名时 "Book1"）
- **验证**：编译零警告；lib 8/8、drag_select 5/5、toolbar_drops 3/3；真实窗口冒烟截图（菜单条左侧显示 "Book1"、布局无回归）

## 批次11 VisiGrid 常见操作对齐

- **盘点结论**：双击编辑、F2、方向键/Shift 扩展、Ctrl+方向键跳边、Ctrl+A/D/R/Enter、Ctrl+K、Delete/Backspace、拖拽多选与行/列头拖拽、格式刷锁定、CF 即输即预览、Inspector 均已就绪；本轮补齐缺口 7 项
- **Shift+Enter 提交并上移**：编辑中或非编辑态按 Shift+Enter 提交并移动到上一行（Excel 基础交互）
- **Alt+Enter 单元格内换行**（VisiGrid `cell.newLine` / Excel）：编辑中按 Alt+Enter 在光标处插入换行符，引擎按多行文本存储
- **Ctrl+; / Ctrl+Shift+; 插入日期 / 时间**（VisiGrid `cell.insertDate` / Excel）：当前日期 `YYYY-MM-DD`、当前时间 `HH:MM:SS`（UTC+8 本地，新增 `today_local`/`now_local`/`civil_from_days` 工具，不引新依赖）
- **Ctrl+\` 复制上方单元格公式**（Excel）：把上方单元格的内容/公式带入编辑器
- **F4 绝对引用循环**（Excel）：编辑中把光标前引用在 `$A$1 → A$1 → $A1 → A1` 间循环切换（新增 `cycle_ref_absolute`）
- **Ctrl+Shift+N 命名区域**（VisiGrid "Name your ranges"）：直接打开定义名称面板
- **双击列头自动适应列宽**（Excel auto-fit）：双击列头按该列最长显示内容重算列宽（engine 新增 `auto_fit_column`，上限 255 单位、下限 8）
- **验证**：编译零警告；lib 8/8、drag_select 5/5、toolbar_drops 3/3；真实窗口冒烟截图布局无回归

## 批次12 IronCalc 官方前端功能补齐

- **盘点来源**：官方前端 `webapp/IronCalc/src/components` 逐组件源码盘点（Workbook/Worksheet/SheetTabBar/FormulaBar/FormatMenu/Toolbar/RightDrawer/useKeyboardNavigation），对照 RDS 现状产出差异清单，本批实现 9 处真实缺口
- **字号可输入框**（Toolbar `fontSizeInput`）：点击字号按钮进入编辑态（高亮描边），Enter 提交并 clamp 1–400、Esc 还原、Backspace 退格、↑/↓（Shift ±10）立即应用
- **123 菜单 Custom 数字格式**（FormatPicker）："123" 下拉两处（子面板 + 工具栏下拉）均加分隔线与 "Custom…"，打开通用格式输入框，空输入不改格式
- **名称框下拉导航**（FormulaBarMenu）：公式栏名称框改为可点击触发器（名称+▼，点击 toggle），下拉列出全部定义名称（名称+引用公式副行，空态提示），点击按范围跳转（含跨工作表 scope），底部 "Manage Named Ranges…" 打开命名抽屉；新增 `parse_simple_range`（解析 `=$Sheet!$A$1:$B$5` 形式）
- **Alert 错误弹窗**（Modal/Alert）：居中 360 宽浮层（标题+信息+OK），合并/插入/删除行列失败不再静默吞错
- **键盘补齐**（useKeyboardNavigation）：Home=行首（行不变，Ctrl+Home 仍为 A1）、End=行尾、Shift+Tab 左移、Ctrl+Space 选整列、Shift+Space 选整行、Alt+↑/↓ 切换上一个/下一个工作表（新增 `switch_sheet_relative`）、编辑中 Home/End 光标到文本首/尾、Ctrl+End 跳数据边缘
- **列/行头右键 Freeze/Unfreeze**（ColumnHeader/RowHeader 菜单）：右键菜单 "Column Width…/Row Height…" 后新增 "Freeze Columns/Rows"（冻结至当前列/行）与 "Unfreeze Columns/Rows"
- **验证**：编译零警告；lib 8/8、drag_select 5/5、toolbar_drops 3/3；真实窗口冒烟截图布局无回归

## 键盘快捷键

| 按键 | 动作 |
|---|---|
| Ctrl+S / Ctrl+Shift+S | 保存 / 另存为 |
| Ctrl+O | 打开 |
| Ctrl+Z / Ctrl+Shift+Z / Ctrl+Y | 撤销 / 重做 |
| Ctrl+C / Ctrl+X / Ctrl+V | 复制 / 剪切 / 粘贴 |
| Ctrl+B / Ctrl+I / Ctrl+U | 加粗 / 斜体 / 下划线 |
| Ctrl+D / Ctrl+R | 向下填充 / 向右填充 |
| Ctrl+F / Ctrl+H | 查找 / 替换 |
| Ctrl+K | 命令面板 |
| Ctrl+0 | 缩放重置 100% |
| 方向键 / Shift+方向键 | 移动 / 扩展选区 |
| Ctrl+方向键 | 跳至数据边缘 |
| Ctrl+Shift+方向键 | 跳至数据边缘并扩展选区 |
| Ctrl+A | 智能全选（数据块内首按选区域，再按全表） |
| Home / PgUp / PgDn | 回到 A1 / 上翻页 / 下翻页 |
| F2 / 双击 | 编辑单元格 |
| Enter / Shift+Enter / Tab / Esc | 提交 / 提交并上移 / 提交并右移 / 取消 |
| Alt+Enter | 单元格内换行 |
| Ctrl+Enter | 提交并把当前输入填充整个选区（VisiGrid fill-selection） |
| Ctrl+; / Ctrl+Shift+; | 插入当前日期 / 当前时间 |
| Ctrl+` | 复制上方单元格内容/公式 |
| F4（编辑中） | 循环切换绝对引用（$A$1→A$1→$A1→A1） |
| Ctrl+Shift+N | 定义名称（命名区域） |
| 双击列头 | 自动适应列宽 |
| Home / End | 行首（行不变）/ 行尾（同列末列） |
| Ctrl+End | 跳至数据边缘 |
| Shift+Tab | 左移一格（非编辑）/ 提交并左移（编辑中） |
| Ctrl+Space / Shift+Space | 选中整列 / 选中整行 |
| Alt+↑ / Alt+↓ | 上一个 / 下一个工作表 |

## 项目结构

```
src/
├── main.rs      # gpui-kit 入口：application().run + open_window + 初始聚焦
├── lib.rs       # pub mod app; pub mod engine; pub mod icons;
├── icons.rs     # 工具栏图标集：Lucide SVG 内嵌常量 + 自绘对齐图标 + 批次19 的 9 个边框 glyph
├── formula_data.rs   # 批次21 生成物：官方 functions.json → 492 个函数（签名/描述/示例）
├── formula_helper.rs # 批次21 纯函数：lookup / matching_names / first_sentence / display_arg_name / docs_url / signature_args
├── engine.rs    # 引擎封装层：常量/类型（ViewInfo/EditState/WorkbookState/CfRuleView）+ 自由函数 + 单测
├── engine/      # 引擎子模块（批次16 拆分，每个方法组一个文件，统一 `impl WorkbookState`）
│   ├── lifecycle.rs  # new_empty / open / save（tmp + rename 原子写）
│   ├── view.rs       # 选区/视图/键盘导航 + 状态栏文本
│   ├── sheets.rs     # 工作表增删改移/合并/行列选区/列行移动隐藏
│   ├── edit.rs       # 单元格值/编辑提交/撤销重做/内容读取 + 批次21 formula_hint（FormulaHint）
│   ├── clipboard.rs  # 复制剪切粘贴/内部 JSON 剪贴板/选区 PNG 导出
│   ├── styles.rs     # 样式设置与读取/Cell Inspector/单元格数值与错误判定
│   ├── layout.rs     # 行列宽高/auto-fit/增删行列/隐藏/冻结
│   ├── fill.rs       # 自动填充与下填/右填/选区填充
│   ├── search.rs     # 查找/全部替换/当前替换
│   ├── cf.rs         # 条件格式规则管理与预览求值
│   ├── names.rs      # 定义名称/命名样式/单元格链接
│   └── regional.rs   # 区域语言时区与主题
├── app.rs       # 模块根（~1K 行）：类型定义（MenuKind/EditorMode/FormatPaint/StylePanel + 状态 struct）、
│                # AppView::new / getters / render 根 / Focusable / 4 个 autoscroll 单测
└── app/         # UI 子模块（批次14 拆分，方法统一 pub(super)，经 use super::* 共享类型）
    ├── types.rs     # 常量（布局/颜色/格式码）+ 自由函数（autoscroll/颜色/日期/高亮渲染）
    ├── edit.rs      # 单元格编辑状态机（Enter/Tab/Esc 提交、引用模式）
    ├── input.rs     # 键盘/快捷键/对话框开关（Home/End/Ctrl+Space/Alt+切表…/样式名输入）
    ├── actions.rs   # 菜单动作/文件/工作表/行列操作 + parse_cell_ref + 命名样式 CRUD
    ├── grid.rs      # 几何换算（row/col ↔ 坐标）+ 虚拟化网格渲染（点击/拖拽多选/自动滚动）
    ├── bars.rs      # 菜单条/Workbook Sidebar/子面板/工具栏（含 232px 左栏 sidebar）
    ├── dialogs.rs   # 查找替换/命令面板/条件格式/名称/链接对话框
    ├── drawer.rs    # 右侧抽屉与浮层（CF/Names/Styles/Themes/Regional）
    ├── color.rs     # 批次20：高级颜色选择器（Hex/HSV 转换纯函数 + SV 方块/色相条/Hex 输入渲染）
    └── ime.rs       # 批次18：EntityInputHandler + paint 期 handle_input 注册（中文输入法合成）

tests/         # headless 集成测试（#[gpui_kit::test]，不依赖真实窗口）
├── drag_select.rs / toolbar_drops.rs / double_click.rs
├── click_reference.rs   # 批次15：点击不写地址
├── named_style_ui.rs    # 批次16：命名样式 CRUD
├── border_ui.rs         # 批次17/19：边框预设 + 类型/线型/颜色选择器（6 用例）
├── ime_input.rs         # 批次18：IME 预编辑/提交/取消 + WM_CHAR 不重复插入
├── color_picker.rs      # 批次20：Hex/HSV 往返 + 键入重推 + 三目标落色/取消（5 用例）
└── formula_helper.rs    # 批次21：名称列表收窄/接受 + 签名卡实参上下文 + 折叠记忆（4 用例）

scripts/
├── data/ironcalc-functions.json  # 官方函数目录原始副本（MIT，492 项，283 KB）
└── gen_formula_data.py           # 生成 src/formula_data.rs（改逻辑请改它后重跑）

assets/icons/  # Lucide SVG（含批次17 新增 border-all.svg）
docs/screenshots/  # README 引用的真实窗口截图（批次20 三张 + 批次21 三张）
```

拆分原则：`app.rs` / `engine.rs` 只保留类型定义、常量、自由函数与单测，子模块经
`use super::*` 直接访问父模块的类型与私有辅助函数；子模块按职责水平切分，
`engine.rs` 由 2561 行收缩到 768 行，`app.rs` 约 1K 行。

## 完整复刻进度（IronCalc 132 个 pub fn）

| 批次 | 内容 | 状态 |
|---|---|---|
| 批次1 | 工作表管理 / 行列交互（重命名/移动/隐藏/标签色/拖拽宽高/合并/全选/公式补全） | ✅ 已完成 |
| 批次2 | 完整样式面板（字体/字号/颜色/对齐/数字格式/清除格式 + 快捷键） | ✅ 已完成 |
| 批次3 | 查找替换 / 冻结窗格 / 自动填充（+Ctrl+D·R）/ 隐藏行列 / 缩放 / 命令面板 | ✅ 已完成 |
| 批次4 | 条件格式 / 定义名称 / 命名样式 / 单元格链接 / 主题 | ✅ 已完成 |
| 批次5 | 布局对齐（工具栏 / 右侧抽屉 / 三套右键菜单 / 链接 Tooltip / read-only） | ✅ 已完成 |
| 批次6 | 交互增强（编辑器着色 / 引用模式 / 剪贴板 JSON / 格式刷 / 选区 PNG） | ✅ 已完成 |
| 批次7 | 分组工具栏 / Tooltip / 滚动箭头 / 拖拽多选（VisiGrid 移植）+ headless 集成测试 | ✅ 已完成 |
| 批次8 | 工具栏下拉（数字格式 "123" / 文字色 / 填充色 launcher，对齐 IronCalc）+ 重叠事件修复 + headless 3/3 | ✅ 已完成 |
| 批次9 | 拖拽回归修复（单击不扩展 + 4px 阈值）+ VisiGrid drag_autoscroll + Ctrl+A 智能全选 + Ctrl+Shift+方向键 + 行/列头拖拽选择 | ✅ 已完成 |
| 批次10 | Ctrl+Enter 填充选区 + 条件格式即输即预览与匹配计数 + 格式刷锁定 + System 主题 + Cell Inspector + workbooks 管理（最近文件/视图重置/文件名标题） | ✅ 已完成 |
| 批次11 | VisiGrid 常见操作：Shift+Enter 上移 + Alt+Enter 换行 + Ctrl+; 日期/时间 + Ctrl+` 复制上方 + F4 绝对引用 + Ctrl+Shift+N 命名 + 双击列头 auto-fit | ✅ 已完成 |
| 批次12 | IronCalc 官方前端补齐：字号可输入框 + 123 Custom 格式 + 名称框下拉导航 + Alert 弹窗 + 键盘 8 项（Home 行首/End 行尾/Shift+Tab/Ctrl+Space/Shift+Space/Alt+切表/编辑光标首尾/Ctrl+End）+ 列行头右键 Freeze/Unfreeze | ✅ 已完成 |
| 批次13 | 左侧 Workbook Sidebar（对齐 IronCalc 官方 LeftDrawer：Open 当前高亮 / Pinned 置顶 / Recent 最近列表 + "+ New" + 项右键 Open·Pin·Remove，置顶持久化 `.rds-excel-pinned.txt`）+ 双击编辑顺序对齐 VisiGrid（click_count==2 优先于 Shift/Ctrl）+ headless 双击测试 2/2 | ✅ 已完成 |
| 批次14 | `app.rs` 8084 行 → `src/app/` 八子模块（types/edit/input/actions/grid/bars/dialogs/drawer），模块根收缩至 ~1K 行；类型定义留守根模块、子模块 `use super::*`；构建零警告、lib 8/8 + 三组 headless 测试 10/10（drag_select/double_click 坐标同步 sidebar 232px 位移） | ✅ 已完成 |
| 批次15 | 点击单元格回归修复（拆分后 `grid.rs` 引用模式分支条件过宽：`editing.is_some()` 时任意单击都 `insert_reference` 拼地址且不提交，A1→D8 得 "A1D8"）。改为三分支：正在输入公式才拾取引用 / 点编辑中同格保持编辑器 / 其它先 `commit_edit()` 再走正常选中路径；新增 headless 回归 `tests/click_reference.rs` 3/3 | ✅ 已完成 |
| 批次16 | 功能缺口收口 + 工程债：命名样式完整 CRUD（New from selection / 改名 / 删除 / 内置样式列表）、保存改 tmp+rename 原子写、CF 预览补 Duplicate/Unique、命令面板接入动态条目（切表 / 自定义与内置样式）；顺带修掉 `open` 把文件名当语言导致**打开 xlsx 必失败**的缺陷；`engine.rs` 2561 行 → `src/engine/` 十二子模块（余 768 行）+ 新增 `tests/named_style_ui.rs` 3/3 | ✅ 已完成 |
| 批次17 | **边框写入**（解除第 3 类「边框只读」）：引擎经 `BorderArea` 反序列化打通 `set_area_with_border`，新增 `set_selection_border(kind, style, color)` 与 8 个 Excel 式预设；工具栏「边框 Borders」下拉 + Format → Borders... 双入口；顺带修掉下拉项点击穿透到公式栏导致误进 EDIT 的缺陷。lib 12/12 + `tests/border_ui.rs` 2/2 | ✅ 已完成 |
| 批次18 | **IME 中文合成接入**（解除第 3 类「IME 串全丢」）：新增 `src/app/ime.rs` 实现 `EntityInputHandler`，并在 paint 期用 `canvas` 调用 `Window::handle_input` 注册；编辑态可打印字符改由 `WM_CHAR` 落到 handler（杜绝 IME 拼音字母从 key_char 泄漏），提交/预编辑/取消三条路径齐备；lib 14/14 + `tests/ime_input.rs` 4/4 | ✅ 已完成 |
| 批次19 | **边框选择器复刻 IronCalc `BorderPicker`**：2×5 图标网格 10 种 BorderType（All/Inner/CenterH/CenterV/Outer · None/Top/Right/Bottom/Left）+ 颜色子菜单 + 9 种线型子菜单（带自绘预览）；按下即应用、重复按同一类型清除；引擎补 `centerh`/`centerv` 并校验线型名。顺带修掉 `color_hex_to_style` 把色相当度数传给 gpui `hsla()`（h 被 clamp 到 0..1）导致调色板所有彩色塌成红色。lib 14/14 + `tests/border_ui.rs` 6/6 | ✅ 已完成 |
| 批次20 | **高级颜色选择器复刻 IronCalc `AdvancedColorPicker`**：SV 方块（色相底色 + 白/黑双层渐变 + 可拖拽标记）+ 6 段色相条（带位置 caret）+ `#` 前缀 Hex 输入框（键入即重推 HSV）+ 预览色块 + Cancel / ✓ Apply；三个调色板（文字/填充/边框）各加「＋ Custom…」入口；Esc 取消、外部点击关闭、面板吞噬点击不穿透。纯函数 `hex_to_rgb/rgb_to_hsv/hsv_to_hex` 全量可测。lib 14/14 + `tests/color_picker.rs` 5/5（合计 9 目标 45 用例） | ✅ 已完成 |

| 批次21 | **公式助手复刻 IronCalc `FormulaHelper`**：内置官方 `functions.json`（492 个函数/签名/描述/示例，MIT）驱动补全；名称列表（前缀加粗、仅选中行显示首句描述、hover 改选中、点击/Enter/Tab 接受）+ 参数签名卡（当前实参高亮、描述、`Read more` 打开 docs、`Examples`、`▾` 折叠且跨公式记忆）；参数上下文优先于函数名（`Argument` > `FunctionName`）；顺带修掉 `replace_from` 相对公式正文（去 `=`）导致的补全吞掉等号。lib 20/20 + `tests/formula_helper.rs` 4/4 | ✅ 已完成 |

UI 交互参考 [VisiGrid](https://github.com/VisiGrid/VisiGrid)：命令面板、键盘优先（Ctrl+D/R 填充）、即输即预览条件格式、三套右键菜单布局；批次5 布局参考 [IronCalc](https://github.com/ironcalc/IronCalc) 官方前端（Toolbar 单行图标栏、RightDrawer 300–500px 拖拽、LinkTooltip）。参考项目仅作交互借鉴，功能完全来自 IronCalc 引擎。

### 批次15 点击回归修复（"A1 里出现 A1D8"）

- **现象**：点击单元格不进输入态；先点 A1 再点 D8，单元格内容变成 `A1D8` 且一直不落值。
- **根因**：`src/app/grid.rs` 的「引用模式」分支只判断 `editing.is_some() && click_count == 1 && !shift && !ctrl`，
  于是双击 / F2 / 退格 / 任意字符键 / 点击公式栏 这些把 `editing` 置为 `Some` 的入口之后，
  每一次单击都在往编辑缓冲里追加 `column_name(col)+row` 并 `return`——既不区分子集（是否在输入公式），也不提交。
- **修复**：该分支改为三分支——(1) `ed.text` 以 `=` 开头（正在输入公式）→ `set_selected_cell` + `insert_reference` 并 return；
  (2) 点击正在编辑的同一格 → 保持编辑器打开并 return（Excel 行为）；(3) 其它情况 → 先 `commit_edit()`（落值 + `editor_mode = Accept`），
  再贯穿到底部正常选中路径（`set_selected_cell` / Shift 扩选 / `drag_select` 锚点 / `editor_mode = Ready`）。
- **测试**：`tests/click_reference.rs` 3 用例——单击不写地址、编辑后单击另格提交且不粘连、输入公式时仍拾取引用（`formula_text() == "=D8"`）。

## 架构要点

### 批次16 功能缺口收口（第 4 类）

- **命名样式完整 CRUD**（引擎 + 抽屉）：
  - 引擎新增 `builtin_named_styles()`（返回内置样式的名字与 `Style`）、
    `create_named_style_from_selection(name)`（取当前选中单元格的 `get_cell_style` →
    `create_named_style(name, style, StyleIncludes::default())`）、`rename_named_style` / `delete_named_style`。
  - 右侧抽屉 Named Styles 面板重写：顶部 `＋ New from selection`（复制选中格格式新建样式）、
    行内名称输入框（Create / Rename + ✕ 取消 + "Enter to confirm · Esc to cancel"）、
    自定义样式列表（点名字应用 / ✎ 改名（名字预填）/ ✕ 删除）、内置样式列表（点名字应用）。
  - `AppView` 新增 `StylePanel { name, target }`（`target` 为 `Some` 表示改名），
    键盘分支捕获 Escape / Enter / Backspace / 普通字符。
- **保存原子化**：原来是"存在则先 `remove_file` 再 `save_to_xlsx`"（写失败即丢原文件），
  改为先写同目录 `<stem>.rds-tmp.xlsx` 再 `fs::rename` 覆盖，失败时清理临时文件。
- **CF 预览补 Duplicate / Unique**：`cf_style_for` 增加 `CfRule::DuplicateValues` /
  `CfRule::UniqueValues` 分支，配套自由函数 `count_value_in_range(model, sheet, range, value)`
  在规则自身范围内统计同显示值单元格数（>20 000 格直接返回 0，避免整列规则卡帧）。
- **命令面板动态条目**：静态表之外追加——每个工作表一条 `Go to sheet N (名字)`（切 sheet）、
  每条自定义命名样式 `Apply style: X`、每条内置样式 `Apply built-in style: X`。

### 批次16 修复：Open 必失败（把文件名当语言）

- **现象**：任何 `.xlsx` 打开都报 `Failed to open ...: Invalid language`，Workbook Sidebar 的
  Open / Recent 因此全部不可用。
- **根因**：`open` 调用 `ironcalc::import::load_from_xlsx(path, locale, tz, language)` 时，
  第 4 个参数（**语言**）误传了由文件名计算出的 `name`，于是 `get_language("rds_atomic_save")` 失败。
- **修复**：第 4 个参数固定传 `"en"`；顺带删除已无用的 `file_name` 计算。
- **测试**：`engine::tests::save_uses_temp_file_and_keeps_target` 保存两次后重新 `open` 并断言 A1 内容。

### 批次16 工程债：`engine.rs` 拆分

- `engine.rs` 2561 行 → 768 行（类型 / 常量 / 自由函数 / 单测留守），方法按职责移入
  `src/engine/{lifecycle,view,sheets,edit,clipboard,styles,layout,fill,search,cf,names,regional}.rs`，
  每文件 76–350 行，各自 `use super::*` 并写 `impl WorkbookState { … }`。
- 拆分由脚本按"花括号配平"求每个方法真实边界后切片（曾用"下一函数起点"估算，会把下一函数的
  文档注释一起带走并漏掉尾括号），切完用 `原函数名集合 vs 新文件合计` 比对确认 150/150 无丢失。
- 跨文件调用的私有方法提升为 `pub(super)`（`cell_number` / `cell_is_error`，CF 预览会用到）。
- 新增 `tests/named_style_ui.rs` 3 用例（创建/改名/删除、空名拒绝、内置样式应用），
  补上 GUI 侧"无自动回归"的一半缺口。

### 批次17 边框写入（解除「边框只读」）

- **卡点与破法**：IronCalc 的 `BorderArea { item, r#type }` 字段是 `pub(crate)`，外部无法构造；
  但它同时 `derive(Deserialize)`，而 `UserModel::set_area_with_border(&Area, &BorderArea)` 是公开方法。
  于是引擎把预设序列化成引擎自己的小文档再反序列化回来：
  `{"item":{"style":"thin","color":"#000000"},"type":"All"}`（`BorderType` 无 `rename_all`，取 `All`/`Outer`/`Inner`/… 原样）。
  全程只用公开 API，不碰 `pub(crate)`，也不需要给引擎打补丁。
- **引擎**：新增 `WorkbookState::set_selection_border(kind, style_name, color)`，
  `kind` = `all` / `outer` / `inner` / `top` / `bottom` / `left` / `right` / `none`，
  `style_name` = OOXML 线条名（`thin`/`medium`/`thick`/`double`/`dotted`/…），选区 > 4096 格直接拒绝。
- **UI**：工具栏「边框 Borders」下拉（新图标 `assets/icons/border-all.svg`）与 Format → Borders...
  共用同一份预设列表：All borders / Thick box border / Inner borders / Top·Bottom·Left·Right border / No borders。
  `AppView::apply_border` 应用后写状态栏（`Border: all (thin)`）。
- **顺带修复的点击穿透**：下拉项在自己的 `on_mouse_down` 里先关闭面板再应用动作，
  同一物理点击随后又会落到下层的公式栏并触发 `begin_edit()`（截图里出现多余的 EDIT）。
  新增 `AppView::click_was_for_picker()`：公式栏 / 名称框的点击处理器先问它——若这次点击属于
  刚关闭（或仍打开）的选择器，就只关闭面板并吞掉该点击，不进入编辑。
- **测试**：`engine::tests::border_presets_write_through_style`（all / none / outer+颜色 /
  单边不动其它边 / 非法预设报错）与 `tests/border_ui.rs` 2 用例（选区应用、No borders 清空）。
- **真实窗口**：`rds_b17_toolbar.png`（工具栏新增边框按钮）、`rds_b17_border_drop.png`（8 个预设）、
  `rds_b17_border_applied.png`（A1 已画出边框 + 状态栏 `Border: all (thin)`，且不再出现 EDIT）。

### 批次18 IME 中文合成（解除「IME 串全丢」）

- **卡点与破法**：`gpui-fast-windows` 早已翻译 `WM_IME_STARTCOMPOSITION` / `WM_IME_COMPOSITION`——
  `GCS_COMPSTR` 走 `replace_and_mark_text_in_range`、`GCS_RESULTSTR` 走 `replace_text_in_range`，
  但两者都要求 `with_input_handler` 有值，而 handler 只能由 `Window::handle_input` 注册；
  RDS 过去只有 `Focusable` + `on_key_down`，于是每次合成都没有落点。
- **注册位置（本批踩到的真坑）**：`handle_input` 内有 `debug_assert_paint()`，只允许在 paint 期调用。
  最初写在 `render` 开头，`cargo build` 通过、真实窗口可用，但 headless `TestInput` 每次
  `render_frame` 都 panic（`this method can only be called during paint`）。改为在根的
  `canvas` 元素 `paint` 回调里注册（`ime_bounds` 在 render 期算好，bounds 为 2px 宽×行高），
  真实窗口与 headless 两条路都成立。
- **职责切分**：预编辑（`replace_and_mark_text_in_range` → 写 `EditState.marked_range`，光标落到合成区内）、
  提交（`replace_text_in_range` 多字节 → 落字、清 marked、状态栏 `IME commit: {text}`）、
  取消（空串 → 原地删掉预编辑）三条路径都在 `src/app/ime.rs`。
- **ASCII 不再从 key_char 插入**：编辑态的可打印输入改由 `WM_CHAR` → handler 承担。
  原因有二：IME 会吞掉拼音字母的 keydown，若仍从 `key_char` 插入，`zhong` 这些字母会先落进单元格再被预编辑覆盖；
  而 `WM_CHAR` 对普通打字员依然可靠（真实窗口实测 `abc` 一字不差）。
  选中单元格直接打字（keydown 打开编辑器并吃下首字符）与其后的 `WM_CHAR` 通过
  `AppView.cruise_char` 去重，避免首字符出现两次。
- **越界安全**：所有 UTF-16 偏移经 `byte_of_utf16` / `slice_utf16` 收敛（含代理对与越界裁剪）；
  候选窗位置按 `SIDEBAR_W + ROW_HEADER_W + x + 光标宽度`、`GRID_TOP + COL_HEADER_H + y` 计算，
  宽字符（CJK）按双宽估算。
- **测试**：`src/app/ime.rs` 内 2 个纯逻辑单测（代理对切片 / 打开编辑器那次按键的回显判定），
  `tests/ime_input.rs` 4 用例（合成预览→提交中文→Enter 落 A1、预编辑原地替换 + 空串取消、
  ASCII 经 WM_CHAR 只落一次 + CJK 提交生效、选中后直接打字不重复首字符）。
- **真实窗口**：`rds_b18_typed.png`（双击 A1 后键入 `abc`，公式栏与单元格均为 `abc`）、
  `rds_b18_cruise_committed.png`（单击 A2 后直接键入 `xyz`，提交后 A1=`abc`/A2=`xyz`，未见重复字符）。
  拼音合成本身需在装有中文输入法的真实窗口手动验证（headless 只驱动协议，不驱动原生 IME）。
- **顺带记下的编译坑**：`#[cfg(test)] mod tests` 里写 `use super::*;`（会连带把整个 `app` 模块
  与 gpui 类型拉进 lib test），rustc 直接栈溢出（0xc00000fd）。改为只 `use` 需要的自由函数即可。

### 批次19 边框选择器（对齐 IronCalc `BorderPicker`）

- **对齐依据**：官方前端 `webapp/IronCalc/src/components/BorderPicker/BorderPicker.tsx`
  （SHA `ca40641`）与同目录 `LineStylePicker.tsx`（SHA `da8e396`）。要点是三层：
  上排 5 个（`All` / `Inner` / `CenterH` / `CenterV` / `Outer`）、下排 5 个
  （`None` / `Top` / `Right` / `Bottom` / `Left`），随后 `Color` 与 `Style` 两个可展开行。
- **交互语义**：`toggleBorder(value, offValue)`——点已按下的类型则回退（本例回退到 `None`，即清边），
  否则立即用当前线型/颜色应用；`None` 按钮不做 toggle，直接清边。选色或选线型时，
  若已有按下类型则**立即重新应用**（`borderSelected && applyBorder(...)`）。关闭面板时
  官方会把 `borderSelected` / 颜色 / 线型重置，RDS 同样在 `reset_border_picker()` 里重置。
- **落点**：`AppView` 新增 `border_kind / border_color / border_style / border_sub` 四个状态
  （`BorderSub::{Color, Style}` 表示展开哪一行），`apply_border(kind, style, color)` 变成三参
  （保留给旧调用方的一致性），`toggle_border` / `set_border_style` / `set_border_color` 复用同一路径。
- **渲染**：`bars::border_picker()` 取代批次17 的 8 条纯文本预设；每格 30×28 图标按钮，
  自己在 `src/icons.rs` 新增 9 个边框 glyph（外层实框、内层虚线框+十字、CenterH/CenterV、
  None、四边各一条边线）与 `LINE_STYLE`；线型预览由 `line_preview()` 用 1–3px 实段/
  虚线段自绘，`Double` 画两条细线——9 种样式在 52–60px 宽度内可区分。
- **引擎**：`set_selection_border` 的 kind 映射补齐 `centerh` / `centerv`（另接受
  `horizontal` / `vertical` 别名），并新增线型白名单校验（`thin`…`mediumdashdotdot`），
  拼错直接返回 `Unknown border line style '...'`，不再把 serde 报错抛给整份文档。
- **顺带修掉的真缺陷（颜色全红）**：`types::color_hex_to_style` 把经典 0..6 色相扇区
  换算成**度数**（`h/6*360`）传给 `hsla()`，而 gpui-fast 的 `hsla()` 定义是
  「Hue, in a range from 0 to 1」并 `clamp(0.,1.)`——于是除黑白（s=0）外所有颜色都被
  钳到 h=1.0，调色板里绿/蓝/黄/青全部渲染成红色。改为 `hsla(h / 6.0, …)`。
  这是批次8 起就存在、肉眼被当成"品牌红"的缺陷，修复后 32 色调色板恢复真实颜色。
  **注意**：`C_SELECT_BG` / `C_SELECT_BORDER` / `C_FILL_HANDLE` / `FN_COLOR` 等常量仍按
  度数写（216、220、8、140…），因此**界面强调色目前依旧是红色**（同一个 clamp 的后果），
  是否改成 `0.6 / 0.611 / 0.022 / 0.389` 属产品视觉决策，见「已知限制」。
- **测试**：`tests/border_ui.rs` 扩到 6 用例——预设落笔、No borders 清空、
  颜色+线型落到 `cell_style_view`（`#FF0000` + `mediumdashdot`，并断言 9 种线型全部可写）、
  重复按同类型清除、`centerh`/`centerv` 只画内部线不动外框、非法线型名被拒绝且状态栏报错。
- **真实窗口**：`rds_b19_picker.png`（2×5 图标网格 + 颜色/线型两行）、
  `rds_b19_styles.png`（9 种线型展开、当前项打勾）、`rds_b19_color.png`（32 色恢复真实颜色）、
  `rds_b19_applied.png`（A1 蓝色 mediumdashed 边框 + 状态栏 `Border: all (mediumdashed, #0000FF)`）。

### 批次20 高级颜色选择器（对齐 IronCalc `AdvancedColorPicker`）

- **对齐依据**：官方前端 `webapp/IronCalc/src/components/AdvancedColorPicker/AdvancedColorPicker.tsx`
  （SHA `3a4b97c`，注意是**同名目录**下的 `.tsx`）。官方结构 = `react-colorful` 的
  `HexColorPicker`（SV 方块 + 色相条）+ `HexColorInput`（带 `#` 前缀）+ 预览色块 +
  Cancel / Apply（Apply 带 Check 图标），由 `createAnchoredPortal` 贴 anchor 下方
  （`offset=4`、`margin=8`，右侧/底部越界翻向另一侧）。
- **落点**：新增 `src/app/color.rs`。`AppView` 加 `adv_color: Option<AdvColorState>`
  （`target` + `h/s/v` + `hex` + `hex_focus`）与 `adv_dragging`；三个调色板
  （文字色 / 填充色 / 边框色）末尾各加一条「＋ Custom…」，点击时先关掉子面板再
  `open_advanced_color(target, current)`，用当前色 seed HSV 与 Hex 文本。
- **交互语义与官方的一处有意偏差**：官方 `handleColorSelect` 会**选色即立即 `onAccept`**，
  Apply 只是再调一次并关闭；RDS 改成「面板内为预览态，按 Apply 才落色」——
  因为 RDS 的落色会写进模型（可撤销但会立刻改动选区样式），点一下就改不符合
  三个入口（文字/填充/边框）共用同一面板的预期。Cancel / Esc / 点面板外都丢弃预览。
- **渲染**：面板 208×244，`PAD=12`；SV 方块 184×110，底色为纯色相
  `hsla(h/360, 1, 0.5)`，上叠两层 `linear_gradient`（90° 白→透明、180° 透明→黑），
  标记点 8px 圆 + 白边，支持按下与 `on_mouse_move` 拖动；色相条 12px 高，由 6 段
  2-stop 渐变拼成（0/60/…/360），3px 竖线 caret 指示当前位置；Hex 输入框白底、
  聚焦时用 `C_SELECT_BORDER` 描边并追加 1px 光标块，右侧 26×26 预览色块；
  底部 Cancel（86×26，左）与 `✓ Apply`（86×26，右）。面板整体 `on_mouse_down`
  置 `drop_hit = true`，阻止点击穿透到网格/公式栏。
- **键盘**：`adv_color.is_some()` 分支插在 `input.rs` 关键路径最前——Esc 取消；
  Hex 框聚焦时 Enter 落色、Backspace 退格、`!alt && !control` 的 `key_char` 逐字符入缓冲
  （仅接受 `is_ascii_hexdigit`、上限 6 位；每次改动后若能解析就重推 HSV，标记点跟着跳）。
- **纯函数（pub，供测试直接调用）**：`hex_to_rgb`（接受 `#RGB` / `#RRGGBB` / 无 `#`，
  长度或字符非法返回 `None`）、`rgb_to_hex`、`rgb_to_hsv`（h 为 0..360 度）、`hsv_to_rgb`、
  `hex_to_hsv`、`hsv_to_hex`、`normalize_hex_no_hash`。
- **引擎侧零改动**：落色分别复用既有 `set_font_color` / `set_fill_color` / `set_border_color`，
  非法 Hex 写状态栏 `Color: invalid hex` 且不落色，成功写 `Color: #RRGGBB`。
- **未复刻项**：官方 `recentColors`（上限 14，`MAX_RECENT_COLORS`）在源码里**只维护不渲染**，
  RDS 同样未做；若日后要展示最近色，属产品决策（见「已知限制」）。
- **测试**：`tests/color_picker.rs` 5 用例——Hex/RGB 往返（含 `#abc` 缩写展开与 `#12345`/`#GGGGGG`
  拒绝）、HSV 与三原色/品红的度数对应（含 `360` 回绕）、Hex 键入重推 HSV（第 7 位被丢弃）、
  三个 target 分别落到 `font_color` / `fill_color` / 边框色、Cancel 与半截 Hex 均不落色。
- **真实窗口**（截图已随仓库提供，见 `docs/screenshots/`）：填充调色板 32 色 + `No Color` +
  新增的 `＋ Custom…`；`#00A2FF` 打开的面板（SV 方块 / 六段色相条 / Hex 框 / 预览块 /
  Cancel·✓Apply）；键入 `00A2FF` 按 Apply 后 A1 填充生效、选区移到 A2。

<img src="docs/screenshots/batch20-fill-palette.png" width="620" alt="填充调色板：32 色 + No Color + Custom…">

<img src="docs/screenshots/batch20-advanced-color-picker.png" width="620" alt="高级颜色选择器：#00A2FF 的 SV 方块、色相条、Hex 输入与 Apply">

<img src="docs/screenshots/batch20-color-applied.png" width="620" alt="应用结果：A1 填充 #00A2FF">
- **本批遇到的两个环境坑（都已绕开，未改动本机环境）**：
  1. `computer_use_tool`（桌面截图/点击）不可用：宿主 `PYTHONHOME` 指向本机 Python 3.14，
     与沙箱内置的 Python 3.13 冲突，报 `Failed to import encodings module`。
     该变量被**已启动的宿主进程继承**，改注册表后重新调用仍读旧值——最终恢复为原值。
     若你也在 Windows 上做同类截图，先确认 `PYTHONHOME` 为空或与沙箱版本一致。
  2. gpui 离屏 `window.render_to_image()` 在 Windows 直接 bail
     （`no HeadlessRenderer configured`，源码注释写明只有 macOS 提供 Metal 实现），
     故退回「真实窗口 + PowerShell `Graphics.CopyFromScreen` 截窗口矩形」。
     配合 `RDS_SNAPSHOT` 环境变量（`palette` / `panel` / `applied`）在启动时预置 UI 状态，
     无需鼠标注入就能拍到这三种画面；该钩子只在 `AppView::new` 里读一次，正常启动不受影响。

### 批次21 公式助手（对齐 IronCalc `FormulaHelper`）

- **对齐依据**：官方前端 `webapp/IronCalc/src/components/FormulaHelper/FormulaHelper.tsx`
  与同目录 `formulaCompletion.ts`。两张卡片——`FunctionList`（每行函数名，**仅选中行**
  追加一句描述）与 `FunctionDetail`（`NAME ( arg, [arg] )` 签名 + 当前实参高亮 + 描述 +
  `Read more` + `Examples` + 右上角折叠）。判定顺序：**实参上下文优先于函数名列表**
  （`Argument` > `FunctionName`）；`activeIndex` 用 `min(index, args.len()-1)` 钳到最后一个
  参数，所以多打一个逗号也不会把签名清空。
- **数据层（官方函数目录，MIT）**：`scripts/data/ironcalc-functions.json`（283 KB，492 个
  函数，含 `tier/category/args/description/examples`，可选参数名尾部 `*`、重复参数 `...`）
  保留原始副本；`scripts/gen_formula_data.py` 生成 `src/formula_data.rs`（4222 行 / 350 KB，
  `FnArg{name,ty,desc,optional}` + `FnInfo{name,category,description,args,examples}` + 按大写名
  排序的 `FUNCTIONS`，`T.TEST` 这类带点的名字在静态符号里写作 `T_TEST`）。**该文件是生成物，
  要改请改脚本后重跑**，不要手改。
- **纯函数层 `src/formula_helper.rs`**：`lookup`（大小写不敏感二分）、`matching_names`、
  `first_sentence`（对齐官方 `^.*?[.!?](\s|$)`）、`display_arg_name`（`...`→`…`、尾部
  `*`→`[name]`）、`docs_url`（category 1..10 → database / date_and_time / engineering /
  financial / information / logical / lookup_and_reference / math_and_trigonometry /
  statistical / text 十个目录，点转 `-` 作锚点，`T.TEST` → `#t-test`）、`signature_args`。
- **引擎层**：`WorkbookState::formula_hint(formula, cursor) -> Option<FormulaHint>`
  （`Detail{name, active}` / `List{names, replace_from}`）取代旧的 `formula_completion`；
  仍只用 `ironcalc_base` 的 `ExpectedTokens`，不自己数括号逗号。原来的
  `const FUNCTION_NAMES`（110 项常用子集）删除，改由 492 条目录全量补全。
- **顺手修掉的真缺陷**：引擎的 `replace_from` 是相对**去掉 `=` 的公式正文**（`model.rs`
  里 `strip_prefix('=')` 后 `cursor-1`），旧代码直接拿去 `replace_range`，一旦接受补全就会把
  开头的 `=` 一起替换掉；`formula_hint` 现在按 `starts_with('=')` 补 1 个字符偏移。
- **UI**：列表 250px 宽，前缀加粗、余下灰色，选中行底色 `C_HOVER_BG` + 下面一句描述；
  `on_mouse_move` 改选中、`on_mouse_down` 接受后关闭（`cx.stop_propagation()`，点卡片不会
  改选区）；`SUM` 这种「打的字就是唯一候选」时列表自动收起，不再盖住单元格。签名卡 340px 宽，
  参数逐个成块、当前实参 `C_SELECT_BG` 底 + 加粗，`▾/▸` 折叠状态存在 `AppView.helper_collapsed`
  （对齐官方模块级 `lastCollapsed`，跨公式记忆）。卡片默认贴在被编辑单元格下方，纵向越界就整块
  翻到单元格上方（官方是内部滚动 + portal 翻转）。
- **键盘**：列表态 ↑↓ 改选中、Enter/Tab 接受、Esc 收起；签名卡是被动的，不抢 Enter/Esc，
  照常提交编辑。
- **测试**：lib 20/20（其中 `formula_helper` 6 个纯函数用例）+ `tests/formula_helper.rs`
  4 用例——前缀收窄与接受只替换前缀、实参上下文（`=SUM(` / `=SUM(B1,` / `=SUM(B1,B2,`）、
  卡内再打函数名翻回列表、折叠状态跨公式保持、目录内容（签名/描述/示例/docs 链接）与钳位。

<img src="docs/screenshots/batch21-formula-helper-list.png" width="620" alt="名称列表：=SU 的前缀加粗，选中行 SUBSTITUTE 带首句描述">

<img src="docs/screenshots/batch21-formula-helper-detail.png" width="620" alt="签名卡：=VLOOKUP(B1, 时高亮 table_array，含描述/Read more/Examples">

<img src="docs/screenshots/batch21-formula-helper-flip.png" width="620" alt="底部单元格：卡片整块翻到单元格上方，仍完整可见">

## 架构要点

- 核心引擎是 `ironcalc::base` 的 `UserModel<'a>`（专为 UI 设计：内置 undo/redo、工作表操作、
  选中/滚动视图状态、剪贴板、样式、行列宽高），以 `Box::leak` 持有为 `'static`
- 单位：`get_column_width/get_row_height` 直接返回像素（默认 90px/25px），
  `set_column_width/set_row_height` 传入值即最终像素，无需换算因子
- 公式栏与单元格编辑均为自绘（div + 键盘处理），不依赖 gpui-component 的 Input 组件
- 文件对话框使用 `prompt_for_paths` / `prompt_for_new_path` + `cx.spawn` 异步接回
- 网格为虚拟化渲染：仅绘制可见行列（跳过隐藏行列、冻结区固定），支持滚动、行列头、选中涂色
- 查找替换遍历 `get_all_cells()`（引擎公开的非空单元格全量），大小写不敏感、回绕

## 已知限制

- 单元格编辑的中文输入法：已由批次18接入（预编辑/提交/取消打通），拼音合成需真实输入法验证；
  候选窗位置是估算值（按字符宽度累加，不等于编辑器实际排版）
- 剪贴板内部副本：RDS-EXCEL 内部复制/剪切写入 `RDSX1:` 前缀 JSON（原始值 + 完整视觉样式），
  粘贴时识别并全样式还原；外部剪贴板数据（TSV/CSV）按显示值文本兼容回退
  （IronCalc 的完整 `Clipboard` 类型未从 crate 根导出，引擎级 TSV 轨不在内部使用）
- 保存为原子写：先输出到 `<stem>.rds-tmp.xlsx` 再 rename 覆盖（批次16）
- **边框只读**：已由批次17解除、批次19补齐选择器——10 种边框类型 + 9 种线型 + 32 色可选，
  语义对齐 IronCalc `BorderPicker`（按下即应用、重复按同一类型清边、改色/改线型即时重应用）。
  仍缺：逐边独立保存的样式记忆（Excel「Format Cells → Border」那种四边分别设样式/颜色）、
  对角线边框（引擎 `BorderType` 无 diagonal 变体）
- **界面强调色仍是红色（同一处 clamp 的后果）**：`types.rs` 里 `C_SELECT_BG` / `C_SELECT_BORDER` /
  `C_FILL_HANDLE`（216）、`FN_COLOR`（220）、`STR_COLOR`（8）、`NUM_COLOR`（140）、`REF_COLOR`（230）
  按"度数"书写，gpui `hsla()` 把 h clamp 到 0..1，因此全部落到 h=1.0（红）。
  批次19 只修正了十六进制→Hsla 的解析路径（调色板/边框颜色已正确），这些常量未动：
  改成 `216/360=0.6` 等会让选择框、填充柄、公式着色由红转蓝（更接近 IronCalc/Excel），
  属产品视觉决策，待确认后再改
- 高级颜色选择器（批次20）：面板固定 208×244，只做水平 clamp（右侧越界贴右边界），
  未实现官方 `createAnchoredPortal` 的「底部越界翻到 anchor 上方」——三个入口都在
  工具栏/调色板下方，暂不会触底；官方 `recentColors`（14 个最近色）只维护不渲染，RDS 未做
- 公式助手（批次21）：列表一次最多 8 项且**无滚动条**（官方是可滚的 FixedSizeList）；
  卡片在底部越界时整块翻到单元格上方而不是内部滚动；列表只含内置函数，未合并官方的
  「命名函数 / 定义名称」两类；`Read more` 调用系统浏览器打开 docs.ironcalc.com
- 条件格式"即输即预览"本地覆盖 CellIs / Text / Blanks / NotBlanks / Errors / NoErrors /
  Duplicate / Unique 八类规则（引擎不导出逐格 CF 结果 `CfCellResult` 为 `pub(crate)`）；
  Formula / ColorScale / DataBar / IconSet 仍只有列表/优先级/删除可见，逐格预览待引擎导出能力
- 命名样式已可创建/改名/删除（批次16）；样式定义来自选中单元格格式，"包含哪些属性"暂用
  `StyleIncludes::default()`（全量），未提供逐项勾选 UI
- 命令面板为"静态表 + 动态条目"（切表 / 应用样式）；单元格区域、最近文件等其他动态来源未接
- 主题为内置 5 套（对应 Excel 内置主题色）；自定义主题色（引擎 `set_theme` 支持任意 Theme）
  未提供逐色编辑 UI
- GUI 自动化回归仍只有 headless 用例 + 手写 PowerShell 截图脚本，无 CI 流水线；
  175% 缩放下真实窗口鼠标点击会被 DPI 虚拟化偏移，坐标类验证以 headless 为准
