//! Ant Design [`Switch`](https://ant.design/components/switch-cn).

use lintel_lib_iced::widget::toggler;
use lintel_lib_iced::{Background, Color, Element};

use crate::antd::tokens::AntTheme;

/// Switch size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchSize {
  /// 28×16.
  Small,
  /// 44×22.
  #[default]
  Default,
}

/// A toggle switch.
pub struct Switch<'a, Message> {
  theme: AntTheme,
  toggled: bool,
  disabled: bool,
  size: SwitchSize,
  label: Option<String>,
  on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
}

impl<'a, Message: Clone + 'static> Switch<'a, Message> {
  /// Creates a switch.
  pub fn new(toggled: bool) -> Self {
    Self {
      theme: AntTheme::light(),
      toggled,
      disabled: false,
      size: SwitchSize::Default,
      label: None,
      on_toggle: None,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: SwitchSize) -> Self {
    self.size = size;
    self
  }

  /// Adds a label next to the switch.
  pub fn label(mut self, label: impl Into<String>) -> Self {
    self.label = Some(label.into());
    self
  }

  /// Disables the switch.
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

impl<'a, Message: Clone + 'static> From<Switch<'a, Message>> for Element<'a, Message> {
  fn from(s: Switch<'a, Message>) -> Self {
    let t = s.theme;
    let track_h = match s.size {
      SwitchSize::Small => 16.0,
      SwitchSize::Default => 22.0,
    };

    let mut tg = toggler::Toggler::new(s.toggled)
      .size(track_h)
      .text_size(t.font_size)
      .style(move |_theme, status| {
        use toggler::Status;
        let (is_on, hovered, disabled) = match status {
          Status::Active { is_toggled } => (is_toggled, false, false),
          Status::Hovered { is_toggled } => (is_toggled, true, false),
          Status::Disabled { is_toggled } => (is_toggled, false, true),
        };

        let track = if disabled {
          if is_on {
            Color {
              r: t.color_primary.r,
              g: t.color_primary.g,
              b: t.color_primary.b,
              a: 0.4,
            }
          } else {
            t.fill
          }
        } else if is_on {
          if hovered {
            t.color_primary_hover
          } else {
            t.color_primary
          }
        } else if hovered {
          t.text_tertiary
        } else {
          t.text_quaternary
        };

        toggler::Style {
          background: Background::Color(track),
          background_border_width: 0.0,
          background_border_color: Color::TRANSPARENT,
          foreground: Background::Color(Color::WHITE),
          foreground_border_width: 0.0,
          foreground_border_color: Color::TRANSPARENT,
          text_color: Some(t.text),
          border_radius: None,
          padding_ratio: 0.1,
        }
      });

    if let Some(label) = s.label {
      tg = tg.label(label);
    }
    if s.disabled {
      tg = tg.on_toggle_maybe(None::<fn(bool) -> Message>);
    } else if let Some(f) = s.on_toggle {
      tg = tg.on_toggle(move |v| f(v));
    }
    tg.into()
  }
}
