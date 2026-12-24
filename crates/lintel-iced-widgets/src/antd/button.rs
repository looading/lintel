//! Ant Design [`Button`](https://ant.design/components/button-cn) — variants,
//! sizes, danger state, loading and icons.
//!
//! The component is a thin, fully themed builder over iced's native
//! [`button`], so keyboard focus, activation and accessibility keep working.

use lintel_lib_iced::widget::{button as iced_button, container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Fill, Length, Padding, Shadow};
use lintel_lib_iced::{normal_font, widget::button::Status};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::spin::Spin;
use crate::antd::tokens::AntTheme;
use crate::antd::util::{Size, control_line_height};

/// Visual variant of an Ant Design button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
  /// `type="primary"` — filled brand color.
  Primary,
  /// Default outlined button.
  #[default]
  Default,
  /// `type="dashed"` — dashed outline (rendered with the token border because
  /// iced's [`Border`] has no dash pattern).
  Dashed,
  /// `type="text"` — borderless, fills on hover.
  Text,
  /// `type="link"` — brand-colored link.
  Link,
}

/// Button shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonShape {
  /// `borderRadius` (6px).
  #[default]
  Default,
  /// Fully rounded ends (`shape="round"`).
  Round,
  /// Circle — typically used with a single icon (`shape="circle"`).
  Circle,
}

/// Copyable subset of button state needed by the style closure.
#[derive(Debug, Clone, Copy)]
struct StyleSpec {
  theme: AntTheme,
  variant: ButtonVariant,
  danger: bool,
}

impl StyleSpec {
  fn palette(self, status: Status) -> ButtonPalette {
    let t = self.theme;
    let danger = self.danger;
    let primary = if danger { t.color_error } else { t.color_primary };
    let primary_hover = if danger {
      t.color_error_hover
    } else {
      t.color_primary_hover
    };
    let primary_active = if danger {
      t.color_error_active
    } else {
      t.color_primary_active
    };

    let disabled_text = t.text_quaternary;
    let disabled_bg = t.fill_quaternary;
    let disabled_border = t.border_secondary;

    match (self.variant, status) {
      (_, Status::Disabled) => match self.variant {
        ButtonVariant::Primary => ButtonPalette {
          bg: Some(Color { a: 0.45, ..primary }),
          text: Color::WHITE,
          border: Color::TRANSPARENT,
          shadow: Shadow::default(),
          border_width: 0.0,
        },
        ButtonVariant::Link | ButtonVariant::Text => ButtonPalette {
          bg: None,
          text: disabled_text,
          border: Color::TRANSPARENT,
          shadow: Shadow::default(),
          border_width: 0.0,
        },
        _ => ButtonPalette {
          bg: Some(disabled_bg),
          text: disabled_text,
          border: disabled_border,
          shadow: Shadow::default(),
          border_width: 1.0,
        },
      },

      (ButtonVariant::Primary, Status::Active) => ButtonPalette {
        bg: Some(primary),
        text: t.text_on_solid,
        border: primary,
        shadow: t.shadow,
        border_width: 1.0,
      },
      (ButtonVariant::Primary, Status::Hovered | Status::Pressed) => ButtonPalette {
        bg: Some(primary_hover),
        text: t.text_on_solid,
        border: primary_hover,
        shadow: t.shadow,
        border_width: 1.0,
      },

      (ButtonVariant::Link, _) => {
        let color = match status {
          Status::Hovered => primary_hover,
          Status::Pressed => primary_active,
          _ => primary,
        };
        ButtonPalette {
          bg: None,
          text: color,
          border: Color::TRANSPARENT,
          shadow: Shadow::default(),
          border_width: 0.0,
        }
      }

      (ButtonVariant::Text, Status::Hovered) => ButtonPalette {
        bg: Some(t.fill_tertiary),
        text: if danger { primary_hover } else { t.color_primary },
        border: Color::TRANSPARENT,
        shadow: Shadow::default(),
        border_width: 0.0,
      },
      (ButtonVariant::Text, Status::Pressed) => ButtonPalette {
        bg: Some(t.fill_secondary),
        text: primary_active,
        border: Color::TRANSPARENT,
        shadow: Shadow::default(),
        border_width: 0.0,
      },
      (ButtonVariant::Text, _) => ButtonPalette {
        bg: None,
        text: if danger { primary } else { t.text },
        border: Color::TRANSPARENT,
        shadow: Shadow::default(),
        border_width: 0.0,
      },

      (ButtonVariant::Default | ButtonVariant::Dashed, Status::Hovered | Status::Pressed) => ButtonPalette {
        bg: Some(t.bg_container),
        text: primary_hover,
        border: primary_hover,
        shadow: t.shadow,
        border_width: 1.0,
      },
      (ButtonVariant::Default | ButtonVariant::Dashed, Status::Active) => ButtonPalette {
        bg: Some(t.bg_container),
        text: primary,
        border: primary,
        shadow: Shadow::default(),
        border_width: 1.0,
      },
      (ButtonVariant::Default | ButtonVariant::Dashed, _) => ButtonPalette {
        bg: Some(t.bg_container),
        text: if danger { primary } else { t.text },
        border: if danger { primary } else { t.border },
        shadow: t.shadow,
        border_width: 1.0,
      },
    }
  }
}

#[derive(Debug, Clone, Copy)]
struct ButtonPalette {
  bg: Option<Color>,
  text: Color,
  border: Color,
  shadow: Shadow,
  border_width: f32,
}

/// An Ant Design–styled button.
pub struct Button<'a, Message> {
  theme: AntTheme,
  variant: ButtonVariant,
  size: Size,
  shape: ButtonShape,
  danger: bool,
  loading: bool,
  disabled: bool,
  block: bool,
  icon_start: Option<Icon>,
  icon_end: Option<Icon>,
  label: Option<String>,
  content: Option<Element<'a, Message>>,
  on_press: Option<Message>,
  width: Option<Length>,
}

impl<'a, Message: Clone + 'a> Button<'a, Message> {
  /// Creates a button with a text label.
  pub fn new(label: impl Into<String>) -> Self {
    Self {
      theme: AntTheme::light(),
      variant: ButtonVariant::Default,
      size: Size::Middle,
      shape: ButtonShape::Default,
      danger: false,
      loading: false,
      disabled: false,
      block: false,
      icon_start: None,
      icon_end: None,
      label: Some(label.into()),
      content: None,
      on_press: None,
      width: None,
    }
  }

  /// Creates an icon-only circle button.
  pub fn icon_only(kind: Icon) -> Self {
    let mut this = Self::new("");
    this.icon_start = Some(kind);
    this.shape = ButtonShape::Circle;
    this
  }

  /// Replaces the default light theme with `theme`.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the visual variant.
  pub fn variant(mut self, variant: ButtonVariant) -> Self {
    self.variant = variant;
    self
  }

  /// Sets the size.
  pub fn size(mut self, size: Size) -> Self {
    self.size = size;
    self
  }

  /// Sets the shape.
  pub fn shape(mut self, shape: ButtonShape) -> Self {
    self.shape = shape;
    self
  }

  /// Marks the button as dangerous (error palette).
  pub fn danger(mut self, danger: bool) -> Self {
    self.danger = danger;
    self
  }

  /// Shows a spinner and blocks interaction.
  pub fn loading(mut self, loading: bool) -> Self {
    self.loading = loading;
    self
  }

  /// Disables the button.
  pub fn disabled(mut self, disabled: bool) -> Self {
    self.disabled = disabled;
    self
  }

  /// Makes the button fill the available width.
  pub fn block(mut self, block: bool) -> Self {
    self.block = block;
    if block {
      self.width = Some(Length::Fill);
    }
    self
  }

  /// Adds a leading icon.
  pub fn icon(mut self, kind: Icon) -> Self {
    self.icon_start = Some(kind);
    self
  }

  /// Adds a trailing icon.
  pub fn icon_end(mut self, kind: Icon) -> Self {
    self.icon_end = Some(kind);
    self
  }

  /// Sets a width.
  pub fn width(mut self, width: impl Into<Length>) -> Self {
    self.width = Some(width.into());
    self
  }

  /// Provides custom content instead of the text label.
  pub fn content(mut self, content: impl Into<Element<'a, Message>>) -> Self {
    self.content = Some(content.into());
    self
  }

  /// Sets the press message.
  pub fn on_press(mut self, message: Message) -> Self {
    self.on_press = Some(message);
    self
  }

  /// Sets the press message when enabled.
  pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
    self.on_press = message;
    self
  }

  fn radius(&self) -> f32 {
    let h = self.size.height(&self.theme);
    match self.shape {
      ButtonShape::Default => self.theme.radius,
      ButtonShape::Round | ButtonShape::Circle => h / 2.0,
    }
  }

  fn build_content(self, fill_width: bool) -> Element<'a, Message> {
    let t = self.theme;
    let font_size = self.size.font_size(&t);
    let icon_size = self.size.icon_size(&t);
    let gap = match self.size {
      Size::Small => 4.0,
      Size::Middle => 6.0,
      Size::Large => 8.0,
    };

    let mut children: Vec<Element<'a, Message>> = Vec::new();

    if self.loading {
      let spin_color = StyleSpec {
        theme: t,
        variant: self.variant,
        danger: self.danger,
      }
      .palette(Status::Disabled)
      .text;
      children.push(Spin::new(&t).size(icon_size).color(spin_color).view());
    } else if let Some(kind) = self.icon_start {
      children.push(icon_inherit(kind, icon_size).into());
    }

    if let Some(custom) = self.content {
      children.push(custom);
    } else if let Some(label) = self.label
      && !label.is_empty()
    {
      children.push(
        text(label)
          .font(normal_font())
          .size(font_size)
          .line_height(control_line_height(self.size, &t))
          .into(),
      );
    }

    if !self.loading
      && let Some(kind) = self.icon_end
    {
      children.push(icon_inherit(kind, icon_size).into());
    }

    let r = row(children).spacing(gap).align_y(Alignment::Center);

    // The native button places content at the padding origin and does not
    // center it itself; fill the fixed-height box and center along both axes.
    let mut c = container(r)
      .height(Length::Fill)
      .align_y(lintel_lib_iced::alignment::Vertical::Center);
    if fill_width {
      c = c
        .width(Length::Fill)
        .align_x(lintel_lib_iced::alignment::Horizontal::Center);
    }
    c.into()
  }
}

impl<'a, Message: Clone + 'a> From<Button<'a, Message>> for Element<'a, Message> {
  fn from(b: Button<'a, Message>) -> Self {
    let spec = StyleSpec {
      theme: b.theme,
      variant: b.variant,
      danger: b.danger,
    };
    let height = b.size.height(&b.theme);
    let radius = b.radius();
    let padding_x = if b.shape == ButtonShape::Circle {
      0.0
    } else {
      b.size.button_padding_x(&b.theme)
    };

    let enabled = !b.disabled && !b.loading && b.on_press.is_some();
    let on_press = if enabled { b.on_press.clone() } else { None };
    let width = b.width;
    let block = b.block;
    let is_circle = b.shape == ButtonShape::Circle;
    // Center horizontally whenever the button has a defined/fill width wider
    // than its content; shrink-wrapped buttons already hug their content.
    let fill_width = block || is_circle || matches!(width, Some(Length::Fill) | Some(Length::Fixed(_)));

    let content = b.build_content(fill_width);

    let mut btn = iced_button(content)
      .padding(Padding {
        top: 0.0,
        right: padding_x,
        bottom: 0.0,
        left: padding_x,
      })
      .height(height)
      .style(move |_theme, status: Status| {
        let p = spec.palette(status);
        iced_button::Style {
          background: p.bg.map(Background::Color),
          text_color: p.text,
          border: Border {
            radius: radius.into(),
            width: p.border_width,
            color: p.border,
          },
          shadow: p.shadow,
          snap: false,
        }
      });

    if let Some(msg) = on_press {
      btn = btn.on_press(msg);
    }
    if is_circle {
      btn = btn.width(height);
    } else if block {
      btn = btn.width(Fill);
    }
    if let Some(w) = width {
      btn = btn.width(w);
    }

    btn.into()
  }
}

/// Convenience constructor for a default Ant-style button.
pub fn button<'a, Message: Clone + 'a>(label: impl Into<String>) -> Button<'a, Message> {
  Button::new(label)
}
