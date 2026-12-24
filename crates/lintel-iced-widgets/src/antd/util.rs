//! Small shared helpers for Ant-style components.

use lintel_lib_iced::widget::container;
use lintel_lib_iced::{Border, Color, Element, Length, Padding, alignment};

use crate::antd::tokens::AntTheme;

/// Component size scale shared by buttons, inputs, selects and friends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
  /// 24px control height (`size="small"`).
  Small,
  /// 32px control height (`size="middle"`, the Ant Design default).
  #[default]
  Middle,
  /// 40px control height (`size="large"`).
  Large,
}

impl Size {
  /// Control height in pixels for the given theme.
  pub fn height(self, theme: &AntTheme) -> f32 {
    match self {
      Size::Small => theme.control_height_sm,
      Size::Middle => theme.control_height,
      Size::Large => theme.control_height_lg,
    }
  }

  /// Font size in pixels.
  pub fn font_size(self, theme: &AntTheme) -> f32 {
    match self {
      Size::Small => theme.font_size_sm,
      Size::Middle => theme.font_size,
      Size::Large => theme.font_size_lg,
    }
  }

  /// Horizontal padding for Ant buttons (sm 7 / middle 15 / lg 23).
  pub fn button_padding_x(self, _theme: &AntTheme) -> f32 {
    match self {
      Size::Small => 7.0,
      Size::Middle => 15.0,
      Size::Large => 23.0,
    }
  }

  /// Horizontal padding for inputs/selects (sm 7 / middle 11 / lg 11).
  pub fn input_padding_x(self, _theme: &AntTheme) -> f32 {
    match self {
      Size::Small => 7.0,
      Size::Middle | Size::Large => 11.0,
    }
  }

  /// Horizontal padding for text controls (kept as the shared default).
  pub fn padding_x(self, theme: &AntTheme) -> f32 {
    self.input_padding_x(theme)
  }

  /// Icon size in pixels.
  pub fn icon_size(self, theme: &AntTheme) -> f32 {
    match self {
      Size::Small => 14.0,
      Size::Middle => 16.0,
      Size::Large => 18.0,
    }
  }
}

/// Build the standard Ant Design control border.
pub fn control_border(theme: &AntTheme, color: Color, radius: f32) -> Border {
  Border {
    radius: radius.into(),
    width: 1.0,
    color,
  }
}

/// Symmetric horizontal padding for a control of [`Size`].
pub fn control_padding(size: Size, theme: &AntTheme) -> Padding {
  let x = size.padding_x(theme);
  Padding {
    top: 0.0,
    right: x,
    bottom: 0.0,
    left: x,
  }
}

/// Line-height appropriate for a control size (absolute pixels).
pub fn control_line_height(size: Size, theme: &AntTheme) -> f32 {
  let font = size.font_size(theme);
  // Ant Design uses line-height 1.5714 for 14px; scale proportionally.
  (font * 1.5714).round()
}

/// Blend `foreground` over `background` with `alpha` in `[0, 1]`.
///
/// Used for hover/fill overlays where the token set only ships base colors.
pub fn blend(foreground: Color, background: Color, alpha: f32) -> Color {
  let a = foreground.a * alpha;
  Color {
    r: foreground.r * a + background.r * (1.0 - a),
    g: foreground.g * a + background.g * (1.0 - a),
    b: foreground.b * a + background.b * (1.0 - a),
    a: 1.0,
  }
}

/// Returns `true` when the color is perceptually dark (for contrast decisions).
pub fn is_dark(color: Color) -> bool {
  // Relative luminance approximation (sRGB channels are already linear-ish in
  // iced? Color stores linear components; the threshold only drives icon
  // contrast and is forgiving).
  let luminance = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
  luminance < 0.45
}

/// Wraps `content` in a box that fills its parent and centers it on both axes.
///
/// Use as the content of a fixed-size iced [`button`](lintel_lib_iced::widget::button)
/// with zero padding: the native button places content at the padding origin
/// and does not center it, so without this an icon/text would sit at the
/// top-left of a fixed-height button.
pub fn fill_center<'a, Message: 'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
  container(content)
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(alignment::Horizontal::Center)
    .align_y(alignment::Vertical::Center)
    .into()
}
