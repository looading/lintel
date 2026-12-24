//! Ant Design [`Menu`](https://ant.design/components/menu-cn) — vertical
//! navigation tuned for desktop sidebars: 40px rows, 8px radius, soft primary
//! selected wash.

use lintel_lib_iced::widget::{button as iced_button, column, container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::tokens::AntTheme;

/// A menu entry.
pub enum MenuEntry<'a, Message> {
  /// A selectable item.
  Item {
    label: String,
    icon: Option<Icon>,
    disabled: bool,
    /// Optional trailing element (e.g. a badge).
    trailing: Option<Element<'a, Message>>,
  },
  /// A non-interactive group caption.
  GroupTitle(String),
  /// A thin separator.
  Divider,
}

impl<'a, Message> MenuEntry<'a, Message> {
  /// Creates an item.
  pub fn item(label: impl Into<String>) -> Self {
    MenuEntry::Item {
      label: label.into(),
      icon: None,
      disabled: false,
      trailing: None,
    }
  }

  /// Adds an icon.
  pub fn icon(mut self, icon: Icon) -> Self {
    if let MenuEntry::Item { icon: i, .. } = &mut self {
      *i = Some(icon);
    }
    self
  }

  /// Disables the item.
  pub fn disabled(mut self, disabled: bool) -> Self {
    if let MenuEntry::Item { disabled: d, .. } = &mut self {
      *d = disabled;
    }
    self
  }
}

/// A vertical menu.
pub struct Menu<'a, Message> {
  theme: AntTheme,
  entries: Vec<MenuEntry<'a, Message>>,
  selected: Option<usize>,
  on_select: Option<Box<dyn Fn(usize) -> Message + 'a>>,
  compact: bool,
}

impl<'a, Message: Clone + 'static> Menu<'a, Message> {
  /// Creates an empty menu.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      entries: Vec::new(),
      selected: None,
      on_select: None,
      compact: false,
    }
  }

  /// Appends an entry.
  pub fn entry(mut self, entry: MenuEntry<'a, Message>) -> Self {
    self.entries.push(entry);
    self
  }

  /// Appends a plain item.
  pub fn item(mut self, label: impl Into<String>) -> Self {
    self.entries.push(MenuEntry::item(label));
    self
  }

  /// Sets the selected item index (index counts only `Item` entries? No — it
  /// counts entry positions; callers usually track item ordinals).
  pub fn selected(mut self, index: Option<usize>) -> Self {
    self.selected = index;
    self
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Uses the compact 32px density for context-menu-like menus.
  pub fn compact(mut self, compact: bool) -> Self {
    self.compact = compact;
    self
  }

  /// Sets the selection callback (receives the entry index).
  pub fn on_select(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
    self.on_select = Some(Box::new(f));
    self
  }
}

impl<'a, Message: Clone + 'static> Default for Menu<'a, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, Message: Clone + 'static> From<Menu<'a, Message>> for Element<'a, Message> {
  fn from(menu: Menu<'a, Message>) -> Self {
    let t = menu.theme;
    let row_h = if menu.compact { 32.0 } else { 40.0 };
    let font_size = t.font_size;

    let mut children: Vec<Element<'a, Message>> = Vec::new();
    let mut item_index = 0usize;

    for (entry_index, entry) in menu.entries.into_iter().enumerate() {
      match entry {
        MenuEntry::GroupTitle(label) => {
          children.push(
            container(
              text(label)
                .font(bold_font())
                .size(t.font_size_sm)
                .color(t.text_tertiary),
            )
            .padding(Padding {
              top: t.padding_sm,
              right: t.padding_md,
              bottom: t.padding_xxs,
              left: t.padding_md,
            })
            .into(),
          );
        }
        MenuEntry::Divider => {
          children.push(
            container("")
              .width(Length::Fill)
              .height(1.0)
              .padding(Padding {
                top: 4.0,
                right: 8.0,
                bottom: 4.0,
                left: 8.0,
              })
              .style(move |_| container::Style {
                background: Some(Background::Color(t.border_secondary)),
                ..Default::default()
              })
              .into(),
          );
        }
        MenuEntry::Item {
          label,
          icon,
          disabled,
          trailing,
        } => {
          let is_selected = menu.selected == Some(entry_index);
          let idx = entry_index;

          let mut content_children: Vec<Element<'a, Message>> = Vec::new();
          if let Some(kind) = icon {
            content_children.push(icon_inherit(kind, 15.0).into());
          }
          content_children.push(
            text(label)
              .font(if is_selected { bold_font() } else { normal_font() })
              .size(font_size)
              .into(),
          );
          if let Some(trailing) = trailing {
            content_children.push(container("").width(Length::Fill).into());
            content_children.push(trailing);
          } else {
            content_children.push(container("").width(Length::Fill).into());
          }

          let content = row(content_children)
            .spacing(10.0)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .height(Length::Fill);

          let mut btn = iced_button(content)
            .width(Length::Fill)
            .height(row_h)
            .padding(Padding {
              top: 0.0,
              right: t.padding_md,
              bottom: 0.0,
              left: t.padding_md,
            })
            .style(move |_theme, status| {
              use lintel_lib_iced::widget::button::Status;
              let hovered = matches!(status, Status::Hovered | Status::Pressed);
              let (bg, fg) = if disabled {
                (Color::TRANSPARENT, t.text_quaternary)
              } else if is_selected {
                (t.color_primary_bg, t.color_primary)
              } else if hovered {
                (t.fill_tertiary, t.text)
              } else {
                (Color::TRANSPARENT, t.text)
              };
              iced_button::Style {
                background: Some(Background::Color(bg)),
                text_color: fg,
                border: Border {
                  radius: t.radius_lg.into(),
                  width: 0.0,
                  color: Color::TRANSPARENT,
                },
                ..Default::default()
              }
            });

          if !disabled {
            if let Some(f) = &menu.on_select {
              btn = btn.on_press(f(idx));
            }
          }
          children.push(
            container(btn)
              .width(Length::Fill)
              .padding(Padding {
                top: 2.0,
                right: 4.0,
                bottom: 2.0,
                left: 4.0,
              })
              .into(),
          );
          item_index += 1;
        }
      }
    }
    let _ = item_index;

    container(column(children).spacing(0.0))
      .width(Length::Fill)
      .padding(Padding {
        top: 4.0,
        right: 0.0,
        bottom: 4.0,
        left: 0.0,
      })
      .into()
  }
}
