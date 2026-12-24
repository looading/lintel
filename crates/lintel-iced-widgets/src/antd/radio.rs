//! Ant Design [`Radio`](https://ant.design/components/radio-cn) and
//! [`RadioGroup`](https://ant.design/components/radio-group-cn).
//!
//! Rows are native iced buttons (keyboard focus + activation) with a custom
//! SVG indicator that inherits the button's status color, so hover/checked/
//! disabled states match the token palette.

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, row, text};
use lintel_lib_iced::{Alignment, Border, Element, Padding};

use crate::antd::tokens::AntTheme;
use crate::antd::util::Size;
use crate::svg::{Handle, Style as SvgStyle, Svg};

const RADIO_UNCHECKED_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>"#;
const RADIO_CHECKED_SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="1.5"/><circle cx="8" cy="8" r="3.2" fill="currentColor"/></svg>"#;

fn radio_indicator(checked: bool, size: f32) -> Svg<'static> {
  let bytes = if checked {
    RADIO_CHECKED_SVG.as_bytes()
  } else {
    RADIO_UNCHECKED_SVG.as_bytes()
  };
  Svg::new(Handle::from_memory(bytes))
    .width(size)
    .height(size)
    .style(|_, _| SvgStyle::default())
    .inherit_text_color(true)
}

/// One radio option.
#[derive(Debug, Clone)]
pub struct RadioOption<V> {
  pub value: V,
  pub label: String,
  pub disabled: bool,
}

impl<V> RadioOption<V> {
  /// Creates an option.
  pub fn new(value: V, label: impl Into<String>) -> Self {
    Self {
      value,
      label: label.into(),
      disabled: false,
    }
  }

  /// Disables this option.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }
}

/// A group of mutually-exclusive radio options.
pub struct RadioGroup<'a, V, Message> {
  theme: AntTheme,
  options: Vec<RadioOption<V>>,
  selected: Option<V>,
  direction: crate::antd::space::SpaceDirection,
  size: Size,
  disabled: bool,
  on_change: Option<Box<dyn Fn(V) -> Message + 'a>>,
  _marker: std::marker::PhantomData<V>,
}

impl<'a, V: Copy + Eq + 'static, Message: Clone + 'static> RadioGroup<'a, V, Message> {
  /// Creates an empty radio group.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      options: Vec::new(),
      selected: None,
      direction: crate::antd::space::SpaceDirection::Vertical,
      size: Size::Middle,
      disabled: false,
      on_change: None,
      _marker: std::marker::PhantomData,
    }
  }

  /// Adds an option.
  pub fn option(mut self, option: RadioOption<V>) -> Self {
    self.options.push(option);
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

  /// Lays options out horizontally.
  pub fn horizontal(mut self) -> Self {
    self.direction = crate::antd::space::SpaceDirection::Horizontal;
    self
  }

  /// Lays options out vertically (default).
  pub fn vertical(mut self) -> Self {
    self.direction = crate::antd::space::SpaceDirection::Vertical;
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  /// Disables the whole group.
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

impl<'a, V: Copy + Eq + 'static, Message: Clone + 'static> Default for RadioGroup<'a, V, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, V: Copy + Eq + 'static, Message: Clone + 'static> From<RadioGroup<'a, V, Message>> for Element<'a, Message> {
  fn from(group: RadioGroup<'a, V, Message>) -> Self {
    let t = group.theme;
    let indicator_size = match group.size {
      Size::Small => 14.0,
      Size::Middle => 16.0,
      Size::Large => 18.0,
    };
    let font_size = group.size.font_size(&t);
    let gap = match group.direction {
      crate::antd::space::SpaceDirection::Horizontal => t.margin_lg,
      crate::antd::space::SpaceDirection::Vertical => t.margin_sm,
    };

    let mut items: Vec<Element<'a, Message>> = Vec::new();

    for opt in group.options {
      let checked = group.selected.as_ref() == Some(&opt.value);
      let is_disabled = group.disabled || opt.disabled;

      let label_color = if is_disabled { t.text_quaternary } else { t.text };

      let content = row![
        radio_indicator(checked, indicator_size),
        text(opt.label).font(normal_font()).size(font_size).color(label_color)
      ]
      .spacing(8.0)
      .align_y(Alignment::Center);

      let indicator_idle = if is_disabled {
        t.text_quaternary
      } else if checked {
        t.color_primary
      } else {
        t.border
      };

      let mut btn = iced_button(content)
        .padding(Padding {
          top: 2.0,
          right: 4.0,
          bottom: 2.0,
          left: 0.0,
        })
        .style(move |_theme, status| {
          use lintel_lib_iced::widget::button::Status;
          let color = if is_disabled {
            t.text_quaternary
          } else {
            match status {
              Status::Hovered | Status::Pressed => {
                if checked {
                  t.color_primary_hover
                } else {
                  t.color_primary_hover
                }
              }
              Status::Active => indicator_idle,
              Status::Disabled => t.text_quaternary,
            }
          };
          iced_button::Style {
            background: None,
            text_color: color,
            border: Border::default(),
            ..Default::default()
          }
        });

      if !is_disabled {
        if let Some(f) = &group.on_change {
          let msg = f(opt.value);
          btn = btn.on_press(msg);
        }
      }
      items.push(btn.into());
    }

    match group.direction {
      crate::antd::space::SpaceDirection::Horizontal => lintel_lib_iced::widget::row(items)
        .spacing(gap)
        .align_y(Alignment::Center)
        .into(),
      crate::antd::space::SpaceDirection::Vertical => lintel_lib_iced::widget::column(items)
        .spacing(gap)
        .align_x(Alignment::Start)
        .into(),
    }
  }
}
