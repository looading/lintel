//! Ant Design [`Space`](https://ant.design/components/space-cn) — consistent
//! spacing between inline items, with optional wrapping and alignment.

use lintel_lib_iced::widget::{column, row};
use lintel_lib_iced::{Alignment, Element, Length};

use crate::antd::tokens::AntTheme;

/// Spacing scale for [`Space`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpaceSize {
  /// 4px (`size="mini"`).
  Mini,
  /// 8px (`size="small"`).
  #[default]
  Small,
  /// 16px (`size="middle"`).
  Middle,
  /// 24px (`size="large"`).
  Large,
}

impl SpaceSize {
  /// Resolves to pixels for the given theme.
  pub fn px(self, theme: &AntTheme) -> f32 {
    match self {
      SpaceSize::Mini => theme.padding_xxs,
      SpaceSize::Small => theme.padding_xs,
      SpaceSize::Middle => theme.padding_base,
      SpaceSize::Large => theme.padding_lg,
    }
  }
}

/// Direction of a [`Space`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpaceDirection {
  #[default]
  Horizontal,
  Vertical,
}

/// A spaced container.
pub struct Space<'a, Message> {
  theme: AntTheme,
  direction: SpaceDirection,
  size: SpaceSize,
  custom_gap: Option<f32>,
  align: Alignment,
  wrap: bool,
  fill_width: bool,
  items: Vec<Element<'a, Message>>,
}

impl<'a, Message> Space<'a, Message> {
  /// Creates a horizontal space.
  pub fn horizontal() -> Self {
    Self {
      theme: AntTheme::light(),
      direction: SpaceDirection::Horizontal,
      size: SpaceSize::Small,
      custom_gap: None,
      align: Alignment::Center,
      wrap: false,
      fill_width: false,
      items: Vec::new(),
    }
  }

  /// Creates a vertical space.
  pub fn vertical() -> Self {
    let mut s = Self::horizontal();
    s.direction = SpaceDirection::Vertical;
    s.align = Alignment::Start;
    s
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the spacing scale.
  pub fn size(mut self, size: SpaceSize) -> Self {
    self.size = size;
    self
  }

  /// Sets a custom gap in pixels.
  pub fn gap(mut self, px: f32) -> Self {
    self.custom_gap = Some(px);
    self
  }

  /// Sets cross-axis alignment.
  pub fn align(mut self, align: Alignment) -> Self {
    self.align = align;
    self
  }

  /// Allows items to wrap (horizontal only).
  pub fn wrap(mut self, wrap: bool) -> Self {
    self.wrap = wrap;
    self
  }

  /// Makes the space fill the available width.
  pub fn fill_width(mut self) -> Self {
    self.fill_width = true;
    self
  }

  /// Adds an item.
  pub fn push(mut self, item: impl Into<Element<'a, Message>>) -> Self {
    self.items.push(item.into());
    self
  }

  /// Adds many items.
  pub fn items(mut self, items: impl IntoIterator<Item = Element<'a, Message>>) -> Self {
    self.items.extend(items);
    self
  }

  fn gap_px(&self) -> f32 {
    self.custom_gap.unwrap_or_else(|| self.size.px(&self.theme))
  }
}

impl<'a, Message: 'a> From<Space<'a, Message>> for Element<'a, Message> {
  fn from(space: Space<'a, Message>) -> Self {
    let gap = space.gap_px();

    match space.direction {
      SpaceDirection::Horizontal if space.wrap => {
        let mut r = row(space.items).spacing(gap).align_y(space.align);
        if space.fill_width {
          r = r.width(Length::Fill);
        }
        r.wrap().vertical_spacing(gap).into()
      }
      SpaceDirection::Horizontal => {
        let mut r = row(space.items).spacing(gap).align_y(space.align);
        if space.fill_width {
          r = r.width(Length::Fill);
        }
        r.into()
      }
      SpaceDirection::Vertical => {
        let mut c = column(space.items).spacing(gap).align_x(space.align);
        if space.fill_width {
          c = c.width(Length::Fill);
        }
        c.into()
      }
    }
  }
}
