//! Ant Design [`InputNumber`](https://ant.design/components/input-number-cn).
//!
//! Built on top of [`Input`]: the text field owns the token styling/focus
//! behavior, and a stacked up/down stepper cluster is supplied as the suffix.

use lintel_lib_iced::widget::{button as iced_button, column};
use lintel_lib_iced::{Border, Element, Padding};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::input::{Input, InputStatus};
use crate::antd::tokens::AntTheme;
use crate::antd::util::Size;

/// A numeric input with optional steppers.
pub struct InputNumber<'a, Message> {
  theme: AntTheme,
  value: f64,
  min: Option<f64>,
  max: Option<f64>,
  step: f64,
  precision: Option<usize>,
  size: Size,
  status: InputStatus,
  disabled: bool,
  controls: bool,
  on_change: Box<dyn Fn(f64) -> Message + 'a>,
}

impl<'a, Message: Clone + 'static> InputNumber<'a, Message> {
  /// Creates an input number.
  pub fn new(value: f64, on_change: impl Fn(f64) -> Message + 'a) -> Self {
    Self {
      theme: AntTheme::light(),
      value,
      min: None,
      max: None,
      step: 1.0,
      precision: None,
      size: Size::Middle,
      status: InputStatus::Default,
      disabled: false,
      controls: true,
      on_change: Box::new(on_change),
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the allowed range.
  pub fn range(mut self, min: f64, max: f64) -> Self {
    self.min = Some(min);
    self.max = Some(max);
    self
  }

  /// Sets the step.
  pub fn step(mut self, step: f64) -> Self {
    self.step = step;
    self
  }

  /// Fixes the number of decimal places shown.
  pub fn precision(mut self, precision: usize) -> Self {
    self.precision = Some(precision);
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  /// Sets the status.
  pub fn status(mut self, status: InputStatus) -> Self {
    self.status = status;
    self
  }

  /// Disables the control.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Toggles the stepper buttons.
  pub fn controls(mut self, controls: bool) -> Self {
    self.controls = controls;
    self
  }

  fn clamp(&self, v: f64) -> f64 {
    let mut v = v;
    if let Some(min) = self.min {
      v = v.max(min);
    }
    if let Some(max) = self.max {
      v = v.min(max);
    }
    v
  }

  fn format(&self, v: f64) -> String {
    match self.precision {
      Some(p) => format!("{v:.p$}"),
      None => {
        // Trim trailing zeros for whole/decimal values.
        let s = format!("{v}");
        s
      }
    }
  }
}

impl<'a, Message: Clone + 'static> From<InputNumber<'a, Message>> for Element<'a, Message> {
  fn from(n: InputNumber<'a, Message>) -> Self {
    let t = n.theme;
    let value = n.value;
    let step = n.step;
    let controls = n.controls;
    let disabled = n.disabled;

    // Build stepper messages before moving the callback into the text closure.
    let steppers: Option<Element<'a, Message>> = if controls && !disabled {
      let up_value = n.clamp(value + step);
      let down_value = n.clamp(value - step);
      let up_msg = (n.on_change)(up_value);
      let down_msg = (n.on_change)(down_value);

      let make_btn = |icon: Icon, msg: Message| {
        iced_button(crate::antd::util::fill_center(icon_inherit(icon, 12.0)))
          .padding(Padding::ZERO)
          .width(20.0)
          .height(13.0)
          .style(move |_theme, _status| iced_button::Style {
            background: None,
            text_color: t.text_tertiary,
            border: Border::default(),
            ..Default::default()
          })
          .on_press(msg)
      };

      let cluster = column![make_btn(Icon::CaretUp, up_msg), make_btn(Icon::CaretDown, down_msg),].spacing(0.0);
      Some(cluster.into())
    } else {
      None
    };

    let formatted = n.format(value);
    let on_change = n.on_change;

    let mut input = Input::new(formatted, move |text: String| {
      if let Ok(parsed) = text.parse::<f64>() {
        on_change(parsed)
      } else {
        // Keep the previous value; the host re-renders the derived text.
        on_change(value)
      }
    })
    .theme(t)
    .size(n.size)
    .status(n.status)
    .disabled(disabled)
    .width(lintel_lib_iced::Length::Fill);

    if let Some(steppers) = steppers {
      input = input.suffix(steppers);
    }

    input.into()
  }
}
