//! Ant Design [`Typography`](https://ant.design/components/typography-cn):
//! text, titles, paragraphs and links with the token text scale.

use lintel_lib_iced::widget::text;
use lintel_lib_iced::{Color, Element};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::button::{Button, ButtonVariant};
use crate::antd::tokens::AntTheme;

/// Semantic text color kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextKind {
  /// `colorText`.
  #[default]
  Default,
  /// `colorTextSecondary`.
  Secondary,
  /// `colorTextTertiary`.
  Tertiary,
  /// `colorTextQuaternary`.
  Quaternary,
  Success,
  Warning,
  Danger,
  Primary,
  /// Inverse text on a dark/saturated surface.
  Inverse,
}

impl TextKind {
  /// Resolves the color for a theme.
  pub fn color(self, t: &AntTheme) -> Color {
    match self {
      TextKind::Default => t.text,
      TextKind::Secondary => t.text_secondary,
      TextKind::Tertiary => t.text_tertiary,
      TextKind::Quaternary => t.text_quaternary,
      TextKind::Success => t.color_success,
      TextKind::Warning => t.color_warning,
      TextKind::Danger => t.color_error,
      TextKind::Primary => t.color_primary,
      TextKind::Inverse => t.text_on_solid,
    }
  }
}

/// A themed text run.
#[derive(Debug, Clone)]
pub struct Text {
  content: String,
  theme: AntTheme,
  kind: TextKind,
  size: Option<f32>,
  strong: bool,
}

impl Text {
  /// Creates text.
  pub fn new(content: impl Into<String>) -> Self {
    Self {
      content: content.into(),
      theme: AntTheme::light(),
      kind: TextKind::Default,
      size: None,
      strong: false,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the semantic color kind.
  pub fn kind(mut self, kind: TextKind) -> Self {
    self.kind = kind;
    self
  }

  /// Overrides the font size.
  pub fn size(mut self, size: f32) -> Self {
    self.size = Some(size);
    self
  }

  /// Uses the strong (600) weight.
  pub fn strong(mut self, strong: bool) -> Self {
    self.strong = strong;
    self
  }
}

impl<'a, Message> From<Text> for Element<'a, Message> {
  fn from(t: Text) -> Self {
    let size = t.size.unwrap_or(t.theme.font_size);
    let font = if t.strong { bold_font() } else { normal_font() };
    text(t.content)
      .font(font)
      .size(size)
      .color(t.kind.color(&t.theme))
      .into()
  }
}

/// Heading levels 1–5 matching Ant Design's `h1`…`h5` scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleLevel {
  H1,
  H2,
  H3,
  H4,
  H5,
}

/// A heading.
pub struct Title {
  content: String,
  theme: AntTheme,
  level: TitleLevel,
}

impl Title {
  /// Creates a heading at the given level.
  pub fn new(content: impl Into<String>, level: TitleLevel) -> Self {
    Self {
      content: content.into(),
      theme: AntTheme::light(),
      level,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }
}

impl<'a, Message> From<Title> for Element<'a, Message> {
  fn from(t: Title) -> Self {
    let size = match t.level {
      TitleLevel::H1 => t.theme.font_size_heading_1,
      TitleLevel::H2 => t.theme.font_size_heading_2,
      TitleLevel::H3 => t.theme.font_size_heading_3,
      TitleLevel::H4 => t.theme.font_size_heading_4,
      TitleLevel::H5 => t.theme.font_size_heading_5,
    };
    text(t.content).font(bold_font()).size(size).color(t.theme.text).into()
  }
}

/// A paragraph (base text with the standard line height).
pub fn paragraph<'a, Message>(content: impl Into<String>, theme: AntTheme) -> Element<'a, Message> {
  text(content.into())
    .font(normal_font())
    .size(theme.font_size)
    .line_height(theme.line_height)
    .color(theme.text)
    .into()
}

/// An Ant-style link (text button with the link palette).
pub fn link<'a, Message: Clone + 'a>(label: impl Into<String>, message: Message) -> Button<'a, Message> {
  Button::new(label).variant(ButtonVariant::Link).on_press(message)
}
