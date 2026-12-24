//! Ant Design [`Tooltip`](https://ant.design/components/tooltip-cn).
//!
//! Wraps iced's tooltip overlay with the dark spotlight token and a slightly
//! longer open delay than the web default to avoid flicker on desktop.

use std::time::Duration;

use lintel_lib_iced::widget::{container, text};
use lintel_lib_iced::{Background, Border, Color, Element};

use crate::antd::tokens::AntTheme;

/// Tooltip placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipPlacement {
  Top,
  Bottom,
  Left,
  Right,
  #[default]
  TopStart,
}

impl TooltipPlacement {
  fn into_iced(self) -> lintel_lib_iced::widget::tooltip::Position {
    use lintel_lib_iced::widget::tooltip::Position;
    match self {
      TooltipPlacement::Top => Position::Top,
      TooltipPlacement::Bottom => Position::Bottom,
      TooltipPlacement::Left => Position::Left,
      TooltipPlacement::Right => Position::Right,
      TooltipPlacement::TopStart => Position::Top,
    }
  }
}

/// A tooltip.
pub struct Tooltip<'a, Message> {
  theme: AntTheme,
  label: String,
  content: Option<Element<'a, Message>>,
  placement: TooltipPlacement,
  delay: Duration,
}

impl<'a, Message: Clone + 'static> Tooltip<'a, Message> {
  /// Creates a tooltip wrapping `content`.
  pub fn new(label: impl Into<String>, content: impl Into<Element<'a, Message>>) -> Self {
    Self {
      theme: AntTheme::light(),
      label: label.into(),
      content: Some(content.into()),
      placement: TooltipPlacement::Top,
      delay: Duration::from_millis(200),
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets placement.
  pub fn placement(mut self, placement: TooltipPlacement) -> Self {
    self.placement = placement;
    self
  }

  /// Sets the open delay.
  pub fn delay(mut self, delay: Duration) -> Self {
    self.delay = delay;
    self
  }
}

impl<'a, Message: Clone + 'static> From<Tooltip<'a, Message>> for Element<'a, Message> {
  fn from(t: Tooltip<'a, Message>) -> Self {
    let theme = t.theme;
    let label = t.label;
    let content = t.content.expect("Tooltip requires content");

    let tip = container(text(label).size(12.0).color(Color::WHITE))
      .padding([6.0, 8.0])
      .style(move |_| container::Style {
        background: Some(Background::Color(theme.bg_spotlight)),
        border: Border {
          radius: theme.radius_sm.into(),
          width: 0.0,
          color: Color::TRANSPARENT,
        },
        ..Default::default()
      });

    lintel_lib_iced::widget::tooltip::Tooltip::new(content, tip, t.placement.into_iced())
      .gap(6.0)
      .padding(0.0)
      .delay(t.delay)
      .into()
  }
}

/// Convenience: attach a tooltip to an element.
pub fn tooltip<'a, Message: Clone + 'static>(
  label: impl Into<String>,
  content: impl Into<Element<'a, Message>>,
) -> Tooltip<'a, Message> {
  Tooltip::new(label, content)
}
