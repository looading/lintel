//! Ant Design [`Notification`](https://ant.design/components/notification-cn)
//! — top-right (or bottom-right) rich notices with title and description.

use std::time::{Duration, Instant};

use lintel_lib_iced::widget::{button as iced_button, column, container, row, stack, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::icon::{Icon, icon, icon_inherit};
use crate::antd::tokens::{AntTheme, StatusKind};

/// Notification placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotificationPlacement {
  #[default]
  TopRight,
  BottomRight,
  TopLeft,
  BottomLeft,
}

/// A notification record.
#[derive(Debug, Clone)]
pub struct NotificationNotice {
  pub id: u64,
  pub kind: StatusKind,
  pub title: String,
  pub description: Option<String>,
  pub duration: Duration,
  pub created_at: Instant,
}

/// Owned notification queue.
#[derive(Debug)]
pub struct NotificationCenter {
  theme: AntTheme,
  next_id: u64,
  notices: Vec<NotificationNotice>,
  duration: Duration,
  placement: NotificationPlacement,
  width: f32,
}

impl Default for NotificationCenter {
  fn default() -> Self {
    Self::new()
  }
}

impl NotificationCenter {
  /// Creates a center.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      next_id: 1,
      notices: Vec::new(),
      duration: Duration::from_millis(4500),
      placement: NotificationPlacement::TopRight,
      width: 384.0,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Updates the theme in place.
  pub fn set_theme(&mut self, theme: AntTheme) {
    self.theme = theme;
  }

  /// Sets auto-dismiss duration.
  pub fn duration(mut self, duration: Duration) -> Self {
    self.duration = duration;
    self
  }

  /// Sets placement.
  pub fn placement(mut self, placement: NotificationPlacement) -> Self {
    self.placement = placement;
    self
  }

  /// Sets card width.
  pub fn width(mut self, width: f32) -> Self {
    self.width = width;
    self
  }

  /// Pushes a notification.
  pub fn push(&mut self, kind: StatusKind, title: impl Into<String>, description: Option<String>) -> u64 {
    let id = self.next_id;
    self.next_id += 1;
    self.notices.push(NotificationNotice {
      id,
      kind,
      title: title.into(),
      description,
      duration: self.duration,
      created_at: Instant::now(),
    });
    id
  }

  /// Success helper.
  pub fn success(&mut self, title: impl Into<String>, description: impl Into<String>) -> u64 {
    self.push(StatusKind::Success, title, Some(description.into()))
  }

  /// Dismisses by id.
  pub fn dismiss(&mut self, id: u64) {
    self.notices.retain(|n| n.id != id);
  }

  /// Removes expired notices.
  pub fn tick(&mut self, now: Instant) -> Vec<u64> {
    let mut expired = Vec::new();
    self.notices.retain(|n| {
      let alive = now.duration_since(n.created_at) < n.duration;
      if !alive {
        expired.push(n.id);
      }
      alive
    });
    expired
  }

  /// Overlays the notification stack over `base`.
  pub fn overlay<'a, Message: Clone + 'static>(
    &self,
    base: Element<'a, Message>,
    on_close: impl Fn(u64) -> Message + 'a,
  ) -> Element<'a, Message> {
    if self.notices.is_empty() {
      return base;
    }
    let t = self.theme;

    let mut cards: Vec<Element<'a, Message>> = Vec::new();
    for n in &self.notices {
      let color = t.status(n.kind);
      let icon_kind = match n.kind {
        StatusKind::Success => Icon::CheckCircle,
        StatusKind::Info => Icon::InfoCircle,
        StatusKind::Warning => Icon::Warning,
        StatusKind::Error => Icon::CloseCircle,
      };

      let close = iced_button(crate::antd::util::fill_center(icon_inherit(Icon::Close, 13.0)))
        .padding(Padding::ZERO)
        .width(22.0)
        .height(22.0)
        .style(move |_theme, _status| iced_button::Style {
          background: None,
          text_color: t.text_tertiary,
          border: Border::default(),
          ..Default::default()
        })
        .on_press(on_close(n.id));

      let mut body: Vec<Element<'a, Message>> = Vec::new();
      body.push(
        text(n.title.clone())
          .font(bold_font())
          .size(t.font_size)
          .color(t.text)
          .into(),
      );
      if let Some(desc) = &n.description {
        body.push(
          text(desc.clone())
            .font(normal_font())
            .size(t.font_size)
            .line_height(t.line_height)
            .color(t.text_secondary)
            .into(),
        );
      }

      let head = row![
        icon(icon_kind, 20.0, color),
        column(body).spacing(4.0).width(Length::Fill),
        close,
      ]
      .spacing(12.0)
      .align_y(Alignment::Start)
      .width(Length::Fill);

      let card = container(head)
        .width(self.width)
        .padding(Padding {
          top: 16.0,
          right: 16.0,
          bottom: 16.0,
          left: 20.0,
        })
        .style(move |_| container::Style {
          background: Some(Background::Color(t.bg_elevated)),
          border: Border {
            radius: t.radius_lg.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
          },
          shadow: t.shadow_elevated,
          text_color: Some(t.text),
          ..Default::default()
        });

      cards.push(card.into());
    }

    let stack_col = column(cards).spacing(16.0);
    let (align_x, align_y) = match self.placement {
      NotificationPlacement::TopRight | NotificationPlacement::BottomRight => (Alignment::End, Alignment::Start),
      NotificationPlacement::TopLeft | NotificationPlacement::BottomLeft => (Alignment::Start, Alignment::Start),
    };
    let vertical = match self.placement {
      NotificationPlacement::TopRight | NotificationPlacement::TopLeft => Alignment::Start,
      NotificationPlacement::BottomRight | NotificationPlacement::BottomLeft => Alignment::End,
    };

    let layer = container(stack_col)
      .width(Length::Fill)
      .height(Length::Fill)
      .align_x(align_x)
      .align_y(vertical)
      .padding(24.0);
    let _ = align_y;

    stack![base, layer].into()
  }
}
