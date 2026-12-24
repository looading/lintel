# Ant Design 风格原生组件库设计（`lintel-iced-widgets::antd`）

> 状态：已实现首版（约 30 个组件 + 两个可运行示例）。
> 视觉基准：Ant Design **5.29.3**（v5 最后一个小版本）设计令牌与组件样式源码。
> 实现载体：iced `0.15.0-dev`（Lintel 锁定的 vendored fork）+ winit/wgpu。

本文记录调研结论、令牌映射、Web → 桌面的交互改造，以及实现边界。数值均可在
[ant-design 5.29.3 源码](https://github.com/ant-design/ant-design/tree/5.29.3)
与[设计规范](https://ant.design/docs/spec/introduce-cn)复核。

## 1. 设计语言摘要

Ant Design v5 的视觉骨架可以概括为：

- **14 px 基准字号**，行高 22 px（`14 × 1.5714`）；字重常规 400 / 中 500 / 强 600。
- **4 px 间距基准**（`sizeUnit = sizeStep = 4`）。
- **6 px 基础圆角**（`borderRadius = 6`），派生 SM=4、LG=8、XS=2。
- **32 px 标准控件高度**，SM=24、LG=40、XS=16。
- **主色 `#1677ff`**（blue 色板第 6 阶），hover 取第 5 阶 `#4096ff`，active 取第 7 阶 `#0958d9`。
- **文本四级透明黑**：`.88 / .65 / .45 / .25`；边框 `#d9d9d9` 与 `#f0f0f0`。
- **三层柔化阴影**；动效 100 / 200 / 300 ms，以 easeOut 为主。
- 每个可交互控件具备 default / hover / active / focus-visible / disabled / loading 六态。

### 1.1 关键令牌（浅色，已落入 `tokens.rs`）

| Token | 值 |
| --- | --- |
| `colorPrimary` / hover / active | `#1677ff` / `#4096ff` / `#0958d9` |
| `colorSuccess` | `#52c41a`（hover 实心按钮 `#73d13d`，描边 hover `#95de64`） |
| `colorWarning` | `#faad14`（`#ffc53d` / 描边 `#ffd666`） |
| `colorError` | `#ff4d4f`（`#ff7875` / active `#d9363e`） |
| 文本 | `rgba(0,0,0,.88/.65/.45/.25)` |
| 边框 | `#d9d9d9` / `#f0f0f0` |
| 表面 | layout `#f5f5f5`、container/elevated `#fff`、spotlight `rgba(0,0,0,.85)`、mask `rgba(0,0,0,.45)` |
| 填充 | `rgba(0,0,0,.15/.06/.04/.02)` |
| 控件高 | 16 / 24 / 32 / 40 |
| 间距 | XXS4 / XS8 / SM12 / base16 / **MD20** / LG24 / XL32 / XXL48 |
| 圆角 | XS2 / SM4 / base6 / LG8 |
| 焦点环 | `0 0 0 2px rgba(5,145,255,.1)` |

> 命名陷阱：`paddingMD/marginMD = 20`，而裸 `padding/margin = 16`。实现中
> 同时保留 `padding_base=16` 与 `padding_md=20`。

### 1.2 暗色算法（`AntTheme::dark()`）

暗色不是简单反色，而是 dark algorithm 重映射：

- 表面：layout `#000`、container `#141414`、elevated `#1f1f1f`、spotlight `#424242`（实色）。
- 文本：白的 `.85/.65/.45/.25`；边框 `#424242` / `#303030`；填充白 `.18/.12/.08/.04`。
- Primary：base `#1668dc`、hover `#3c89e8`、active `#1554ad`；Bg `#111a2c`、Border `#15325b`。
- Success `#49aa19`、Warning `#d89614`、Error `#dc4446`。
- **Mask 暗色下仍是 `rgba(0,0,0,.45)`**（算法不覆盖）。

### 1.3 色板

`tokens.rs` 内置 12 条 10 阶色板（blue/green/gold/red/purple/cyan/magenta/
orange/geekblue/lime/volcano），与 antd `PresetColors` 一致，供 Tag/Badge/
自定义状态使用。Tag 预设色遵循官方映射：文字取第 7 阶、底第 1 阶、边第 3 阶，
`-inverse` 实心取第 6 阶。

## 2. 组件规格映射

| 组件 | 关键规格（5.29.3） | 实现要点 |
| --- | --- | --- |
| Button | sm/md/lg 高 24/32/40，圆角 4/6/8，水平内边距 7/15/23；primary hover 第5阶、active 第7阶 | 原生 iced button + 状态样式；图标通过新增的 `Svg::inherit_text_color` 跟随 hover/press |
| Input | 高同 Button；padding `4px 11px`；focus 主色边 + 2px 柔环；error/warning 状态色 | text_input 状态驱动边框；prefix/suffix/clear/密码用 stack 叠加并预留内边距 |
| InputNumber | 右侧上下步进器 | 复用 Input 视觉，步进消息由 `on_change` 构造 |
| Checkbox | 16×16、圆角4、选中主色白勾 | 原生 checkbox 主题化 |
| Radio | 外圆16、内点6 | button + 可继承文本色的 SVG 指示器，获得完整 hover/disabled |
| Switch | 44×22（sm 28×16）、钮 18（sm12）、未选 `rgba(0,0,0,.25)` | 原生 toggler 主题化 |
| Select | 同 Input；option 高32、选中底 `#e6f4ff`/主色字 | pick_list + 自定义 control/menu 样式 |
| Segmented | 轨道 `fill-secondary`，选中白底 + 阴影 | 自绘轨道与按钮 |
| Tag | 高22、fs12、圆角4、水平 padding 7 | 状态/预设/inverse/自定义/可关闭/Checkable |
| Badge | 计数高20、最小宽20、fs12、全胶囊；dot 6px | stack 角标 |
| Card | 圆角8、边 `border-secondary`、内容 padding24 | 标题/extra/cover/actions |
| Tabs | ink 高2 主色；项 padding `12px 0`；gutter 32 | Line/Card 两变体 |
| Menu | 项高40、圆角8、选中 `#e6f4ff`+主色+600 | 桌面侧栏导航，支持图标/分组/分隔/禁用/trailing |
| Modal | 宽520、圆角8、大阴影、mask .45 | 居中 overlay；卡片用 MouseArea 吞点击防穿透 |
| Drawer | 默认宽378、large 736 | 四方向侧边面板 |
| Message | 顶部居中、卡 padding `9px 12px`、3s、maxCount | `MessageCenter` 状态 + stack 覆盖层 |
| Notification | 右上、边距24、宽384、4.5s | `NotificationCenter` |
| Tooltip | spotlight `.85`、白字、圆角6、`6px 8px` | iced tooltip + 200ms 延迟 |
| Progress | 线粗8、轨道 fill-secondary；环圆角 | 自定义 canvas widget，RedrawRequested 驱动 |
| Table | 单元格 16px、表头 `#fafafa` 600、行分隔线 | 列宽/对齐/斑马纹 |
| Steps/Breadcrumb/Pagination/Alert/Divider/Avatar/Statistic/Empty/Result/Skeleton | 见源码 | 均为 token 驱动构建器 |

## 3. Web → 桌面的交互改造

调研结论强调：桌面化的核心**不是改视觉数值，而是改载体与定位模型**。本版已落地：

1. **Modal 双轨制**
   - 轻量确认/表单：窗口内居中 overlay（桌面无页面滚动，不采用 Web 的 `top:100px`）。
   - 重型对话框：`dialog_window::open_dialog` 开真实原生窗口（独立标题栏/任务栏/焦点环），
     `Dialog` 渲染同套内容；`antd_dialog_window` 示例用 `iced::daemon` 按 `window::Id` 路由视图。
2. **Message 避开原生标题栏**：锚定内容区顶部居中，留 16 px；多条向下堆叠；不抢焦点。
3. **Notification 锚定内容区角点**而非屏幕角，边距 24。
4. **Tooltip 延迟桌面化**：默认 200 ms（Web 为 100 ms），降低鼠标扫过时的闪烁。
5. **键盘与焦点**：所有控件复用 iced 原生可聚焦控件（button/text_input/checkbox/
   toggler/slider/pick_list），保留键盘激活与 Tab 顺序；焦点态以主色边框表达。
   后续可补 2px `controlOutline` 外环与焦点陷阱。
6. **禁用态**：统一用 `fill-quaternary` 底 + `text-quaternary` 字；主色控件禁用用
   主色 45% alpha。
7. **浮层**：Modal/Drawer 用整窗 stack + 捕获层；Select 用 iced 原生 overlay 菜单，
   自带边缘约束。后续复杂浮层（Popover/Popconfirm/右键菜单）应复用现有
   `popover.rs` / `context_menu.rs` 并做边缘翻转。
8. **暗色跟随**：所有颜色只从 `AntTheme` 读取，切换主题无需改组件；示例提供明暗切换。

### 暂未覆盖（后续 PR）

- 可搜索/多选 Select、Tree、DatePicker/TimePicker、Transfer、Upload、Cascader。
- Popover / Popconfirm / Dropdown 与现有 `context_menu` 的统一键盘化（↑↓/Enter/Esc/type-ahead）。
- 焦点陷阱与焦点归还、roving tabindex、AccessKit role/name 接入。
- 动画状态机（100/200/300ms 贝塞尔）与 `prefers-reduced-motion` 降级；当前 Spin/Progress
  为持续旋转/静态进度，颜色/状态切换暂无过渡动画。
- 自绘细滚动条与 compact 密度档；hover 暂停 Notification 计时。
- 窗口级 owned/模态（macOS sheet / Windows owned dialog）与未保存拦截。

## 4. 实现与验证

- 新模块：`crates/lintel-iced-widgets/src/antd/`（31 个源文件）。
- 对既有 `src/svg.rs` 做了**向后兼容**扩展：`Svg::inherit_text_color(bool)`，
  默认 false，不影响现有调用；用于让按钮/菜单内图标跟随状态文本色。
- 示例：`examples/antd_gallery.rs`（全组件交互画廊）、
  `examples/antd_dialog_window.rs`（独立原生窗口多窗口路由）。
- 验证：
  - `cargo test -p lintel-iced-widgets --lib antd::`（9 个令牌/状态机回归测试通过）。
  - `cargo clippy -p lintel-iced-widgets --lib` 与两个新示例无告警。
  - 两个新示例 `cargo check --example ...` 通过。
- 环境说明：本机需 `cmake` 构建 CEF 依赖；已在 `~/.local/CMake.app/Contents/bin`
  与 `~/.local/bin`（ninja）存在时加入 PATH。`examples/toolbar.rs` 引用了当前
  vendored iced 已移除的 `PlatformSpecific.titlebar_buttons_hidden` 字段，属**本分支
  既有**的过期示例，与本次改动无关，未在本 PR 修改。

> 视觉/像素级还原以源码令牌为准；iced 的 `Shadow` 仅支持单层投影，实现用主投影
> 近似 antd 三层阴影，多层参数保留在令牌注释中，供未来支持多层的渲染器使用。
