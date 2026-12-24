//! Ant Design [`Badge`](https://ant.design/components/badge-cn): count pills,
//! dots and status dots.

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::antd::tokens::{AntTheme, StatusKind};

/// Badge status for the standalone status dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeStatus {
  #[default]
  Success,
  Processing,
  Error,
  Warning,
  Default,
}

impl BadgeStatus {
  fn color(self, t: &AntTheme) -> Color {
    match self {
      BadgeStatus::Success => t.color_success,
      BadgeStatus::Processing => t.color_primary,
      BadgeStatus::Error => t.color_error,
      BadgeStatus::Warning => t.color_warning,
      BadgeStatus::Default => t.text_quaternary,
    }
  }
}

/// A count/dot badge anchored to arbitrary content.
pub struct Badge<'a, Message> {
  theme: AntTheme,
  anchor: Option<Element<'a, Message>>,
  count: i64,
  overflow: i64,
  dot: bool,
  color: Option<Color>,
  show_zero: bool,
  offset: (f32, f32),
}

impl<'a, Message> Badge<'a, Message> {
  /// Wraps `anchor` with a badge.
  pub fn new(anchor: impl Into<Element<'a, Message>>) -> Self {
    Self {
      theme: AntTheme::light(),
      anchor: Some(anchor.into()),
      count: 0,
      overflow: 99,
      dot: false,
      color: None,
      show_zero: false,
      offset: (0.0, 0.0),
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the count.
  pub fn count(mut self, count: i64) -> Self {
    self.count = count;
    self
  }

  /// Sets the overflow threshold (defaults to 99 → "99+").
  pub fn overflow_count(mut self, overflow: i64) -> Self {
    self.overflow = overflow;
    self
  }

  /// Renders a plain dot instead of a count.
  pub fn dot(mut self, dot: bool) -> Self {
    self.dot = dot;
    self
  }

  /// Overrides the badge color.
  pub fn color(mut self, color: Color) -> Self {
    self.color = Some(color);
    self
  }

  /// Shows the badge even when the count is zero.
  pub fn show_zero(mut self, show: bool) -> Self {
    self.show_zero = show;
    self
  }

  /// Adds an offset `(x, y)` in pixels to the badge position.
  pub fn offset(mut self, x: f32, y: f32) -> Self {
    self.offset = (x, y);
    self
  }
}

impl<'a, Message: 'a> From<Badge<'a, Message>> for Element<'a, Message> {
  fn from(b: Badge<'a, Message>) -> Self {
    let t = b.theme;
    let badge_color = b.color.unwrap_or(t.color_error);
    let anchor = b.anchor.expect("Badge requires an anchor");

    let show = b.dot || b.count > 0 || (b.show_zero && b.count == 0);
    if !show {
      return anchor;
    }

    let badge: Element<'a, Message> = if b.dot {
      container("")
        .width(6.0)
        .height(6.0)
        .style(move |_| container::Style {
          background: Some(Background::Color(badge_color)),
          border: Border {
            radius: 3.0.into(),
            width: 1.5,
            color: t.bg_container,
          },
          ..Default::default()
        })
        .into()
    } else {
      let label = if b.count > b.overflow {
        format!("{}+", b.overflow)
      } else {
        b.count.to_string()
      };
      // antd count badge: height 20, min-width 20, font 12, fully round.
      let width = (4.0 + label.len() as f32 * 7.0).max(20.0);
      container(
        text(label)
          .font(normal_font())
          .size(12.0)
          .color(Color::WHITE)
          .line_height(1.0),
      )
      .width(width)
      .height(20.0)
      .align_x(lintel_lib_iced::alignment::Horizontal::Center)
      .align_y(lintel_lib_iced::alignment::Vertical::Center)
      .style(move |_| container::Style {
        background: Some(Background::Color(badge_color)),
        border: Border {
          radius: 10.0.into(),
          width: 1.0,
          color: t.bg_container,
        },
        ..Default::default()
      })
      .into()
    };

    // Position the badge at the top-end corner. The alignment layer is
    // transparent and does not capture events outside the badge.
    let layer = container(badge)
      .width(Length::Fill)
      .height(Length::Fill)
      .align_x(lintel_lib_iced::alignment::Horizontal::Right)
      .align_y(lintel_lib_iced::alignment::Vertical::Top)
      .padding(Padding {
        top: b.offset.1,
        right: b.offset.0,
        bottom: 0.0,
        left: 0.0,
      });

    lintel_lib_iced::widget::stack![anchor, layer].into()
  }
}

/// A status dot with optional label (antd `<Badge status="..." text="..."/>`).
pub struct StatusBadge<'a, Message> {
  theme: AntTheme,
  status: BadgeStatus,
  text: Option<String>,
  _marker: std::marker::PhantomData<&'a Message>,
}

impl<'a, Message> StatusBadge<'a, Message> {
  /// Creates a status badge.
  pub fn new(status: BadgeStatus) -> Self {
    Self {
      theme: AntTheme::light(),
      status,
      text: None,
      _marker: std::marker::PhantomData,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the label.
  pub fn text(mut self, text: impl Into<String>) -> Self {
    self.text = Some(text.into());
    self
  }
}

impl<'a, Message> From<StatusBadge<'a, Message>> for Element<'a, Message> {
  fn from(b: StatusBadge<'a, Message>) -> Self {
    let t = b.theme;
    let color = b.status.color(&t);
    let dot = container("").width(8.0).height(8.0).style(move |_| container::Style {
      background: Some(Background::Color(color)),
      border: Border {
        radius: 4.0.into(),
        width: 0.0,
        color: Color::TRANSPARENT,
      },
      ..Default::default()
    });

    let mut r = row![dot].spacing(8.0).align_y(Alignment::Center);
    if let Some(label) = b.text {
      r = r.push(text(label).font(normal_font()).size(t.font_size).color(t.text));
    }
    r.into()
  }
}

/// Re-exported for convenience.
pub fn status_kind_color(t: &AntTheme, kind: StatusKind) -> Color {
  t.status(kind)
}
