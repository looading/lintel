//! Ant Design 5–styled native widgets for Lintel.
//!
//! This module is a desktop-first interpretation of the Ant Design design
//! language (<https://ant.design/docs/spec/introduce-cn>, calibrated against
//! antd 5.29.3 tokens). Visual tokens live in [`tokens::AntTheme`]; every
//! component is a plain iced builder so it composes with the rest of the
//! widget crate and the Lintel facade.
//!
//! ## Desktop adaptations
//!
//! - Overlay components ([`modal`], [`drawer`], [`message`],
//!   [`notification`]) render inside the window by default, centered in the
//!   content area rather than pinned to the browser viewport top.
//! - [`dialog_window`] hosts the same dialog body in a real native
//!   [`iced::window`] for heavy/independent dialogs (own title bar, taskbar
//!   entry and focus cycle).
//! - Tooltip open delay is lengthened for pointer use; all interactive
//!   controls expose hover/pressed/disabled/focus states.
//! - No web-only scroll/gesture assumptions: lists use iced [`scrollable`].
//!
//! Start with [`AntTheme::light`] / [`AntTheme::dark`].

pub mod alert;
pub mod avatar;
pub mod badge;
pub mod breadcrumb;
pub mod button;
pub mod card;
pub mod checkbox;
pub mod dialog_window;
pub mod divider;
pub mod drawer;
pub mod extras;
pub mod icon;
pub mod input;
pub mod input_number;
pub mod menu;
pub mod message;
pub mod modal;
pub mod notification;
pub mod pagination;
pub mod progress;
pub mod radio;
pub mod segmented;
pub mod select;
pub mod slider;
pub mod space;
pub mod spin;
pub mod steps;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod tag;
pub mod tokens;
pub mod tooltip;
pub mod typography;
pub mod util;

pub use alert::{Alert, AlertType};
pub use avatar::{Avatar, AvatarGroup, AvatarShape};
pub use badge::{Badge, BadgeStatus, StatusBadge};
pub use breadcrumb::Breadcrumb;
pub use button::{Button, ButtonShape, ButtonVariant};
pub use card::Card;
pub use checkbox::Checkbox;
pub use dialog_window::{Dialog, DialogSettings, confirm_settings, open as open_dialog};
pub use divider::{Divider, DividerOrientation, TextAlign as DividerTextAlign};
pub use drawer::{Drawer, DrawerPlacement};
pub use extras::{Empty, Result as AntResult, Skeleton, Statistic};
pub use icon::{Icon, icon, icon_element, icon_inherit};
pub use input::{Input, InputStatus};
pub use input_number::InputNumber;
pub use menu::{Menu, MenuEntry};
pub use message::{MessageCenter, MessageKind, MessageNotice};
pub use modal::{Modal, is_escape};
pub use notification::{NotificationCenter, NotificationPlacement};
pub use pagination::Pagination;
pub use progress::{Progress, ProgressType};
pub use radio::{RadioGroup, RadioOption};
pub use segmented::Segmented;
pub use select::Select;
pub use slider::Slider;
pub use space::{Space, SpaceDirection, SpaceSize};
pub use spin::Spin;
pub use steps::{Step, StepStatus, Steps};
pub use switch::{Switch, SwitchSize};
pub use table::{Column as TableColumn, Table};
pub use tabs::{TabPane, Tabs, TabsVariant};
pub use tag::{CheckableTag, PaletteColor, Tag, TagColor};
pub use tokens::{AntTheme, Appearance, StatusKind};
pub use tooltip::{Tooltip, TooltipPlacement};
pub use typography::{Text as AntText, TextKind, Title, TitleLevel};
pub use util::Size;
