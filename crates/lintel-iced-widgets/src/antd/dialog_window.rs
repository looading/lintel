//! Desktop-native dialog windows.
//!
//! This is the desktop adaptation called for by the task: instead of rendering
//! every modal as an in-window overlay (the web/antd default), dialogs that
//! need focus, a title bar, a taskbar entry or a separate lifecycle can be
//! opened as a real [`iced::window`].
//!
//! The host application routes [`iced::window::Id`]s in its `view`/`update`
//! (iced's `application` builder already passes the window id to `view`).
//! A minimal wiring looks like:
//!
//! ```ignore
//! let (id, task) = lintel_iced_widgets::antd::dialog_window::open(
//!     DialogSettings::new("Edit item", 520.0, 360.0),
//! );
//! // store `id`; map `task` into your Message type.
//!
//! fn view(&self, window: window::Id) -> Element<'_, Message> {
//!     if window == self.dialog_id {
//!         Dialog::new()
//!             .theme(self.theme)
//!             .body(form)
//!             .on_cancel(Message::CloseDialog)
//!             .on_ok(Message::ConfirmDialog)
//!             .into()
//!     } else {
//!         main_view()
//!     }
//! }
//! ```
//!
//! Closing the window via the native title bar delivers
//! [`window::Event::CloseRequested`]; the host should clear its stored id.

use lintel_lib_iced::widget::{column, container, row, text};
use lintel_lib_iced::{
  Alignment, Background, Border, Element, Length, Padding, Size, Task,
  window::{self, Id},
};

use crate::antd::button::{Button, ButtonVariant};
use crate::antd::tokens::AntTheme;
use crate::antd::util::Size as ControlSize;

/// Settings for an independent dialog window.
#[derive(Debug, Clone)]
pub struct DialogSettings {
  pub title: String,
  pub width: f32,
  pub height: f32,
  pub resizable: bool,
  pub decorations: bool,
  pub minimizable: bool,
  pub maximizable: bool,
  pub center: bool,
}

impl DialogSettings {
  /// Creates settings with the Ant modal default width (520).
  pub fn new(title: impl Into<String>, width: f32, height: f32) -> Self {
    Self {
      title: title.into(),
      width,
      height,
      resizable: false,
      decorations: true,
      minimizable: true,
      maximizable: false,
      center: true,
    }
  }

  /// Whether the window has native decorations (title bar).
  pub fn decorations(mut self, decorations: bool) -> Self {
    self.decorations = decorations;
    self
  }

  /// Whether the window is resizable.
  pub fn resizable(mut self, resizable: bool) -> Self {
    self.resizable = resizable;
    self
  }
}

/// Opens a new dialog window and returns its id plus the open task.
pub fn open(settings: DialogSettings) -> (Id, Task<Id>) {
  // This fork's `window::Settings` has no title field; the host's
  // `Application::title` (or `title` view-builder callback) supplies the
  // per-window title by routing on the returned id. `DialogSettings.title`
  // is still available to the host for that routing / the in-body heading.
  let iced_settings = window::Settings {
    size: Size::new(settings.width, settings.height),
    resizable: settings.resizable,
    decorations: settings.decorations,
    minimizable: settings.minimizable,
    ..Default::default()
  };

  let (id, task) = window::open(iced_settings);

  if settings.center {
    // Center after the window reports its size; reuse the crate helper.
    let centered = crate::window::center::<Id>(id);
    let task = task.chain(centered);
    return (id, task);
  }

  (id, task)
}

/// The content of an independent dialog window.
///
/// Unlike [`crate::antd::modal::Modal`], this renders no scrim — the native
/// window itself is the boundary. It provides an Ant-styled body and optional
/// footer action row.
pub struct Dialog<'a, Message> {
  theme: AntTheme,
  title: Option<String>,
  body: Option<Element<'a, Message>>,
  footer: Option<Element<'a, Message>>,
  on_ok: Option<Message>,
  on_cancel: Option<Message>,
  ok_text: String,
  cancel_text: String,
  ok_danger: bool,
}

impl<'a, Message: Clone + 'static> Dialog<'a, Message> {
  /// Creates an empty dialog.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      title: None,
      body: None,
      footer: None,
      on_ok: None,
      on_cancel: None,
      ok_text: "OK".to_string(),
      cancel_text: "Cancel".to_string(),
      ok_danger: false,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets an in-body title (the native window title is set via settings).
  pub fn title(mut self, title: impl Into<String>) -> Self {
    self.title = Some(title.into());
    self
  }

  /// Sets the body.
  pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
    self.body = Some(body.into());
    self
  }

  /// Replaces the footer.
  pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
    self.footer = Some(footer.into());
    self
  }

  /// Sets the OK action.
  pub fn on_ok(mut self, message: Message) -> Self {
    self.on_ok = Some(message);
    self
  }

  /// Sets the Cancel action.
  pub fn on_cancel(mut self, message: Message) -> Self {
    self.on_cancel = Some(message);
    self
  }

  /// Sets OK label.
  pub fn ok_text(mut self, text: impl Into<String>) -> Self {
    self.ok_text = text.into();
    self
  }

  /// Sets Cancel label.
  pub fn cancel_text(mut self, text: impl Into<String>) -> Self {
    self.cancel_text = text.into();
    self
  }

  /// Makes OK danger-styled.
  pub fn ok_danger(mut self, danger: bool) -> Self {
    self.ok_danger = danger;
    self
  }
}

impl<'a, Message: Clone + 'static> Default for Dialog<'a, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, Message: Clone + 'static> From<Dialog<'a, Message>> for Element<'a, Message> {
  fn from(dialog: Dialog<'a, Message>) -> Self {
    let t = dialog.theme;

    let mut content: Vec<Element<'a, Message>> = Vec::new();

    if let Some(title) = dialog.title {
      content.push(
        text(title)
          .font(lintel_lib_iced::bold_font())
          .size(t.font_size_lg)
          .color(t.text)
          .into(),
      );
      content.push(
        container("")
          .width(Length::Fill)
          .height(1.0)
          .style(move |_| container::Style {
            background: Some(Background::Color(t.border_secondary)),
            ..Default::default()
          })
          .into(),
      );
    }

    if let Some(body) = dialog.body {
      content.push(body);
    }

    let footer: Option<Element<'a, Message>> = if let Some(custom) = dialog.footer {
      Some(custom)
    } else if dialog.on_ok.is_some() || dialog.on_cancel.is_some() {
      let mut buttons: Vec<Element<'a, Message>> = vec![container("").width(Length::Fill).into()];
      if let Some(cancel) = dialog.on_cancel {
        buttons.push(
          Button::new(dialog.cancel_text)
            .theme(t)
            .size(ControlSize::Middle)
            .on_press(cancel)
            .into(),
        );
      }
      if let Some(ok) = dialog.on_ok {
        buttons.push(
          Button::new(dialog.ok_text)
            .theme(t)
            .variant(ButtonVariant::Primary)
            .danger(dialog.ok_danger)
            .on_press(ok)
            .into(),
        );
      }
      Some(
        row(buttons)
          .spacing(8.0)
          .align_y(Alignment::Center)
          .width(Length::Fill)
          .into(),
      )
    } else {
      None
    };

    if let Some(footer) = footer {
      content.push(
        container(footer)
          .width(Length::Fill)
          .padding(Padding {
            top: t.padding_md,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
          })
          .into(),
      );
    }

    let inner = column(content)
      .spacing(t.padding_md)
      .width(Length::Fill)
      .padding(t.padding_lg);

    container(inner)
      .width(Length::Fill)
      .height(Length::Fill)
      .style(move |_| container::Style {
        background: Some(Background::Color(t.bg_container)),
        text_color: Some(t.text),
        border: Border::default(),
        ..Default::default()
      })
      .into()
  }
}

/// A small "confirm" dialog descriptor for the common OK/Cancel case.
pub fn confirm_settings(title: impl Into<String>) -> DialogSettings {
  DialogSettings::new(title, 420.0, 200.0)
}
