//! Ant Design [`Checkbox`](https://ant.design/components/checkbox-cn).

use lintel_lib_iced::widget::checkbox as iced_checkbox;
use lintel_lib_iced::{Background, Border, Color, Element};

use crate::antd::tokens::AntTheme;
use crate::antd::util::Size;

/// A styled checkbox.
pub struct Checkbox<'a, Message> {
  theme: AntTheme,
  label: Option<String>,
  checked: bool,
  disabled: bool,
  size: Size,
  on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
}

impl<'a, Message: Clone + 'static> Checkbox<'a, Message> {
  /// Creates a checkbox.
  pub fn new(checked: bool) -> Self {
    Self {
      theme: AntTheme::light(),
      label: None,
      checked,
      disabled: false,
      size: Size::Middle,
      on_toggle: None,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the label.
  pub fn label(mut self, label: impl Into<String>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  /// Disables the checkbox.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Sets the toggle callback.
  pub fn on_toggle(mut self, f: impl Fn(bool) -> Message + 'a) -> Self {
    self.on_toggle = Some(Box::new(f));
    self
  }
}

impl<'a, Message: Clone + 'static> From<Checkbox<'a, Message>> for Element<'a, Message> {
  fn from(c: Checkbox<'a, Message>) -> Self {
    let t = c.theme;
    let box_size = match c.size {
      Size::Small => 14.0,
      Size::Middle => 16.0,
      Size::Large => 18.0,
    };
    let font_size = c.size.font_size(&t);

    let mut cb = iced_checkbox::Checkbox::new(c.checked)
      .size(box_size)
      .text_size(font_size)
      .style(move |_theme, status| {
        use iced_checkbox::Status;
        let is_checked = match status {
          Status::Active { is_checked } | Status::Hovered { is_checked } | Status::Disabled { is_checked } => {
            is_checked
          }
        };
        let hovered = matches!(status, Status::Hovered { .. });
        let disabled = matches!(status, Status::Disabled { .. });

        if disabled {
          return iced_checkbox::Style {
            background: Background::Color(if is_checked {
              Color {
                r: t.color_primary.r,
                g: t.color_primary.g,
                b: t.color_primary.b,
                a: 0.4,
              }
            } else {
              t.fill_quaternary
            }),
            icon_color: Color::WHITE,
            border: Border {
              radius: t.radius_sm.into(),
              width: 1.0,
              color: t.border_secondary,
            },
            text_color: Some(t.text_quaternary),
          };
        }

        if is_checked {
          let bg = if hovered {
            t.color_primary_hover
          } else {
            t.color_primary
          };
          iced_checkbox::Style {
            background: Background::Color(bg),
            icon_color: Color::WHITE,
            border: Border {
              radius: t.radius_sm.into(),
              width: 1.0,
              color: bg,
            },
            text_color: Some(t.text),
          }
        } else {
          let border = if hovered { t.color_primary_hover } else { t.border };
          iced_checkbox::Style {
            background: Background::Color(t.bg_container),
            icon_color: Color::TRANSPARENT,
            border: Border {
              radius: t.radius_sm.into(),
              width: 1.0,
              color: border,
            },
            text_color: Some(t.text),
          }
        }
      });

    if let Some(label) = c.label {
      cb = cb.label(label);
    }
    if c.disabled {
      cb = cb.on_toggle_maybe(None::<fn(bool) -> Message>);
    } else if let Some(f) = c.on_toggle {
      cb = cb.on_toggle(move |v| f(v));
    }
    cb.into()
  }
}
