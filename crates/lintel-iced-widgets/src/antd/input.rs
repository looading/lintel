//! Ant Design [`Input`](https://ant.design/components/input-cn).
//!
//! Focus/hover borders are driven by iced's [`text_input::Status`] so the
//! focus ring stays correct. Prefix/suffix/clear/password adornments are
//! overlaid in a [`stack`]; the text padding reserves their space.

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, container, stack, text_input};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::tokens::AntTheme;
use crate::antd::util::Size;

/// Validation/status state of an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputStatus {
  #[default]
  Default,
  Error,
  Warning,
}

/// A text input.
pub struct Input<'a, Message> {
  theme: AntTheme,
  value: String,
  placeholder: Option<String>,
  on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
  on_submit: Option<Message>,
  size: Size,
  status: InputStatus,
  disabled: bool,
  secure: bool,
  revealed: bool,
  prefix: Option<Element<'a, Message>>,
  suffix: Option<Element<'a, Message>>,
  clearable: bool,
  on_toggle_reveal: Option<Message>,
  width: Option<Length>,
}

impl<'a, Message: Clone + 'static> Input<'a, Message> {
  /// Creates an input bound to `value`; `on_input` receives new text.
  pub fn new(value: impl Into<String>, on_input: impl Fn(String) -> Message + 'a) -> Self {
    Self {
      theme: AntTheme::light(),
      value: value.into(),
      placeholder: None,
      on_input: Some(Box::new(on_input)),
      on_submit: None,
      size: Size::Middle,
      status: InputStatus::Default,
      disabled: false,
      secure: false,
      revealed: false,
      prefix: None,
      suffix: None,
      clearable: false,
      on_toggle_reveal: None,
      width: None,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the placeholder.
  pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
    self.placeholder = Some(placeholder.into());
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  /// Sets the status (error/warning).
  pub fn status(mut self, status: InputStatus) -> Self {
    self.status = status;
    self
  }

  /// Disables the input.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Masks the value (password field).
  pub fn secure(mut self, secure: bool) -> Self {
    self.secure = secure;
    self
  }

  /// Sets whether the masked value is currently revealed.
  pub fn revealed(mut self, revealed: bool) -> Self {
    self.revealed = revealed;
    self
  }

  /// Message sent when the eye toggle is clicked.
  pub fn on_toggle_reveal(mut self, message: Message) -> Self {
    self.on_toggle_reveal = Some(message);
    self
  }

  /// Adds a prefix element.
  pub fn prefix(mut self, prefix: impl Into<Element<'a, Message>>) -> Self {
    self.prefix = Some(prefix.into());
    self
  }

  /// Adds a suffix element.
  pub fn suffix(mut self, suffix: impl Into<Element<'a, Message>>) -> Self {
    self.suffix = Some(suffix.into());
    self
  }

  /// Shows a clear button when the value is non-empty.
  pub fn clearable(mut self, clearable: bool) -> Self {
    self.clearable = clearable;
    self
  }

  /// Sets the submit message (Enter).
  pub fn on_submit(mut self, message: Message) -> Self {
    self.on_submit = Some(message);
    self
  }

  /// Sets the width.
  pub fn width(mut self, width: impl Into<Length>) -> Self {
    self.width = Some(width.into());
    self
  }

  fn status_colors(&self) -> (Color, Color) {
    let t = &self.theme;
    match self.status {
      InputStatus::Default => (t.border, t.color_primary),
      InputStatus::Error => (t.color_error, t.color_error),
      InputStatus::Warning => (t.color_warning, t.color_warning),
    }
  }
}

impl<'a, Message: Clone + 'static> From<Input<'a, Message>> for Element<'a, Message> {
  fn from(input: Input<'a, Message>) -> Self {
    let t = input.theme;
    let height = input.size.height(&t);
    let font_size = input.size.font_size(&t);
    let radius = t.radius;
    let (idle_border, focus_border) = input.status_colors();

    let has_prefix = input.prefix.is_some();
    let show_clear = input.clearable && !input.value.is_empty();
    let show_eye = input.secure;
    let trailing_icons = (usize::from(show_clear)) + usize::from(show_eye);
    let has_suffix = input.suffix.is_some() || trailing_icons > 0;

    // Horizontal text padding reserving adornment space.
    let pad_x = input.size.padding_x(&t);
    let left_pad = if has_prefix { pad_x + 16.0 + 6.0 } else { pad_x };
    let right_pad = if has_suffix {
      pad_x + trailing_icons as f32 * 20.0 + if input.suffix.is_some() { 22.0 } else { 0.0 }
    } else {
      pad_x
    };
    let vertical_pad = ((height - font_size * 1.4) / 2.0).max(2.0);

    // Produce the clear message from the retained input callback before the
    // closure is moved into the text input.
    let clear_message = input.on_input.as_ref().map(|f| f(String::new()));

    let mut ti = text_input(input.placeholder.as_deref().unwrap_or(""), &input.value)
      .font(normal_font())
      .size(font_size)
      .padding(Padding {
        top: vertical_pad,
        right: right_pad,
        bottom: vertical_pad,
        left: left_pad,
      })
      .secure(input.secure && !input.revealed)
      .style(move |_theme, status| {
        let (border_color, bg, text_color, placeholder) = match status {
          text_input::Status::Disabled => (
            t.border_secondary,
            t.fill_quaternary,
            t.text_quaternary,
            t.text_quaternary,
          ),
          text_input::Status::Focused { .. } => (focus_border, t.bg_container, t.text, t.text_tertiary),
          text_input::Status::Hovered => (
            if input.status == InputStatus::Default {
              t.color_primary_hover
            } else {
              focus_border
            },
            t.bg_container,
            t.text,
            t.text_tertiary,
          ),
          text_input::Status::Active => (idle_border, t.bg_container, t.text, t.text_tertiary),
        };
        text_input::Style {
          background: Background::Color(bg),
          border: Border {
            radius: radius.into(),
            width: if matches!(status, text_input::Status::Focused { .. }) {
              1.5
            } else {
              1.0
            },
            color: border_color,
          },
          icon: t.text_tertiary,
          placeholder,
          value: text_color,
          selection: t.color_primary_bg_hover,
        }
      });

    if let Some(on_input) = input.on_input {
      ti = ti.on_input(move |value| on_input(value));
    }
    if let Some(msg) = input.on_submit {
      ti = ti.on_submit(msg);
    }
    if input.disabled {
      ti = ti.on_input_maybe(None::<fn(String) -> Message>);
    }
    if let Some(w) = input.width {
      ti = ti.width(w);
    }

    let mut layers: Vec<Element<'a, Message>> = vec![ti.into()];

    // Prefix layer.
    if let Some(prefix) = input.prefix {
      let layer = container(prefix)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Start)
        .align_y(Alignment::Center)
        .padding(Padding {
          top: 0.0,
          right: 0.0,
          bottom: 0.0,
          left: pad_x,
        });
      layers.push(layer.into());
    }

    // Suffix cluster.
    if has_suffix {
      let mut cluster: Vec<Element<'a, Message>> = Vec::new();
      if show_clear {
        let clear = iced_button(crate::antd::util::fill_center(icon_inherit(Icon::CloseCircle, 14.0)))
          .padding(Padding::ZERO)
          .width(18.0)
          .height(18.0)
          .style(move |_theme, _status| iced_button::Style {
            background: None,
            text_color: t.text_quaternary,
            border: Border::default(),
            ..Default::default()
          });
        let clear = if let Some(msg) = clear_message {
          clear.on_press(msg)
        } else {
          clear
        };
        cluster.push(clear.into());
      }
      if show_eye {
        let eye_icon = if input.revealed { Icon::EyeInvisible } else { Icon::Eye };
        let eye = iced_button(crate::antd::util::fill_center(icon_inherit(eye_icon, 16.0)))
          .padding(Padding::ZERO)
          .width(20.0)
          .height(20.0)
          .style(move |_theme, _status| iced_button::Style {
            background: None,
            text_color: t.text_tertiary,
            border: Border::default(),
            ..Default::default()
          });
        let eye = if let Some(msg) = input.on_toggle_reveal {
          eye.on_press(msg)
        } else {
          eye
        };
        cluster.push(eye.into());
      }
      if let Some(suffix) = input.suffix {
        cluster.push(suffix);
      }
      let cluster = lintel_lib_iced::widget::row(cluster)
        .spacing(4.0)
        .align_y(Alignment::Center);
      let layer = container(cluster)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::End)
        .align_y(Alignment::Center)
        .padding(Padding {
          top: 0.0,
          right: pad_x,
          bottom: 0.0,
          left: 0.0,
        });
      layers.push(layer.into());
    }

    let mut el: Element<'a, Message> = stack(layers).into();
    if input.width.is_some() {
      // Width already applied to the text input; stack fills the same width.
    }
    el
  }
}
