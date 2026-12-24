//! Ant Design [`Message`](https://ant.design/components/message-cn) —
//! top-center transient notices.
//!
//! The [`MessageCenter`] is plain owned state (no globals); the application
//! owns one and renders [`MessageCenter::overlay`] around its root view.
//! Auto-dismiss is cooperative: drive [`MessageCenter::tick`] from a timer
//! subscription (the gallery uses [`iced::time::every`]).

use std::time::{Duration, Instant};

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, column, container, row, stack, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::antd::icon::{Icon, icon, icon_inherit};
use crate::antd::tokens::{AntTheme, StatusKind};

/// Message semantic kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessageKind {
  #[default]
  Info,
  Success,
  Warning,
  Error,
  /// Loading (spinner-ish info icon; hosts may replace with [`Spin`](crate::antd::Spin)).
  Loading,
}

impl MessageKind {
  fn status(self) -> StatusKind {
    match self {
      MessageKind::Success => StatusKind::Success,
      MessageKind::Warning => StatusKind::Warning,
      MessageKind::Error => StatusKind::Error,
      MessageKind::Info | MessageKind::Loading => StatusKind::Info,
    }
  }

  fn icon(self) -> Icon {
    match self {
      MessageKind::Success => Icon::CheckCircle,
      MessageKind::Warning => Icon::Warning,
      MessageKind::Error => Icon::CloseCircle,
      MessageKind::Info | MessageKind::Loading => Icon::InfoCircle,
    }
  }
}

/// One live message.
#[derive(Debug, Clone)]
pub struct MessageNotice {
  pub id: u64,
  pub kind: MessageKind,
  pub content: String,
  pub duration: Duration,
  pub created_at: Instant,
}

/// Owned message queue.
#[derive(Debug)]
pub struct MessageCenter {
  theme: AntTheme,
  next_id: u64,
  notices: Vec<MessageNotice>,
  default_duration: Duration,
  max_count: usize,
}

impl Default for MessageCenter {
  fn default() -> Self {
    Self::new()
  }
}

impl MessageCenter {
  /// Creates an empty center with the light theme.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      next_id: 1,
      notices: Vec::new(),
      default_duration: Duration::from_secs(3),
      max_count: 5,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Updates the theme in place (e.g. on appearance switch).
  pub fn set_theme(&mut self, theme: AntTheme) {
    self.theme = theme;
  }

  /// Sets the default duration (antd default 3s).
  pub fn duration(mut self, duration: Duration) -> Self {
    self.default_duration = duration;
    self
  }

  /// Sets the maximum simultaneously visible messages.
  pub fn max_count(mut self, max: usize) -> Self {
    self.max_count = max.max(1);
    self
  }

  /// Shows a message and returns its id.
  pub fn push(&mut self, kind: MessageKind, content: impl Into<String>) -> u64 {
    let id = self.next_id;
    self.next_id += 1;
    self.notices.push(MessageNotice {
      id,
      kind,
      content: content.into(),
      duration: self.default_duration,
      created_at: Instant::now(),
    });
    while self.notices.len() > self.max_count {
      self.notices.remove(0);
    }
    id
  }

  /// Convenience constructors.
  pub fn success(&mut self, content: impl Into<String>) -> u64 {
    self.push(MessageKind::Success, content)
  }
  pub fn info(&mut self, content: impl Into<String>) -> u64 {
    self.push(MessageKind::Info, content)
  }
  pub fn warning(&mut self, content: impl Into<String>) -> u64 {
    self.push(MessageKind::Warning, content)
  }
  pub fn error(&mut self, content: impl Into<String>) -> u64 {
    self.push(MessageKind::Error, content)
  }

  /// Dismisses a message by id.
  pub fn dismiss(&mut self, id: u64) {
    self.notices.retain(|n| n.id != id);
  }

  /// Removes expired messages; returns the ids that expired.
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

  /// Current notices.
  pub fn notices(&self) -> &[MessageNotice] {
    &self.notices
  }

  /// Renders the top-center message stack over `base`.
  pub fn overlay<'a, Message: Clone + 'static>(
    &self,
    base: Element<'a, Message>,
    on_close: impl Fn(u64) -> Message + 'a,
  ) -> Element<'a, Message> {
    if self.notices.is_empty() {
      return base;
    }
    let t = self.theme;

    let mut items: Vec<Element<'a, Message>> = Vec::new();
    for notice in &self.notices {
      let color = t.status(notice.kind.status());
      let icon_el = icon(notice.kind.icon(), 16.0, color);

      let pill = container(
        row![
          icon_el,
          text(notice.content.clone())
            .font(normal_font())
            .size(t.font_size)
            .color(t.text),
          iced_button(crate::antd::util::fill_center(icon_inherit(Icon::Close, 11.0)))
            .padding(Padding::ZERO)
            .width(18.0)
            .height(18.0)
            .style(move |_theme, _status| iced_button::Style {
              background: None,
              text_color: t.text_quaternary,
              border: Border::default(),
              ..Default::default()
            })
            .on_press(on_close(notice.id)),
        ]
        .spacing(8.0)
        .align_y(Alignment::Center),
      )
      .padding(Padding {
        top: 9.0,
        right: 12.0,
        bottom: 9.0,
        left: 16.0,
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

      items.push(pill.into());
    }

    let stack_col = column(items).spacing(12.0).align_x(Alignment::Center);
    let layer = container(stack_col)
      .width(Length::Fill)
      .height(Length::Fill)
      .align_x(Alignment::Center)
      .align_y(Alignment::Start)
      .padding(Padding {
        top: 16.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
      });

    stack![base, layer].into()
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::Duration;

  #[test]
  fn push_assigns_incrementing_ids_and_dismiss_removes() {
    let mut center = MessageCenter::new();
    let a = center.success("a");
    let b = center.info("b");
    assert_eq!(a, 1);
    assert_eq!(b, 2);
    assert_eq!(center.notices().len(), 2);
    center.dismiss(a);
    assert_eq!(center.notices().len(), 1);
    assert_eq!(center.notices()[0].id, 2);
  }

  #[test]
  fn tick_expires_only_old_notices() {
    let mut center = MessageCenter::new().duration(Duration::from_secs(1));
    let id = center.push(MessageKind::Info, "old");
    // Rewrite the timestamp to 2 seconds in the past.
    center.notices[0].created_at = Instant::now() - Duration::from_secs(2);
    let expired = center.tick(Instant::now());
    assert_eq!(expired, vec![id]);
    assert!(center.notices().is_empty());
  }

  #[test]
  fn max_count_drops_oldest() {
    let mut center = MessageCenter::new().max_count(2);
    center.push(MessageKind::Info, "1");
    center.push(MessageKind::Info, "2");
    center.push(MessageKind::Info, "3");
    assert_eq!(center.notices().len(), 2);
    assert_eq!(center.notices()[0].content, "2");
    assert_eq!(center.notices()[1].content, "3");
  }
}
