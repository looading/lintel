//! Ant Design [`Alert`](https://ant.design/components/alert-cn).

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Element, Length, Padding};

use crate::antd::icon::{Icon, icon, icon_inherit};
use crate::antd::tokens::{AntTheme, StatusKind};

/// Alert semantic type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertType {
  Success,
  #[default]
  Info,
  Warning,
  Error,
}

impl AlertType {
  fn status(self) -> StatusKind {
    match self {
      AlertType::Success => StatusKind::Success,
      AlertType::Info => StatusKind::Info,
      AlertType::Warning => StatusKind::Warning,
      AlertType::Error => StatusKind::Error,
    }
  }

  fn icon(self) -> Icon {
    match self {
      AlertType::Success => Icon::CheckCircle,
      AlertType::Info => Icon::InfoCircle,
      AlertType::Warning => Icon::Warning,
      AlertType::Error => Icon::CloseCircle,
    }
  }
}

/// An alert banner.
pub struct Alert<'a, Message> {
  theme: AntTheme,
  kind: AlertType,
  message: String,
  description: Option<String>,
  show_icon: bool,
  banner: bool,
  closable: bool,
  on_close: Option<Message>,
  action: Option<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> Alert<'a, Message> {
  /// Creates an alert with a single-line message.
  pub fn new(message: impl Into<String>) -> Self {
    Self {
      theme: AntTheme::light(),
      kind: AlertType::Info,
      message: message.into(),
      description: None,
      show_icon: true,
      banner: false,
      closable: false,
      on_close: None,
      action: None,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the semantic type.
  pub fn kind(mut self, kind: AlertType) -> Self {
    self.kind = kind;
    self
  }

  /// Sets the optional description (renders in a second line).
  pub fn description(mut self, description: impl Into<String>) -> Self {
    self.description = Some(description.into());
    self
  }

  /// Toggles the leading icon.
  pub fn show_icon(mut self, show: bool) -> Self {
    self.show_icon = show;
    self
  }

  /// Enables banner mode (no border, flatter fill).
  pub fn banner(mut self, banner: bool) -> Self {
    self.banner = banner;
    self
  }

  /// Makes the alert closable.
  pub fn closable(mut self, on_close: Message) -> Self {
    self.closable = true;
    self.on_close = Some(on_close);
    self
  }

  /// Adds an action element (e.g. a button).
  pub fn action(mut self, action: impl Into<Element<'a, Message>>) -> Self {
    self.action = Some(action.into());
    self
  }
}

impl<'a, Message: Clone + 'static> From<Alert<'a, Message>> for Element<'a, Message> {
  fn from(alert: Alert<'a, Message>) -> Self {
    let t = alert.theme;
    let status = alert.kind.status();
    let bg = t.status_bg(status);
    let border = t.status_border(status);
    let fg = t.status(status);

    let mut content_children: Vec<Element<'a, Message>> = Vec::new();

    if alert.show_icon {
      content_children.push(
        container(icon(alert.kind.icon(), 16.0, fg))
          .padding(Padding {
            top: 1.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
          })
          .into(),
      );
    }

    let mut text_children: Vec<Element<'a, Message>> = Vec::new();
    text_children.push(
      text(alert.message)
        .font(normal_font())
        .size(t.font_size)
        .color(t.text)
        .into(),
    );
    if let Some(desc) = alert.description {
      text_children.push(
        text(desc)
          .font(normal_font())
          .size(t.font_size)
          .line_height(t.line_height)
          .color(t.text_secondary)
          .into(),
      );
    }
    content_children.push(
      lintel_lib_iced::widget::column(text_children)
        .spacing(4.0)
        .width(Length::Fill)
        .into(),
    );

    if let Some(action) = alert.action {
      content_children.push(action);
    }

    if alert.closable {
      let close = iced_button(crate::antd::util::fill_center(icon_inherit(Icon::Close, 12.0)))
        .padding(Padding::ZERO)
        .width(20.0)
        .height(20.0)
        .style(move |_theme, _status| iced_button::Style {
          background: None,
          text_color: t.text_tertiary,
          border: Border::default(),
          ..Default::default()
        });
      let close = if let Some(msg) = alert.on_close {
        close.on_press(msg)
      } else {
        close
      };
      content_children.push(close.into());
    }

    let content = row(content_children)
      .spacing(10.0)
      .align_y(Alignment::Start)
      .width(Length::Fill);

    container(content)
      .width(Length::Fill)
      .padding(Padding {
        top: 8.0,
        right: 15.0,
        bottom: 8.0,
        left: 15.0,
      })
      .style(move |_| container::Style {
        background: Some(Background::Color(if alert.banner { t.fill_quaternary } else { bg })),
        border: Border {
          radius: t.radius_sm.into(),
          width: if alert.banner { 0.0 } else { 1.0 },
          color: border,
        },
        text_color: Some(t.text),
        ..Default::default()
      })
      .into()
  }
}

/// Convenience constructor.
pub fn alert<'a, Message: Clone + 'a>(message: impl Into<String>) -> Alert<'a, Message> {
  Alert::new(message)
}
