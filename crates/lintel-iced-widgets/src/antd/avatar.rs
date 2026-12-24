//! Ant Design [`Avatar`](https://ant.design/components/avatar-cn): text, icon
//! or image avatars with circle/square shapes and preset sizes.

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{container, image, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, ContentFit, Element, Length};

use crate::antd::icon::{Icon, icon};
use crate::antd::tokens::AntTheme;

/// Avatar shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarShape {
  #[default]
  Circle,
  Square,
}

/// Avatar content.
#[derive(Debug, Clone)]
pub enum AvatarContent {
  /// Initials / short text.
  Text(String),
  /// Built-in icon.
  Icon(Icon),
  /// Image handle.
  Image(image::Handle),
}

/// An avatar.
#[derive(Debug, Clone)]
pub struct Avatar {
  theme: AntTheme,
  content: AvatarContent,
  shape: AvatarShape,
  size: f32,
  background: Option<Color>,
}

impl Avatar {
  /// Text avatar.
  pub fn text(label: impl Into<String>) -> Self {
    Self::new(AvatarContent::Text(label.into()))
  }

  /// Icon avatar.
  pub fn icon(kind: Icon) -> Self {
    Self::new(AvatarContent::Icon(kind))
  }

  /// Image avatar.
  pub fn image(handle: image::Handle) -> Self {
    Self::new(AvatarContent::Image(handle))
  }

  fn new(content: AvatarContent) -> Self {
    Self {
      theme: AntTheme::light(),
      content,
      shape: AvatarShape::Circle,
      size: 32.0,
      background: None,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the shape.
  pub fn shape(mut self, shape: AvatarShape) -> Self {
    self.shape = shape;
    self
  }

  /// Sets the diameter/edge in pixels.
  pub fn size(mut self, size: f32) -> Self {
    self.size = size;
    self
  }

  /// Uses the small (24px) preset.
  pub fn small(mut self) -> Self {
    self.size = 24.0;
    self
  }

  /// Uses the large (40px) preset.
  pub fn large(mut self) -> Self {
    self.size = 40.0;
    self
  }

  /// Overrides the background color.
  pub fn background(mut self, color: Color) -> Self {
    self.background = Some(color);
    self
  }
}

impl<Message: 'static> From<Avatar> for Element<'_, Message> {
  fn from(a: Avatar) -> Self {
    let t = a.theme;
    let bg = a.background.unwrap_or(t.color_primary);
    let radius = match a.shape {
      AvatarShape::Circle => a.size / 2.0,
      AvatarShape::Square => t.radius_sm,
    };

    let inner: Element<'_, Message> = match a.content {
      AvatarContent::Text(label) => text(label)
        .font(normal_font())
        .size(a.size * 0.42)
        .color(Color::WHITE)
        .into(),
      AvatarContent::Icon(kind) => icon(kind, a.size * 0.55, Color::WHITE).into(),
      AvatarContent::Image(handle) => image(handle)
        .width(Length::Fill)
        .height(Length::Fill)
        .content_fit(ContentFit::Cover)
        .into(),
    };

    container(inner)
      .width(a.size)
      .height(a.size)
      .align_x(lintel_lib_iced::alignment::Horizontal::Center)
      .align_y(lintel_lib_iced::alignment::Vertical::Center)
      .style(move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
          radius: radius.into(),
          width: 0.0,
          color: Color::TRANSPARENT,
        },
        ..Default::default()
      })
      .into()
  }
}

/// A group of overlapping avatars.
#[derive(Debug, Clone, Default)]
pub struct AvatarGroup {
  avatars: Vec<Avatar>,
  overlap: f32,
  max_count: Option<usize>,
  theme: AntTheme,
}

impl AvatarGroup {
  /// Creates an empty group.
  pub fn new() -> Self {
    Self {
      avatars: Vec::new(),
      overlap: 8.0,
      max_count: None,
      theme: AntTheme::light(),
    }
  }

  /// Adds an avatar.
  pub fn add(mut self, avatar: Avatar) -> Self {
    self.avatars.push(avatar);
    self
  }

  /// Sets overlap distance in pixels.
  pub fn overlap(mut self, px: f32) -> Self {
    self.overlap = px;
    self
  }

  /// Limits the number of avatars shown, appending a `+N` tile.
  pub fn max_count(mut self, max: usize) -> Self {
    self.max_count = Some(max);
    self
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }
}

impl<Message: 'static> From<AvatarGroup> for Element<'_, Message> {
  fn from(group: AvatarGroup) -> Self {
    let t = group.theme;
    let total = group.avatars.len();
    let shown: Vec<Avatar> = match group.max_count {
      Some(max) if total > max => group.avatars.into_iter().take(max).collect(),
      _ => group.avatars,
    };

    let mut row_children: Vec<Element<'_, Message>> = Vec::new();
    for (i, avatar) in shown.into_iter().enumerate() {
      let el: Element<'_, Message> = avatar.into();
      let el = if i > 0 {
        container(el)
          .padding(lintel_lib_iced::Padding {
            left: -group.overlap,
            ..Default::default()
          })
          .into()
      } else {
        el
      };
      row_children.push(el);
    }

    if let Some(max) = group.max_count
      && total > max
    {
      let rest = total - max;
      let more: Element<'_, Message> = Avatar::text(format!("+{rest}"))
        .theme(t)
        .background(t.fill_secondary)
        .into();
      row_children.push(
        container(more)
          .padding(lintel_lib_iced::Padding {
            left: -group.overlap,
            ..Default::default()
          })
          .into(),
      );
    }

    lintel_lib_iced::widget::row(row_children)
      .align_y(Alignment::Center)
      .into()
  }
}
