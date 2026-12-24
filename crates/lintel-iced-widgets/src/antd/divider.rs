//! Ant Design [`Divider`](https://ant.design/components/divider-cn) — thin
//! rules with optional centered/left/right text.

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{container, row, text};
use lintel_lib_iced::{Alignment, Element, Length};

use crate::antd::tokens::AntTheme;

/// Divider orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerOrientation {
  #[default]
  Horizontal,
  Vertical,
}

/// Text alignment for a horizontal divider carrying a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
  Left,
  #[default]
  Center,
  Right,
}

/// A horizontal or vertical divider.
pub struct Divider<Message> {
  theme: AntTheme,
  orientation: DividerOrientation,
  label: Option<String>,
  align: TextAlign,
  /// Vertical divider height in pixels.
  vertical_height: f32,
  dashed: bool,
  _marker: std::marker::PhantomData<fn() -> Message>,
}

impl<Message> Divider<Message> {
  /// A plain horizontal rule.
  pub fn horizontal() -> Self {
    Self {
      theme: AntTheme::light(),
      orientation: DividerOrientation::Horizontal,
      label: None,
      align: TextAlign::Center,
      vertical_height: 16.0,
      dashed: false,
      _marker: std::marker::PhantomData,
    }
  }

  /// A vertical inline rule.
  pub fn vertical() -> Self {
    let mut d = Self::horizontal();
    d.orientation = DividerOrientation::Vertical;
    d
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Adds a label to a horizontal divider.
  pub fn label(mut self, label: impl Into<String>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// Sets label alignment.
  pub fn align(mut self, align: TextAlign) -> Self {
    self.align = align;
    self
  }

  /// Sets the height of a vertical divider.
  pub fn height(mut self, height: f32) -> Self {
    self.vertical_height = height;
    self
  }

  /// Renders the rule as dashed (canvas-free approximation: slightly wider
  /// low-contrast line is not possible; kept for API parity).
  pub fn dashed(mut self, dashed: bool) -> Self {
    self.dashed = dashed;
    self
  }
}

impl<'a, Message: 'static> From<Divider<Message>> for Element<'a, Message> {
  fn from(d: Divider<Message>) -> Self {
    let t = d.theme;
    let line_color = t.border_secondary;

    match d.orientation {
      DividerOrientation::Vertical => container("")
        .width(1.0)
        .height(d.vertical_height)
        .style(move |_| lintel_lib_iced::widget::container::Style {
          background: Some(lintel_lib_iced::Background::Color(line_color)),
          ..Default::default()
        })
        .into(),

      DividerOrientation::Horizontal => {
        let line = || {
          container("")
            .height(1.0)
            .width(Length::Fill)
            .style(move |_| lintel_lib_iced::widget::container::Style {
              background: Some(lintel_lib_iced::Background::Color(line_color)),
              ..Default::default()
            })
        };

        match d.label {
          None => line().into(),
          Some(label) => {
            let label_el = container(text(label).font(normal_font()).size(t.font_size_lg).color(t.text))
              .padding([0.0, t.padding_md]);

            let (left, right) = match d.align {
              TextAlign::Left => (false, true),
              TextAlign::Center => (true, true),
              TextAlign::Right => (true, false),
            };

            let mut items = Vec::new();
            if left {
              items.push(line().into());
            } else {
              // Leading spacer for left-aligned text.
              items.push(container("").width(t.padding_xs).into());
            }
            items.push(label_el.into());
            if right {
              items.push(line().into());
            }
            row(items).align_y(Alignment::Center).width(Length::Fill).into()
          }
        }
      }
    }
  }
}
