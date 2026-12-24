//! Ant Design [`Select`](https://ant.design/components/select-cn) built on
//! iced's [`pick_list`] with the Ant token control and dropdown menu theme.
//!
//! This covers single-select with the standard antd look. Searchable /
//! multi-select variants are intentionally built as separate higher-level
//! components later; the dropdown itself is the native iced overlay.

use std::fmt::Display;

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{container, pick_list, stack};
use lintel_lib_iced::{Background, Border, Color, Element, Length, Padding};

use crate::antd::input::InputStatus;
use crate::antd::tokens::AntTheme;
use crate::antd::util::Size;
use crate::mouse_area::MouseArea;

/// A single-select dropdown.
pub struct Select<'a, T, Message> {
  theme: AntTheme,
  options: Vec<T>,
  selected: Option<T>,
  placeholder: Option<String>,
  size: Size,
  status: InputStatus,
  disabled: bool,
  width: Length,
  on_select: Box<dyn Fn(T) -> Message + 'a>,
}

impl<'a, T, Message> Select<'a, T, Message>
where
  T: Clone + Eq + Display + 'static,
  Message: Clone + 'static,
{
  /// Creates a select.
  pub fn new(options: impl Into<Vec<T>>, selected: Option<T>, on_select: impl Fn(T) -> Message + 'a) -> Self {
    Self {
      theme: AntTheme::light(),
      options: options.into(),
      selected,
      placeholder: None,
      size: Size::Middle,
      status: InputStatus::Default,
      disabled: false,
      width: Length::Fill,
      on_select: Box::new(on_select),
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

  /// Sets the validation status.
  pub fn status(mut self, status: InputStatus) -> Self {
    self.status = status;
    self
  }

  /// Disables the select.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Sets the width.
  pub fn width(mut self, width: impl Into<Length>) -> Self {
    self.width = width.into();
    self
  }
}

impl<'a, T, Message> From<Select<'a, T, Message>> for Element<'a, Message>
where
  T: Clone + Eq + Display + 'static,
  Message: Clone + 'static,
{
  fn from(s: Select<'a, T, Message>) -> Self {
    let t = s.theme;
    let height = s.size.height(&t);
    let font_size = s.size.font_size(&t);
    let pad_x = s.size.padding_x(&t);
    let vertical_pad = ((height - font_size * 1.4) / 2.0).max(2.0);
    let disabled = s.disabled;

    let (idle_border, focus_border) = match s.status {
      InputStatus::Default => (t.border, t.color_primary),
      InputStatus::Error => (t.color_error, t.color_error),
      InputStatus::Warning => (t.color_warning, t.color_warning),
    };

    let pl = pick_list(s.options, s.selected, s.on_select)
      .placeholder(s.placeholder.unwrap_or_else(|| "Please select".to_string()))
      .width(s.width)
      .text_size(font_size)
      .font(normal_font())
      .padding(Padding {
        top: vertical_pad,
        right: pad_x + 18.0,
        bottom: vertical_pad,
        left: pad_x,
      })
      .style(move |_theme, status| {
        use pick_list::Status;
        let (border, text, placeholder, handle) = if disabled {
          (
            t.border_secondary,
            t.text_quaternary,
            t.text_quaternary,
            t.text_quaternary,
          )
        } else {
          match status {
            Status::Active => (idle_border, t.text, t.text_tertiary, t.text_tertiary),
            Status::Hovered => (
              if s.status == InputStatus::Default {
                t.color_primary_hover
              } else {
                focus_border
              },
              t.text,
              t.text_tertiary,
              t.color_primary_hover,
            ),
            Status::Opened { .. } => (focus_border, t.text, t.text_tertiary, t.color_primary),
          }
        };
        pick_list::Style {
          text_color: text,
          placeholder_color: placeholder,
          handle_color: handle,
          background: Background::Color(if disabled { t.fill_quaternary } else { t.bg_container }),
          border: Border {
            radius: t.radius.into(),
            width: 1.0,
            color: border,
          },
        }
      })
      .menu_style(move |_theme| lintel_lib_iced::widget::overlay::menu::Style {
        background: Background::Color(t.bg_elevated),
        border: Border {
          radius: t.radius_lg.into(),
          width: 1.0,
          color: t.border_secondary,
        },
        text_color: t.text,
        selected_text_color: t.color_primary,
        selected_background: Background::Color(t.color_primary_bg),
        shadow: t.shadow_elevated,
      });

    if disabled {
      let blocker: Element<'a, Message> = MouseArea::new(container("").width(Length::Fill).height(Length::Fill), None)
        .capture_clicks()
        .into();
      stack![pl, blocker].into()
    } else {
      pl.into()
    }
  }
}
