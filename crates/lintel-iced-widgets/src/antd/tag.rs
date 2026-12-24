//! Ant Design [`Tag`](https://ant.design/components/tag-cn) and
//! [`CheckableTag`](https://ant.design/components/tag-cn#checkable-tag).
//!
//! Color mapping follows the antd 5 token generator:
//! status tags use `colorX` / `colorXBg` / `colorXBorder`; named preset tags
//! use palette steps 7 (text), 1 (background), 3 (border), with an `-inverse`
//! solid variant on step 6.

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Padding};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::tokens::{AntTheme, StatusKind};

/// Named Ant Design preset palette families.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteColor {
  Magenta,
  Red,
  Volcano,
  Orange,
  Gold,
  Lime,
  Green,
  Cyan,
  Blue,
  GeekBlue,
  Purple,
}

impl PaletteColor {
  fn steps(self, t: &AntTheme) -> [Color; 10] {
    match self {
      PaletteColor::Magenta => t.magenta,
      PaletteColor::Red => t.red,
      PaletteColor::Volcano => t.volcano,
      PaletteColor::Orange => t.orange,
      PaletteColor::Gold => t.gold,
      PaletteColor::Lime => t.lime,
      PaletteColor::Green => t.green,
      PaletteColor::Cyan => t.cyan,
      PaletteColor::Blue => t.blue,
      PaletteColor::GeekBlue => t.geekblue,
      PaletteColor::Purple => t.purple,
    }
  }
}

/// Tag color specification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TagColor {
  /// Neutral default tag.
  Default,
  /// Success / processing(info) / warning / error soft status tag.
  Status(StatusKind),
  /// Named preset family, soft by default.
  Palette(PaletteColor),
  /// Solid inverse preset (`color="blue-inverse"` style).
  PaletteInverse(PaletteColor),
  /// Arbitrary solid color.
  Custom(Color),
}

/// Resolved tag palette.
#[derive(Debug, Clone, Copy)]
struct TagPalette {
  bg: Color,
  border: Color,
  text: Color,
}

impl TagColor {
  fn resolve(self, t: &AntTheme) -> TagPalette {
    match self {
      TagColor::Default => TagPalette {
        bg: t.fill_tertiary,
        border: t.border_secondary,
        text: t.text,
      },
      TagColor::Status(kind) => TagPalette {
        bg: t.status_bg(kind),
        border: t.status_border(kind),
        text: t.status(kind),
      },
      TagColor::Palette(p) => {
        let s = p.steps(t);
        TagPalette {
          bg: s[0],
          border: s[2],
          text: s[6],
        }
      }
      TagColor::PaletteInverse(p) => {
        let solid = p.steps(t)[5];
        TagPalette {
          bg: solid,
          border: solid,
          text: Color::WHITE,
        }
      }
      TagColor::Custom(c) => TagPalette {
        bg: c,
        border: c,
        text: if crate::antd::util::is_dark(c) {
          Color::WHITE
        } else {
          t.text
        },
      },
    }
  }
}

/// A tag.
pub struct Tag<'a, Message> {
  theme: AntTheme,
  label: String,
  color: TagColor,
  icon: Option<Icon>,
  closeable: bool,
  bordered: bool,
  on_close: Option<Message>,
  _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a, Message: Clone + 'a> Tag<'a, Message> {
  /// Creates a default tag.
  pub fn new(label: impl Into<String>) -> Self {
    Self {
      theme: AntTheme::light(),
      label: label.into(),
      color: TagColor::Default,
      icon: None,
      closeable: false,
      bordered: true,
      on_close: None,
      _marker: std::marker::PhantomData,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the color.
  pub fn color(mut self, color: TagColor) -> Self {
    self.color = color;
    self
  }

  /// Adds a leading icon.
  pub fn icon(mut self, icon: Icon) -> Self {
    self.icon = Some(icon);
    self
  }

  /// Enables the close button with its message.
  pub fn closeable(mut self, on_close: Message) -> Self {
    self.closeable = true;
    self.on_close = Some(on_close);
    self
  }

  /// Toggles the border (`bordered={false}`).
  pub fn bordered(mut self, bordered: bool) -> Self {
    self.bordered = bordered;
    self
  }
}

impl<'a, Message: Clone + 'static> From<Tag<'a, Message>> for Element<'a, Message> {
  fn from(tag: Tag<'a, Message>) -> Self {
    let t = tag.theme;
    let p = tag.color.resolve(&t);
    let height = 22.0;
    let font_size = t.font_size_sm;

    let mut children: Vec<Element<'a, Message>> = Vec::new();
    if let Some(kind) = tag.icon {
      children.push(icon_inherit(kind, 12.0).into());
    }
    children.push(
      text(tag.label)
        .font(normal_font())
        .size(font_size)
        .line_height(1.0)
        .color(p.text)
        .into(),
    );

    if tag.closeable {
      let close = iced_button(crate::antd::util::fill_center(icon_inherit(Icon::Close, 10.0)))
        .padding(Padding::ZERO)
        .width(14.0)
        .height(14.0)
        .style(move |_theme, status| {
          let hover = matches!(status, lintel_lib_iced::widget::button::Status::Hovered);
          iced_button::Style {
            background: if hover {
              Some(Background::Color(Color {
                r: p.text.r,
                g: p.text.g,
                b: p.text.b,
                a: 0.12,
              }))
            } else {
              None
            },
            text_color: p.text,
            border: Border::default(),
            ..Default::default()
          }
        });
      let close = if let Some(msg) = tag.on_close {
        close.on_press(msg)
      } else {
        close
      };
      children.push(close.into());
    }

    let content = row(children).spacing(4.0).align_y(Alignment::Center).height(height);

    container(content)
      .height(height)
      .padding(Padding {
        top: 0.0,
        right: 7.0,
        bottom: 0.0,
        left: 7.0,
      })
      .style(move |_| lintel_lib_iced::widget::container::Style {
        background: Some(Background::Color(p.bg)),
        border: Border {
          radius: t.radius_sm.into(),
          width: if tag.bordered { 1.0 } else { 0.0 },
          color: p.border,
        },
        text_color: Some(p.text),
        ..Default::default()
      })
      .into()
  }
}

/// A checkable tag (toggle chip).
pub struct CheckableTag<'a, Message> {
  theme: AntTheme,
  label: String,
  checked: bool,
  on_change: Option<Message>,
  _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a, Message: Clone + 'a> CheckableTag<'a, Message> {
  /// Creates a checkable tag.
  pub fn new(label: impl Into<String>, checked: bool) -> Self {
    Self {
      theme: AntTheme::light(),
      label: label.into(),
      checked,
      on_change: None,
      _marker: std::marker::PhantomData,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the change message (sent on click; the host flips `checked`).
  pub fn on_change(mut self, message: Message) -> Self {
    self.on_change = Some(message);
    self
  }
}

impl<'a, Message: Clone + 'static> From<CheckableTag<'a, Message>> for Element<'a, Message> {
  fn from(tag: CheckableTag<'a, Message>) -> Self {
    let t = tag.theme;
    let (bg, border, fg) = if tag.checked {
      (t.color_primary, t.color_primary, t.text_on_solid)
    } else {
      (t.fill_tertiary, Color::TRANSPARENT, t.text)
    };

    let mut chip_children: Vec<Element<'a, Message>> = Vec::new();
    if tag.checked {
      chip_children.push(icon_inherit(Icon::Check, 12.0).into());
    }
    chip_children.push(
      text(tag.label)
        .font(normal_font())
        .size(t.font_size_sm)
        .color(fg)
        .into(),
    );
    let content = row(chip_children).spacing(4.0).align_y(Alignment::Center);
    let content = container(content)
      .height(lintel_lib_iced::Length::Fill)
      .align_y(lintel_lib_iced::alignment::Vertical::Center);

    let mut btn = iced_button(content)
      .padding(Padding {
        top: 0.0,
        right: 8.0,
        bottom: 0.0,
        left: 8.0,
      })
      .height(24.0)
      .style(move |_theme, status| {
        let hover = matches!(status, lintel_lib_iced::widget::button::Status::Hovered);
        let bg = if !tag.checked && hover { t.fill_secondary } else { bg };
        iced_button::Style {
          background: Some(Background::Color(bg)),
          text_color: fg,
          border: Border {
            radius: t.radius_sm.into(),
            width: 1.0,
            color: border,
          },
          ..Default::default()
        }
      });
    if let Some(msg) = tag.on_change {
      btn = btn.on_press(msg);
    }
    btn.into()
  }
}
