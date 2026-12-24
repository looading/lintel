//! Ant Design [`Slider`](https://ant.design/components/slider-cn) for `f64`
//! values (use `.step(1.0)` for integer-like behavior).

use std::ops::RangeInclusive;

use lintel_lib_iced::widget::{container, slider, stack};
use lintel_lib_iced::{Background, Border, Color, Element, Length};

use crate::antd::tokens::AntTheme;
use crate::mouse_area::MouseArea;

/// A themed slider.
pub struct Slider<'a, Message> {
  theme: AntTheme,
  range: RangeInclusive<f64>,
  value: f64,
  step: f64,
  disabled: bool,
  width: Length,
  on_change: Box<dyn Fn(f64) -> Message + 'a>,
}

impl<'a, Message: Clone + 'static> Slider<'a, Message> {
  /// Creates a slider over `range`.
  pub fn new(range: RangeInclusive<f64>, value: f64, on_change: impl Fn(f64) -> Message + 'a) -> Self {
    Self {
      theme: AntTheme::light(),
      range,
      value,
      step: 1.0,
      disabled: false,
      width: Length::Fill,
      on_change: Box::new(on_change),
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the step.
  pub fn step(mut self, step: f64) -> Self {
    self.step = step;
    self
  }

  /// Disables the slider.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Sets the width (defaults to fill).
  pub fn width(mut self, width: impl Into<Length>) -> Self {
    self.width = width.into();
    self
  }
}

impl<'a, Message: Clone + 'static> From<Slider<'a, Message>> for Element<'a, Message> {
  fn from(s: Slider<'a, Message>) -> Self {
    let t = s.theme;
    let value = s.value.clamp(*s.range.start(), *s.range.end());
    let disabled = s.disabled;

    let sl = slider(s.range, value, s.on_change)
      .step(s.step)
      .width(s.width)
      .style(move |_theme, status| {
        use slider::Status;
        let (filled, handle_border) = if disabled {
          (t.color_primary, t.text_quaternary)
        } else {
          match status {
            Status::Hovered | Status::Dragged => (t.color_primary_hover, t.color_primary_hover),
            Status::Active => (t.color_primary, t.color_primary),
          }
        };
        slider::Style {
          rail: slider::Rail {
            backgrounds: (Background::Color(filled), Background::Color(t.fill_secondary)),
            width: 4.0,
            border: Border {
              radius: 2.0.into(),
              width: 0.0,
              color: Color::TRANSPARENT,
            },
          },
          handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: Background::Color(t.bg_container),
            border_width: 2.0,
            border_color: handle_border,
          },
        }
      });

    if disabled {
      // Block pointer interaction with a capturing transparent layer.
      let blocker: Element<'a, Message> = MouseArea::new(container("").width(Length::Fill).height(Length::Fill), None)
        .capture_clicks()
        .into();
      stack![sl, blocker].into()
    } else {
      sl.into()
    }
  }
}
