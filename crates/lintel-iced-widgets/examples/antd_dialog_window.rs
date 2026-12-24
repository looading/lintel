//! Demonstrates the desktop-first **independent native dialog window** mode.
//!
//! Run with:
//! ```sh
//! cargo run -p lintel-iced-widgets --example antd_dialog_window
//! ```
//!
//! The main window hosts a button that opens a real [`iced::window`] via
//! [`antd::open_dialog`]. Because `iced::daemon` routes views by window id,
//! the dialog window renders the Ant-styled [`antd::Dialog`] body while the
//! main window renders the launcher. Closing via the native title bar or the
//! Cancel button is wired through `window::close`.

use iced::widget::{column, container, text};
use iced::{Alignment, Element, Length, Subscription, Task, window};
use lintel_iced_widgets::antd::*;
use lintel_lib_iced::iced;

struct State {
  theme: AntTheme,
  dialog_id: Option<window::Id>,
  name: String,
  confirmed: bool,
}

#[derive(Debug, Clone)]
enum Message {
  Open,
  Name(String),
  Confirm,
  Cancel,
  CloseRequested(window::Id),
  Noop,
}

impl State {
  fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      dialog_id: None,
      name: String::new(),
      confirmed: false,
    }
  }
}

fn main() -> iced::Result {
  iced::daemon(State::new, update, view)
    .title(|state: &State, _id: window::Id| {
      if state.dialog_id.is_some() {
        "Edit item".to_string()
      } else {
        "Dialog window demo".to_string()
      }
    })
    .subscription(|_state: &State| window::close_requests().map(Message::CloseRequested))
    .run()
}

fn update(state: &mut State, message: Message) -> Task<Message> {
  match message {
    Message::Open => {
      let (id, task) = open_dialog(DialogSettings::new("Edit item", 460.0, 320.0));
      state.dialog_id = Some(id);
      task.map(|_| Message::Noop)
    }
    Message::Name(name) => {
      state.name = name;
      Task::none()
    }
    Message::Confirm => {
      state.confirmed = true;
      if let Some(id) = state.dialog_id.take() {
        return window::close::<Message>(id);
      }
      Task::none()
    }
    Message::Cancel | Message::Noop => {
      if let Some(id) = state.dialog_id.take() {
        return window::close::<Message>(id);
      }
      Task::none()
    }
    Message::CloseRequested(id) => {
      if state.dialog_id == Some(id) {
        state.dialog_id = None;
        window::close::<Message>(id)
      } else {
        Task::none()
      }
    }
  }
}

fn view(state: &State, id: window::Id) -> Element<'_, Message> {
  if state.dialog_id == Some(id) {
    Dialog::new()
      .theme(state.theme)
      .title("Edit item")
      .body(
        column![
          text("This is a separate native window with its own title bar and taskbar entry.").size(14.0),
          Input::new(&state.name, Message::Name)
            .theme(state.theme)
            .placeholder("Item name"),
        ]
        .spacing(12.0),
      )
      .ok_text("Save")
      .cancel_text("Cancel")
      .on_ok(Message::Confirm)
      .on_cancel(Message::Cancel)
      .into()
  } else {
    let status = if state.confirmed {
      "Last dialog: confirmed"
    } else {
      "No dialog confirmed yet"
    };
    container(
      column![
        text("Independent dialog windows").size(22.0),
        text(status).size(14.0).color(state.theme.text_secondary),
        Button::new("Open native dialog")
          .theme(state.theme)
          .on_press(Message::Open),
      ]
      .spacing(16.0)
      .align_x(Alignment::Start),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(32.0)
    .style(move |_| container::Style {
      background: Some(iced::Background::Color(state.theme.bg_layout)),
      ..Default::default()
    })
    .into()
  }
}
