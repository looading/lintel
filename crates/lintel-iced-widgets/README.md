# lintel-iced-widgets

Native and embedded WebView widgets for Lintel.

Part of [Lintel](https://github.com/looading/lintel). See the repository for the public application facade and validation boundaries.

## Ant Design–style component suite (`antd`)

The [`antd`](src/antd) module is a desktop-first interpretation of the
[Ant Design 5](https://ant.design/docs/spec/introduce-cn) design language,
calibrated against the antd `5.29.3` design tokens. It is a pure-iced builder
API: every component returns an [`iced::Element`](https://docs.rs/iced), so it
composes with the rest of this crate and the `lintel` facade.

```rust
use lintel_iced_widgets::antd::*;

let theme = AntTheme::light(); // or AntTheme::dark()

let view = Button::new("Save")
    .theme(theme)
    .variant(ButtonVariant::Primary)
    .icon(Icon::Check)
    .on_press(Message::Save);
```

### Design tokens

[`AntTheme`](src/antd/tokens.rs) holds every visual value as data: the
`#1677ff` primary scale, success/warning/error palettes, four-level text
alpha, border/fill/surface tokens, 4 px spacing scale, 6 px base radius,
24/32/40 control heights, shadows and 100/200/300 ms motion durations.
`AntTheme::dark()` implements the v5 dark algorithm (including its remapped
primary/status scales). Override individual fields via struct update syntax.

### Components

| Category | Components |
| --- | --- |
| General | `Button`, `Icon`, `Typography` (`Text`/`Title`/`link`), `Space`, `Divider` |
| Data entry | `Input`, `InputNumber`, `Checkbox`, `RadioGroup`, `Switch`, `Slider`, `Select`, `Segmented` |
| Data display | `Table`, `Tag`/`CheckableTag`, `Badge`/`StatusBadge`, `Avatar`/`AvatarGroup`, `Card`, `Statistic`, `Progress`, `Steps`, `Breadcrumb`, `Tabs`, `Pagination`, `Empty`, `Result`, `Skeleton`, `Tooltip` |
| Feedback | `Alert`, `MessageCenter`, `NotificationCenter`, `Modal`, `Drawer`, `Spin` |
| Navigation | `Menu` |
| Desktop windows | [`dialog_window`](src/antd/dialog_window.rs) — `open_dialog` + `Dialog` for a real native window |

### Desktop adaptations

- **Modal dual track.** `Modal::wrap` renders a centered in-window overlay with
  the token scrim (web parity). Heavy dialogs can instead be opened as a real
  `iced::window` with `open_dialog` / `Dialog`, giving a native title bar,
  taskbar entry and independent focus cycle. See
  [`examples/antd_dialog_window.rs`](examples/antd_dialog_window.rs).
- **Positioning.** `Message` stacks at the top-center of the *content area*
  (not under a native title bar); `Notification` anchors to the content-area
  corner with 24 px margins.
- **Pointer/keyboard.** Controls expose default/hover/pressed/disabled/focus
  states; `Tooltip` uses a longer 200 ms open delay than the web default to
  avoid flicker.
- **No web assumptions.** Lists use iced scrollable layout; overlays are
  ordinary iced layers.

### Examples

```sh
# Full interactive gallery (light/dark, every component)
cargo run -p lintel-iced-widgets --example antd_gallery

# Independent native dialog window with multi-window view routing
cargo run -p lintel-iced-widgets --example antd_dialog_window
```

The full token mapping, research notes and interaction rationale live in
[`docs/antd-widgets.md`](../../docs/antd-widgets.md).
