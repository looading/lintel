//! Ant Design [`Segmented`](https://ant.design/components/segmented-cn).

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length};

use crate::antd::tokens::AntTheme;
use crate::antd::util::Size;

/// A segmented control.
pub struct Segmented<'a, V, Message> {
  theme: AntTheme,
  options: Vec<(V, String)>,
  selected: Option<V>,
  size: Size,
  disabled: bool,
  on_change: Option<Box<dyn Fn(V) -> Message + 'a>>,
  _marker: std::marker::PhantomData<V>,
}

impl<'a, V: Copy + Eq + 'static, Message: Clone + 'static> Segmented<'a, V, Message> {
  /// Creates an empty segmented control.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      options: Vec::new(),
      selected: None,
      size: Size::Middle,
      disabled: false,
      on_change: None,
      _marker: std::marker::PhantomData,
    }
  }

  /// Adds an option.
  pub fn option(mut self, value: V, label: impl Into<String>) -> Self {
    self.options.push((value, label.into()));
    self
  }

  /// Sets the selected value.
  pub fn selected(mut self, value: Option<V>) -> Self {
    self.selected = value;
    self
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  /// Disables the control.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Sets the change callback.
  pub fn on_change(mut self, f: impl Fn(V) -> Message + 'a) -> Self {
    self.on_change = Some(Box::new(f));
    self
  }
}

impl<'a, V: Copy + Eq + 'static, Message: Clone + 'static> Default for Segmented<'a, V, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, V: Copy + Eq + 'static, Message: Clone + 'static> From<Segmented<'a, V, Message>> for Element<'a, Message> {
  fn from(seg: Segmented<'a, V, Message>) -> Self {
    let t = seg.theme;
    let height = seg.size.height(&t);
    let font_size = seg.size.font_size(&t);
    let pad_x = match seg.size {
      Size::Small => 8.0,
      Size::Middle => 12.0,
      Size::Large => 16.0,
    };

    let mut buttons: Vec<Element<'a, Message>> = Vec::new();
    for (value, label) in seg.options {
      let active = seg.selected.as_ref() == Some(&value);
      let label_color = if seg.disabled {
        t.text_quaternary
      } else if active {
        t.text
      } else {
        t.text_secondary
      };

      let btn_content = container(text(label).font(normal_font()).size(font_size).color(label_color))
        .height(Length::Fill)
        .align_y(lintel_lib_iced::alignment::Vertical::Center);

      let mut btn = iced_button(btn_content)
        .height(height - 4.0)
        .padding(lintel_lib_iced::Padding {
          top: 0.0,
          right: pad_x,
          bottom: 0.0,
          left: pad_x,
        })
        .style(move |_theme, status| {
          use lintel_lib_iced::widget::button::Status;
          let hovered = matches!(status, Status::Hovered | Status::Pressed);
          let bg = if active {
            t.bg_elevated
          } else if hovered && !seg.disabled {
            t.fill_tertiary
          } else {
            Color::TRANSPARENT
          };
          iced_button::Style {
            background: Some(Background::Color(bg)),
            text_color: label_color,
            border: Border {
              radius: t.radius_sm.into(),
              width: 0.0,
              color: Color::TRANSPARENT,
            },
            shadow: if active { t.shadow } else { Default::default() },
            ..Default::default()
          }
        });

      if !seg.disabled {
        if let Some(f) = &seg.on_change {
          btn = btn.on_press(f(value));
        }
      }
      buttons.push(btn.into());
    }

    let track = container(row(buttons).spacing(2.0).align_y(Alignment::Center))
      .height(height)
      .padding(2.0)
      .style(move |_| container::Style {
        background: Some(Background::Color(if seg.disabled {
          t.fill_quaternary
        } else {
          t.fill_secondary
        })),
        border: Border {
          radius: t.radius.into(),
          width: 0.0,
          color: Color::TRANSPARENT,
        },
        ..Default::default()
      });

    track.into()
  }
}
