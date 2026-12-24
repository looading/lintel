//! Additional Ant Design display primitives: [`Empty`], [`Result`],
//! [`Statistic`] and [`Skeleton`].

use lintel_lib_iced::widget::{container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::icon::{Icon, icon};
use crate::antd::tokens::{AntTheme, StatusKind};

/// Empty state.
pub struct Empty<'a, Message> {
  theme: AntTheme,
  description: String,
  extra: Option<Element<'a, Message>>,
  image: Option<Icon>,
}

impl<'a, Message> Empty<'a, Message> {
  /// Creates an empty state.
  pub fn new(description: impl Into<String>) -> Self {
    Self {
      theme: AntTheme::light(),
      description: description.into(),
      extra: None,
      image: None,
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Adds an action below the description.
  pub fn extra(mut self, extra: impl Into<Element<'a, Message>>) -> Self {
    self.extra = Some(extra.into());
    self
  }

  /// Overrides the illustration icon.
  pub fn icon(mut self, icon: Icon) -> Self {
    self.image = Some(icon);
    self
  }
}

impl<'a, Message: 'static> From<Empty<'a, Message>> for Element<'a, Message> {
  fn from(e: Empty<'a, Message>) -> Self {
    let t = e.theme;
    let icon_kind = e.image.unwrap_or(Icon::Inbox);
    let mut children = vec![
      container(icon(icon_kind, 56.0, t.text_quaternary)).into(),
      text(e.description)
        .font(normal_font())
        .size(t.font_size)
        .color(t.text_tertiary)
        .into(),
    ];
    if let Some(extra) = e.extra {
      children.push(extra);
    }
    lintel_lib_iced::widget::column(children)
      .spacing(t.padding_sm)
      .align_x(Alignment::Center)
      .width(Length::Fill)
      .padding(t.padding_xl)
      .into()
  }
}

/// Result state (success/error/info/warning).
pub struct Result<'a, Message> {
  theme: AntTheme,
  kind: StatusKind,
  title: String,
  sub_title: Option<String>,
  extra: Option<Element<'a, Message>>,
}

impl<'a, Message> Result<'a, Message> {
  /// Creates a result.
  pub fn new(kind: StatusKind, title: impl Into<String>) -> Self {
    Self {
      theme: AntTheme::light(),
      kind,
      title: title.into(),
      sub_title: None,
      extra: None,
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets subtitle.
  pub fn sub_title(mut self, sub: impl Into<String>) -> Self {
    self.sub_title = Some(sub.into());
    self
  }

  /// Adds extra actions.
  pub fn extra(mut self, extra: impl Into<Element<'a, Message>>) -> Self {
    self.extra = Some(extra.into());
    self
  }
}

impl<'a, Message: 'static> From<Result<'a, Message>> for Element<'a, Message> {
  fn from(r: Result<'a, Message>) -> Self {
    let t = r.theme;
    let color = t.status(r.kind);
    let icon_kind = match r.kind {
      StatusKind::Success => Icon::CheckCircle,
      StatusKind::Info => Icon::InfoCircle,
      StatusKind::Warning => Icon::Warning,
      StatusKind::Error => Icon::CloseCircle,
    };

    let mut children = vec![
      container(icon(icon_kind, 48.0, color)).into(),
      text(r.title)
        .font(bold_font())
        .size(t.font_size_heading_4)
        .color(t.text)
        .into(),
    ];
    if let Some(sub) = r.sub_title {
      children.push(
        text(sub)
          .font(normal_font())
          .size(t.font_size)
          .line_height(t.line_height)
          .color(t.text_secondary)
          .into(),
      );
    }
    if let Some(extra) = r.extra {
      children.push(
        container(extra)
          .padding(Padding {
            top: 8.0,
            ..Padding::ZERO
          })
          .into(),
      );
    }

    lintel_lib_iced::widget::column(children)
      .spacing(t.padding_sm)
      .align_x(Alignment::Center)
      .width(Length::Fill)
      .padding(t.padding_xl)
      .into()
  }
}

/// A numeric statistic.
pub struct Statistic {
  theme: AntTheme,
  title: String,
  value: String,
  prefix: Option<Icon>,
  suffix: Option<String>,
}

impl Statistic {
  /// Creates a statistic.
  pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
    Self {
      theme: AntTheme::light(),
      title: title.into(),
      value: value.into(),
      prefix: None,
      suffix: None,
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Adds a prefix icon.
  pub fn prefix(mut self, icon: Icon) -> Self {
    self.prefix = Some(icon);
    self
  }

  /// Adds a suffix label.
  pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
    self.suffix = Some(suffix.into());
    self
  }
}

impl<'a, Message: 'static> From<Statistic> for Element<'a, Message> {
  fn from(s: Statistic) -> Self {
    let t = s.theme;
    let mut value_children = Vec::new();
    if let Some(kind) = s.prefix {
      value_children.push(icon(kind, 20.0, t.text_secondary).into());
    }
    value_children.push(
      text(s.value)
        .font(bold_font())
        .size(t.font_size_heading_3)
        .color(t.text)
        .into(),
    );
    if let Some(suffix) = s.suffix {
      value_children.push(
        text(suffix)
          .font(normal_font())
          .size(t.font_size_lg)
          .color(t.text_secondary)
          .into(),
      );
    }
    let value_row = row(value_children).spacing(6.0).align_y(Alignment::Center);

    lintel_lib_iced::widget::column![
      text(s.title)
        .font(normal_font())
        .size(t.font_size)
        .color(t.text_secondary),
      value_row
    ]
    .spacing(4.0)
    .into()
  }
}

/// A skeleton placeholder block.
pub struct Skeleton {
  theme: AntTheme,
  width: f32,
  height: f32,
  radius: f32,
}

impl Skeleton {
  /// Creates a skeleton bar.
  pub fn bar(width: f32, height: f32) -> Self {
    Self {
      theme: AntTheme::light(),
      width,
      height,
      radius: 4.0,
    }
  }

  /// Creates a circular skeleton (avatar placeholder).
  pub fn circle(size: f32) -> Self {
    Self {
      theme: AntTheme::light(),
      width: size,
      height: size,
      radius: size / 2.0,
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }
}

impl<'a, Message: 'static> From<Skeleton> for Element<'a, Message> {
  fn from(s: Skeleton) -> Self {
    let t = s.theme;
    container("")
      .width(s.width)
      .height(s.height)
      .style(move |_| container::Style {
        background: Some(Background::Color(t.fill_secondary)),
        border: Border {
          radius: s.radius.into(),
          width: 0.0,
          color: Color::TRANSPARENT,
        },
        ..Default::default()
      })
      .into()
  }
}
