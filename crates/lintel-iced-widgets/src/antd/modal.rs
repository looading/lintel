//! Ant Design [`Modal`](https://ant.design/components/modal-cn).
//!
//! Two delivery modes are supported:
//!
//! 1. **In-window overlay** — [`Modal::wrap`] layers the dialog over the
//!    current window content with the token scrim. This is the default and
//!    matches antd's web behavior.
//! 2. **Independent native window** — see [`crate::antd::dialog_window`] for
//!    the desktop-first variant: the same dialog body hosted in its own
//!    [`iced::window`], with a native title bar and taskbar entry.
//!
//! The dialog card swallows pointer presses so clicks inside it never reach the
//! scrim; the scrim closes the dialog only when `mask_closable` is set.

use lintel_lib_iced::widget::{button as iced_button, column, container, row, stack, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::button::{Button, ButtonVariant};
use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::tokens::AntTheme;
use crate::mouse_area::MouseArea;

/// A modal dialog.
pub struct Modal<'a, Message> {
  theme: AntTheme,
  open: bool,
  title: Option<String>,
  body: Option<Element<'a, Message>>,
  footer: Option<Element<'a, Message>>,
  width: f32,
  closable: bool,
  mask_closable: bool,
  on_close: Option<Message>,
  on_ok: Option<Message>,
  on_cancel: Option<Message>,
  ok_text: String,
  cancel_text: String,
  ok_loading: bool,
  ok_danger: bool,
  show_default_footer: bool,
}

impl<'a, Message: Clone + 'static> Modal<'a, Message> {
  /// Creates a modal (closed by default).
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      open: false,
      title: None,
      body: None,
      footer: None,
      width: 520.0,
      closable: true,
      mask_closable: true,
      on_close: None,
      on_ok: None,
      on_cancel: None,
      ok_text: "OK".to_string(),
      cancel_text: "Cancel".to_string(),
      ok_loading: false,
      ok_danger: false,
      show_default_footer: true,
    }
  }

  /// Sets the open state.
  pub fn open(mut self, open: bool) -> Self {
    self.open = open;
    self
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the title.
  pub fn title(mut self, title: impl Into<String>) -> Self {
    self.title = Some(title.into());
    self
  }

  /// Sets the body content.
  pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
    self.body = Some(body.into());
    self
  }

  /// Replaces the footer with custom content.
  pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
    self.footer = Some(footer.into());
    self.show_default_footer = false;
    self
  }

  /// Sets the dialog width (default 520).
  pub fn width(mut self, width: f32) -> Self {
    self.width = width;
    self
  }

  /// Toggles the close (X) button.
  pub fn closable(mut self, closable: bool) -> Self {
    self.closable = closable;
    self
  }

  /// Toggles closing on scrim click.
  pub fn mask_closable(mut self, mask_closable: bool) -> Self {
    self.mask_closable = mask_closable;
    self
  }

  /// Message sent by X, scrim and Escape (handled by the host subscription).
  pub fn on_close(mut self, message: Message) -> Self {
    self.on_close = Some(message);
    self
  }

  /// Sets the OK message (renders the default footer).
  pub fn on_ok(mut self, message: Message) -> Self {
    self.on_ok = Some(message);
    self
  }

  /// Sets the Cancel message (renders the default footer).
  pub fn on_cancel(mut self, message: Message) -> Self {
    self.on_cancel = Some(message);
    self
  }

  /// Sets the OK button label.
  pub fn ok_text(mut self, text: impl Into<String>) -> Self {
    self.ok_text = text.into();
    self
  }

  /// Sets the Cancel button label.
  pub fn cancel_text(mut self, text: impl Into<String>) -> Self {
    self.cancel_text = text.into();
    self
  }

  /// Shows a loading spinner on OK.
  pub fn ok_loading(mut self, loading: bool) -> Self {
    self.ok_loading = loading;
    self
  }

  /// Makes OK a danger button.
  pub fn ok_danger(mut self, danger: bool) -> Self {
    self.ok_danger = danger;
    self
  }

  /// Wraps `base` with the modal overlay when open; otherwise returns `base`.
  pub fn wrap(self, base: Element<'a, Message>) -> Element<'a, Message> {
    if !self.open {
      return base;
    }
    let overlay: Element<'a, Message> = self.into();
    stack![base, overlay].into()
  }

  fn dialog(self) -> Element<'a, Message> {
    let t = self.theme;

    // Header.
    let mut header_children: Vec<Element<'a, Message>> = Vec::new();
    let title_el: Element<'a, Message> = match self.title {
      Some(title) => text(title).font(bold_font()).size(t.font_size_lg).color(t.text).into(),
      None => container("").into(),
    };
    header_children.push(container(title_el).width(Length::Fill).into());

    if self.closable {
      let close = iced_button(crate::antd::util::fill_center(icon_inherit(Icon::Close, 16.0)))
        .padding(Padding::ZERO)
        .width(28.0)
        .height(28.0)
        .style(move |_theme, status| {
          let hovered = matches!(status, lintel_lib_iced::widget::button::Status::Hovered);
          iced_button::Style {
            background: hovered.then_some(Background::Color(t.fill_secondary)),
            text_color: t.text_tertiary,
            border: Border::default(),
            ..Default::default()
          }
        });
      let close = if let Some(msg) = &self.on_close {
        close.on_press(msg.clone())
      } else {
        close
      };
      header_children.push(close.into());
    }

    let header = row(header_children)
      .width(Length::Fill)
      .align_y(Alignment::Center)
      .padding(Padding {
        top: 18.0,
        right: 20.0,
        bottom: 12.0,
        left: 24.0,
      });

    let mut col = column![header];

    if let Some(body) = self.body {
      col = col.push(container(body).width(Length::Fill).padding(Padding {
        top: 0.0,
        right: 24.0,
        bottom: 12.0,
        left: 24.0,
      }));
    }

    // Footer.
    let footer: Option<Element<'a, Message>> = if let Some(custom) = self.footer {
      Some(custom)
    } else if self.show_default_footer && (self.on_ok.is_some() || self.on_cancel.is_some()) {
      let mut buttons: Vec<Element<'a, Message>> = Vec::new();
      buttons.push(container("").width(Length::Fill).into());
      if let Some(cancel) = self.on_cancel {
        buttons.push(
          Button::new(self.cancel_text)
            .theme(t)
            .size(crate::antd::util::Size::Middle)
            .on_press(cancel)
            .into(),
        );
      }
      if let Some(ok) = self.on_ok {
        let mut ok_btn = Button::new(self.ok_text)
          .theme(t)
          .variant(ButtonVariant::Primary)
          .danger(self.ok_danger)
          .loading(self.ok_loading)
          .on_press(ok);
        if self.ok_loading {
          ok_btn = ok_btn.disabled(true);
        }
        buttons.push(ok_btn.into());
      }
      let footer_row = row(buttons).spacing(8.0).align_y(Alignment::Center).width(Length::Fill);
      Some(
        container(footer_row)
          .width(Length::Fill)
          .padding(Padding {
            top: 8.0,
            right: 24.0,
            bottom: 20.0,
            left: 24.0,
          })
          .into(),
      )
    } else {
      None
    };
    if let Some(footer) = footer {
      col = col.push(footer);
    }

    let card = container(col.spacing(0.0))
      .width(self.width)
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

    // Swallow pointer events inside the card.
    MouseArea::new(card, Some("antd-modal-card".to_string()))
      .capture_clicks()
      .into()
  }
}

impl<'a, Message: Clone + 'static> From<Modal<'a, Message>> for Element<'a, Message> {
  fn from(modal: Modal<'a, Message>) -> Self {
    let t = modal.theme;
    let on_close = modal.on_close.clone();
    let mask_closable = modal.mask_closable;

    // Scrim button fills the window and paints the mask.
    let mut mask = iced_button(container("").width(Length::Fill).height(Length::Fill))
      .width(Length::Fill)
      .height(Length::Fill)
      .padding(Padding::ZERO)
      .style(move |_theme, _status| iced_button::Style {
        background: Some(Background::Color(t.mask)),
        text_color: Color::TRANSPARENT,
        border: Border::default(),
        shadow: Default::default(),
        snap: false,
      });
    if mask_closable {
      if let Some(msg) = on_close {
        mask = mask.on_press(msg);
      }
    }

    let dialog = modal.dialog();

    // Center the card; clicks in the centering layer outside the card fall
    // through to the scrim below.
    let center_layer = container(dialog)
      .width(Length::Fill)
      .height(Length::Fill)
      .align_x(Alignment::Center)
      .align_y(Alignment::Center)
      .padding(32.0);

    stack![mask, center_layer]
      .width(Length::Fill)
      .height(Length::Fill)
      .into()
  }
}

/// Returns `true` when `event` is an unmodified Escape key press.
pub fn is_escape(event: &lintel_lib_iced::Event) -> bool {
  use lintel_lib_iced::keyboard::{Event as KeyEvent, key};
  matches!(
    event,
    lintel_lib_iced::Event::Keyboard(KeyEvent::KeyPressed {
      key: key::Key::Named(key::Named::Escape),
      ..
    })
  )
}
