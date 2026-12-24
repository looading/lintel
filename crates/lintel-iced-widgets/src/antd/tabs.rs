//! Ant Design [`Tabs`](https://ant.design/components/tabs-cn) — line and card
//! variants with the animated-style ink bar (rendered per active tab).

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, column, container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::antd::tokens::AntTheme;

/// One tab pane.
pub struct TabPane<'a, Message> {
  pub label: String,
  pub content: Element<'a, Message>,
  pub disabled: bool,
}

impl<'a, Message> TabPane<'a, Message> {
  /// Creates a pane.
  pub fn new(label: impl Into<String>, content: impl Into<Element<'a, Message>>) -> Self {
    Self {
      label: label.into(),
      content: content.into(),
      disabled: false,
    }
  }

  /// Disables the tab.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

/// Tab appearance variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsVariant {
  /// Default line tabs with ink bar.
  #[default]
  Line,
  /// Card tabs.
  Card,
}

/// A tabbed container.
pub struct Tabs<'a, Message> {
  theme: AntTheme,
  panes: Vec<TabPane<'a, Message>>,
  active: usize,
  variant: TabsVariant,
  on_change: Option<Box<dyn Fn(usize) -> Message + 'a>>,
}

impl<'a, Message: Clone + 'static> Tabs<'a, Message> {
  /// Creates tabs with no panes.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      panes: Vec::new(),
      active: 0,
      variant: TabsVariant::Line,
      on_change: None,
    }
  }

  /// Adds a pane.
  pub fn pane(mut self, pane: TabPane<'a, Message>) -> Self {
    self.panes.push(pane);
    self
  }

  /// Sets the active index.
  pub fn active(mut self, index: usize) -> Self {
    self.active = index;
    self
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the variant.
  pub fn variant(mut self, variant: TabsVariant) -> Self {
    self.variant = variant;
    self
  }

  /// Sets the change callback.
  pub fn on_change(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
    self.on_change = Some(Box::new(f));
    self
  }
}

/// Rough text width estimate used to size the ink bar.
fn estimate_label_width(label: &str, font_size: f32) -> f32 {
  let mut units = 0.0_f32;
  for c in label.chars() {
    units += if is_fullwidth(c) {
      1.0
    } else if c.is_whitespace() {
      0.32
    } else {
      0.56
    };
  }
  units * font_size
}

fn is_fullwidth(c: char) -> bool {
  let u = c as u32;
  matches!(
    u,
    0x1100..=0x115F
      | 0x2E80..=0xA4CF
      | 0xAC00..=0xD7A3
      | 0xF900..=0xFAFF
      | 0xFE30..=0xFE4F
      | 0xFF00..=0xFF60
      | 0xFFE0..=0xFFE6
      | 0x1F300..=0x1FAFF
  )
}

impl<'a, Message: Clone + 'static> Default for Tabs<'a, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, Message: Clone + 'static> From<Tabs<'a, Message>> for Element<'a, Message> {
  fn from(tabs: Tabs<'a, Message>) -> Self {
    let t = tabs.theme;
    let font_size = t.font_size;
    let active = tabs.active.min(tabs.panes.len().saturating_sub(1));

    let mut header_buttons: Vec<Element<'a, Message>> = Vec::new();

    for (i, pane) in tabs.panes.iter().enumerate() {
      let is_active = i == active;
      let disabled = pane.disabled;

      let label_color = if disabled {
        t.text_quaternary
      } else if is_active {
        t.color_primary
      } else {
        t.text
      };

      let label = text(pane.label.clone())
        .font(normal_font())
        .size(font_size)
        .color(label_color);

      let tab_content: Element<'a, Message> = match tabs.variant {
        TabsVariant::Line => {
          let ink_w = estimate_label_width(&pane.label, font_size) + 4.0;
          let ink = container("").width(ink_w).height(2.0).style(move |_| container::Style {
            background: Some(Background::Color(if is_active {
              t.color_primary
            } else {
              Color::TRANSPARENT
            })),
            border: Border {
              radius: 1.0.into(),
              width: 0.0,
              color: Color::TRANSPARENT,
            },
            ..Default::default()
          });
          column![
            label,
            container(ink).padding(Padding {
              top: 8.0,
              ..Padding::ZERO
            })
          ]
          .spacing(0.0)
          .align_x(Alignment::Center)
          .into()
        }
        TabsVariant::Card => label.into(),
      };

      let mut btn = iced_button(tab_content)
        .padding(Padding {
          top: 8.0,
          right: 16.0,
          bottom: 8.0,
          left: 16.0,
        })
        .style(move |_theme, status| {
          use lintel_lib_iced::widget::button::Status;
          let hovered = matches!(status, Status::Hovered | Status::Pressed);
          match tabs.variant {
            TabsVariant::Line => iced_button::Style {
              background: None,
              text_color: if !disabled && hovered && !is_active {
                t.color_primary_hover
              } else {
                label_color
              },
              border: Border::default(),
              ..Default::default()
            },
            TabsVariant::Card => {
              let bg = if is_active {
                t.bg_container
              } else if hovered && !disabled {
                t.fill_tertiary
              } else {
                Color::TRANSPARENT
              };
              iced_button::Style {
                background: Some(Background::Color(bg)),
                text_color: label_color,
                border: Border {
                  radius: t.radius_sm.into(),
                  width: if is_active { 1.0 } else { 0.0 },
                  color: t.border_secondary,
                },
                ..Default::default()
              }
            }
          }
        });

      if !disabled {
        if let Some(f) = &tabs.on_change {
          btn = btn.on_press(f(i));
        }
      }
      header_buttons.push(btn.into());
    }

    let header = row(header_buttons).spacing(0.0).align_y(Alignment::Center);

    let header_line: Element<'a, Message> = match tabs.variant {
      TabsVariant::Line => column![
        header,
        container("")
          .width(Length::Fill)
          .height(1.0)
          .style(move |_| container::Style {
            background: Some(Background::Color(t.border_secondary)),
            ..Default::default()
          })
      ]
      .into(),
      TabsVariant::Card => container(header)
        .width(Length::Fill)
        .padding(Padding {
          bottom: 0.0,
          ..Padding::ZERO
        })
        .into(),
    };

    let active_content = tabs
      .panes
      .into_iter()
      .nth(active)
      .map(|p| p.content)
      .unwrap_or_else(|| container("").into());

    let body = container(active_content).width(Length::Fill).padding(Padding {
      top: t.padding_md,
      right: 0.0,
      bottom: 0.0,
      left: 0.0,
    });

    column![header_line, body].width(Length::Fill).into()
  }
}
