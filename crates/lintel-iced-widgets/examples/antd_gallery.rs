//! Ant Design–style widget gallery for Lintel.
//!
//! Run with:
//! ```sh
//! cargo run -p lintel-iced-widgets --example antd_gallery
//! ```
//!
//! It exercises the whole [`lintel_iced_widgets::antd`] suite with interactive
//! state, including light/dark token switching, the in-window [`Modal`] /
//! [`Drawer`], and the [`MessageCenter`] / [`NotificationCenter`] overlays.

use std::time::{Duration, Instant};

use iced::widget::{column, container, row, scrollable, text};
use iced::{Alignment, Element, Length, Subscription, Task};
use lintel_iced_widgets::antd::*;
use lintel_lib_iced::iced;

pub fn main() -> iced::Result {
  iced::application(App::new, App::update, App::view)
    .subscription(App::subscription)
    .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fruit {
  Apple,
  Banana,
  Cherry,
  Date,
}

impl std::fmt::Display for Fruit {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(
      f,
      "{}",
      match self {
        Fruit::Apple => "Apple",
        Fruit::Banana => "Banana",
        Fruit::Cherry => "Cherry",
        Fruit::Date => "Date",
      }
    )
  }
}

#[derive(Debug, Clone)]
enum Message {
  Noop,
  ToggleTheme,
  Nav(usize),
  ButtonClick,
  Name(String),
  Age(f64),
  Email(String),
  Checked(bool),
  Radio(usize),
  Switch(bool),
  Slider(f64),
  Seg(usize),
  Fruit(Option<Fruit>),
  Tabs(usize),
  Page(usize),
  ModalOpen,
  ModalClose,
  ModalOk,
  DrawerOpen,
  DrawerClose,
  ShowMessage(MessageKind),
  ShowNotification,
  MsgClose(u64),
  NotifClose(u64),
  Tick,
}

struct App {
  dark: bool,
  theme: AntTheme,
  nav: usize,
  name: String,
  age: f64,
  email: String,
  checked: bool,
  radio: usize,
  switched: bool,
  slider: f64,
  seg: usize,
  fruit: Option<Fruit>,
  tabs: usize,
  page: usize,
  modal_open: bool,
  drawer_open: bool,
  messages: MessageCenter,
  notifications: NotificationCenter,
}

impl App {
  fn new() -> Self {
    Self {
      dark: false,
      theme: AntTheme::light(),
      nav: 0,
      name: String::new(),
      age: 18.0,
      email: String::new(),
      checked: true,
      radio: 0,
      switched: true,
      slider: 42.0,
      seg: 1,
      fruit: Some(Fruit::Apple),
      tabs: 0,
      page: 2,
      modal_open: false,
      drawer_open: false,
      messages: MessageCenter::new(),
      notifications: NotificationCenter::new(),
    }
  }

  fn subscription(&self) -> Subscription<Message> {
    iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick)
  }

  fn update(&mut self, message: Message) -> Task<Message> {
    match message {
      Message::Noop => {}
      Message::ToggleTheme => {
        self.dark = !self.dark;
        self.theme = if self.dark { AntTheme::dark() } else { AntTheme::light() };
        self.messages.set_theme(self.theme);
        self.notifications.set_theme(self.theme);
      }
      Message::Nav(i) => self.nav = i,
      Message::ButtonClick => {
        self.messages.success("Button clicked");
      }
      Message::Name(s) => self.name = s,
      Message::Age(v) => self.age = v,
      Message::Email(s) => self.email = s,
      Message::Checked(v) => self.checked = v,
      Message::Radio(v) => self.radio = v,
      Message::Switch(v) => self.switched = v,
      Message::Slider(v) => self.slider = v,
      Message::Seg(v) => self.seg = v,
      Message::Fruit(v) => self.fruit = v,
      Message::Tabs(v) => self.tabs = v,
      Message::Page(v) => self.page = v,
      Message::ModalOpen => self.modal_open = true,
      Message::ModalClose => self.modal_open = false,
      Message::ModalOk => {
        self.modal_open = false;
        self.messages.success("Modal confirmed");
      }
      Message::DrawerOpen => self.drawer_open = true,
      Message::DrawerClose => self.drawer_open = false,
      Message::ShowMessage(kind) => {
        self.messages.push(kind, format!("This is a {:?} message", kind));
      }
      Message::ShowNotification => {
        self
          .notifications
          .success("Notification title", "This is a rich notification description.");
      }
      Message::MsgClose(id) => self.messages.dismiss(id),
      Message::NotifClose(id) => self.notifications.dismiss(id),
      Message::Tick => {
        let now = Instant::now();
        self.messages.tick(now);
        self.notifications.tick(now);
      }
    }
    Task::none()
  }

  fn view(&self) -> Element<'_, Message> {
    let t = self.theme;

    let sidebar = self.sidebar();
    let content = self.content();

    let body = row![
      container(sidebar)
        .width(240.0)
        .height(Length::Fill)
        .style(move |_| container::Style {
          background: Some(iced::Background::Color(t.bg_container)),
          border: iced::Border {
            radius: 0.0.into(),
            width: 1.0,
            color: t.border_secondary,
          },
          ..Default::default()
        }),
      scrollable(container(content).padding(24.0).width(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let header = self.header();
    let root = column![header, body].width(Length::Fill).height(Length::Fill);

    // Modal overlay.
    let modal = Modal::new()
      .theme(t)
      .open(self.modal_open)
      .title("Edit profile")
      .body(
        column![
          self.field(
            "Name",
            Input::new(&self.name, Message::Name)
              .theme(t)
              .placeholder("Jane Doe")
              .clearable(true)
          ),
          self.field(
            "Email",
            Input::new(&self.email, Message::Email)
              .theme(t)
              .placeholder("jane@example.com")
          ),
        ]
        .spacing(16.0),
      )
      .ok_text("Save")
      .on_ok(Message::ModalOk)
      .on_cancel(Message::ModalClose)
      .on_close(Message::ModalClose);
    let with_modal = modal.wrap(root.into());

    // Drawer overlay.
    let drawer = Drawer::new()
      .theme(t)
      .open(self.drawer_open)
      .title("Details")
      .body(
        column![
          Alert::new("Drawer content")
            .theme(t)
            .kind(AlertType::Info)
            .description("This drawer slides from the right and supports arbitrary content."),
          Progress::line(self.slider as f32).theme(t),
        ]
        .spacing(16.0),
      )
      .footer(row![
        container("").width(Length::Fill),
        Button::new("Close").theme(t).on_press(Message::DrawerClose),
      ])
      .on_close(Message::DrawerClose);
    let with_drawer = drawer.wrap(with_modal);

    // Global feedback layers (centers already carry the current theme).
    let with_messages = self.messages.overlay(with_drawer, Message::MsgClose);
    self.notifications.overlay(with_messages, Message::NotifClose)
  }

  fn header(&self) -> Element<'_, Message> {
    let t = self.theme;
    let title = text("Lintel · Ant Design widgets")
      .font(iced::Font {
        weight: iced::font::Weight::Bold,
        ..iced::Font::DEFAULT
      })
      .size(18.0)
      .color(t.text);

    let theme_btn = Button::new(if self.dark { "Light" } else { "Dark" })
      .theme(t)
      .icon(if self.dark { Icon::Star } else { Icon::Setting })
      .on_press(Message::ToggleTheme);

    container(
      row![title, container("").width(Length::Fill), theme_btn]
        .spacing(12.0)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([14.0, 24.0])
    .style(move |_| container::Style {
      background: Some(iced::Background::Color(t.bg_container)),
      border: iced::Border {
        radius: 0.0.into(),
        width: 1.0,
        color: t.border_secondary,
      },
      ..Default::default()
    })
    .into()
  }

  fn sidebar(&self) -> Element<'_, Message> {
    let t = self.theme;
    let entries = [
      ("General", Icon::Home),
      ("Inputs", Icon::Edit),
      ("Data display", Icon::Folder),
      ("Feedback", Icon::Bell),
      ("Navigation", Icon::Menu),
    ];
    let mut menu = Menu::<Message>::new().theme(t).selected(Some(self.nav));
    for (label, icon) in entries.iter() {
      menu = menu.entry(MenuEntry::item(*label).icon(*icon));
    }
    menu = menu.on_select(Message::Nav);

    let caption = container(text("Components").size(12.0).color(t.text_tertiary)).padding(iced::Padding {
      top: 16.0,
      right: 16.0,
      bottom: 4.0,
      left: 16.0,
    });
    column![caption, menu].into()
  }

  fn content(&self) -> Element<'_, Message> {
    let t = self.theme;
    match self.nav {
      0 => self.section_general(),
      1 => self.section_inputs(),
      2 => self.section_display(),
      3 => self.section_feedback(),
      _ => self.section_navigation(),
    }
  }

  fn heading(&self, title: impl Into<String>, subtitle: impl Into<String>) -> Element<'static, Message> {
    let t = self.theme;
    column![
      text(title.into())
        .font(iced::Font {
          weight: iced::font::Weight::Bold,
          ..iced::Font::DEFAULT
        })
        .size(24.0)
        .color(t.text),
      text(subtitle.into()).size(13.0).color(t.text_secondary),
    ]
    .spacing(4.0)
    .into()
  }

  fn card(&self, title: impl Into<String>, body: impl Into<Element<'static, Message>>) -> Element<'static, Message> {
    Card::titled(title)
      .theme(self.theme)
      .body(body)
      .width(Length::Fill)
      .into()
  }

  fn section_general(&self) -> Element<'_, Message> {
    let t = self.theme;
    let buttons = column![
      row![
        Button::new("Primary").theme(t).on_press(Message::ButtonClick),
        Button::new("Default").theme(t).on_press(Message::ButtonClick),
        Button::new("Dashed")
          .theme(t)
          .variant(ButtonVariant::Dashed)
          .on_press(Message::ButtonClick),
        Button::new("Text")
          .theme(t)
          .variant(ButtonVariant::Text)
          .on_press(Message::ButtonClick),
        Button::new("Link")
          .theme(t)
          .variant(ButtonVariant::Link)
          .on_press(Message::ButtonClick),
        Button::new("Danger")
          .theme(t)
          .danger(true)
          .on_press(Message::ButtonClick),
      ]
      .spacing(8.0),
      row![
        Button::new("Small")
          .theme(t)
          .size(Size::Small)
          .on_press(Message::ButtonClick),
        Button::new("Middle").theme(t).on_press(Message::ButtonClick),
        Button::new("Large")
          .theme(t)
          .size(Size::Large)
          .on_press(Message::ButtonClick),
        Button::new("Loading").theme(t).loading(true),
        Button::icon_only(Icon::Search).theme(t).on_press(Message::ButtonClick),
      ]
      .spacing(8.0),
      row![
        Button::new("Icon + label")
          .theme(t)
          .icon(Icon::Download)
          .on_press(Message::ButtonClick),
        Tooltip::new(
          "Save changes",
          Button::new("Hover me").theme(t).on_press(Message::ButtonClick)
        )
        .theme(t),
      ]
      .spacing(8.0),
    ]
    .spacing(16.0);

    let tags = row![
      Tag::new("Default").theme(t),
      Tag::new("Success")
        .theme(t)
        .color(TagColor::Status(StatusKind::Success)),
      Tag::new("Processing")
        .theme(t)
        .color(TagColor::Status(StatusKind::Info)),
      Tag::new("Warning")
        .theme(t)
        .color(TagColor::Status(StatusKind::Warning)),
      Tag::new("Error").theme(t).color(TagColor::Status(StatusKind::Error)),
      Tag::new("Blue").theme(t).color(TagColor::Palette(PaletteColor::Blue)),
      Tag::new("Purple inverse")
        .theme(t)
        .color(TagColor::PaletteInverse(PaletteColor::Purple)),
      Tag::new("Closeable").theme(t).closeable(Message::Noop),
    ]
    .spacing(8.0);

    let badges = row![
      Badge::new(Avatar::text("L").theme(t)).theme(t).count(5),
      Badge::new(Avatar::icon(Icon::Bell).theme(t).background(t.color_warning))
        .theme(t)
        .dot(true),
      Badge::new(Button::new("Inbox").theme(t).on_press(Message::ButtonClick))
        .theme(t)
        .count(120)
        .overflow_count(99),
      StatusBadge::new(BadgeStatus::Success).theme(t).text("Running"),
      StatusBadge::new(BadgeStatus::Error).theme(t).text("Failed"),
    ]
    .spacing(24.0)
    .align_y(Alignment::Center);

    column![
      self.heading(
        "General",
        "Buttons, tags, badges and tooltips following Ant Design 5 tokens."
      ),
      self.card("Button", buttons),
      self.card("Tag", tags),
      self.card("Badge", badges),
    ]
    .spacing(16.0)
    .into()
  }

  fn field(&self, label: impl Into<String>, input: impl Into<Element<'static, Message>>) -> Element<'static, Message> {
    column![
      text(label.into()).size(13.0).color(self.theme.text_secondary),
      input.into()
    ]
    .spacing(6.0)
    .into()
  }

  fn section_inputs(&self) -> Element<'_, Message> {
    let t = self.theme;

    let inputs = column![
      self.field(
        "Name",
        Input::new(&self.name, Message::Name)
          .theme(t)
          .placeholder("Type your name")
          .clearable(true)
      ),
      self.field(
        "Email",
        Input::new(&self.email, Message::Email)
          .theme(t)
          .placeholder("you@example.com")
          .prefix(icon_element(Icon::User, 15.0, t.text_tertiary))
      ),
      self.field(
        "Age",
        InputNumber::new(self.age, Message::Age)
          .theme(t)
          .range(0.0, 150.0)
          .step(1.0)
      ),
      self.field(
        "Password",
        Input::new("secret", |s| Message::Email(s)).theme(t).secure(true)
      ),
      self.field(
        "Error state",
        Input::new("invalid", |_| Message::Noop)
          .theme(t)
          .status(InputStatus::Error)
      ),
    ]
    .spacing(14.0);

    let choices = column![
      Checkbox::new(self.checked)
        .theme(t)
        .label("I agree to the terms")
        .on_toggle(Message::Checked),
      row![
        Switch::new(self.switched).theme(t).on_toggle(Message::Switch),
        text(self.switched.to_string()).size(13.0).color(t.text_secondary),
      ]
      .spacing(10.0)
      .align_y(Alignment::Center),
      RadioGroup::<usize, Message>::new()
        .theme(t)
        .option(RadioOption::new(0, "Option A"))
        .option(RadioOption::new(1, "Option B"))
        .option(RadioOption::new(2, "Option C").disabled(true))
        .selected(Some(self.radio))
        .on_change(Message::Radio),
      Slider::new(0.0..=100.0, self.slider, Message::Slider)
        .theme(t)
        .step(1.0),
      text(format!("Slider value: {:.0}", self.slider))
        .size(13.0)
        .color(t.text_secondary),
      Segmented::<usize, Message>::new()
        .theme(t)
        .option(0, "Day")
        .option(1, "Week")
        .option(2, "Month")
        .selected(Some(self.seg))
        .on_change(Message::Seg),
      Select::<Fruit, Message>::new(
        vec![Fruit::Apple, Fruit::Banana, Fruit::Cherry, Fruit::Date],
        self.fruit,
        |f| Message::Fruit(Some(f))
      )
      .theme(t)
      .placeholder("Pick a fruit"),
    ]
    .spacing(16.0);

    column![
      self.heading(
        "Data entry",
        "Inputs, numbers, checkboxes, radios, switches, sliders, segmented and select."
      ),
      self.card("Input", inputs),
      self.card("Controls", choices),
    ]
    .spacing(16.0)
    .into()
  }

  fn section_display(&self) -> Element<'_, Message> {
    let t = self.theme;

    let stats = row![
      Statistic::new("Active users", "12,840").theme(t).prefix(Icon::User),
      Statistic::new("Revenue", "¥89,200").theme(t).suffix("CNY"),
      Statistic::new("Growth", "+18.2%").theme(t).prefix(Icon::ArrowUp),
    ]
    .spacing(48.0);

    let table = Table::new(vec![
      TableColumn::new("Name").width(160.0),
      TableColumn::new("Role").width(120.0),
      TableColumn::new("Status").width(120.0),
    ])
    .theme(t)
    .text_row(vec!["Ada Lovelace", "Admin", "Active"])
    .text_row(vec!["Alan Turing", "Editor", "Active"])
    .text_row(vec!["Grace Hopper", "Viewer", "Away"]);

    let avatars = row![
      Avatar::text("AL").theme(t),
      Avatar::text("AT").theme(t).background(t.color_success),
      Avatar::icon(Icon::User).theme(t).background(t.color_warning),
      Avatar::text("GH").theme(t).background(t.color_error).small(),
      AvatarGroup::new()
        .theme(t)
        .add(Avatar::text("A").theme(t))
        .add(Avatar::text("B").theme(t).background(t.color_success))
        .add(Avatar::text("C").theme(t).background(t.color_warning))
        .max_count(2),
    ]
    .spacing(12.0)
    .align_y(Alignment::Center);

    let progress = column![
      Progress::line(self.slider as f32).theme(t),
      Progress::circle(72.0).theme(t).width(96.0),
    ]
    .spacing(20.0);

    let empty = Empty::new("No data yet")
      .theme(t)
      .extra(Button::new("Create").theme(t).on_press(Message::ButtonClick));

    column![
      self.heading(
        "Data display",
        "Statistics, tables, avatars, progress and empty states."
      ),
      self.card("Statistic", stats),
      self.card("Table", table),
      self.card("Avatar", avatars),
      self.card("Progress", progress),
      self.card("Empty", empty),
    ]
    .spacing(16.0)
    .into()
  }

  fn section_feedback(&self) -> Element<'_, Message> {
    let t = self.theme;

    let alerts = column![
      Alert::new("Successfully saved your changes.")
        .theme(t)
        .kind(AlertType::Success),
      Alert::new("Information")
        .theme(t)
        .kind(AlertType::Info)
        .description("This is an informational alert with a longer description."),
      Alert::new("Warning").theme(t).kind(AlertType::Warning),
      Alert::new("Error")
        .theme(t)
        .kind(AlertType::Error)
        .closable(Message::Noop),
    ]
    .spacing(12.0);

    let triggers = row![
      Button::new("Success message")
        .theme(t)
        .on_press(Message::ShowMessage(MessageKind::Success)),
      Button::new("Info message")
        .theme(t)
        .on_press(Message::ShowMessage(MessageKind::Info)),
      Button::new("Warning message")
        .theme(t)
        .on_press(Message::ShowMessage(MessageKind::Warning)),
      Button::new("Error message")
        .theme(t)
        .on_press(Message::ShowMessage(MessageKind::Error)),
      Button::new("Notification")
        .theme(t)
        .variant(ButtonVariant::Primary)
        .on_press(Message::ShowNotification),
      Button::new("Open modal")
        .theme(t)
        .variant(ButtonVariant::Primary)
        .on_press(Message::ModalOpen),
      Button::new("Open drawer").theme(t).on_press(Message::DrawerOpen),
    ]
    .spacing(8.0)
    .wrap();

    let result = AntResult::new(StatusKind::Success, "Payment succeeded")
      .theme(t)
      .sub_title("Your order #20261224 has been confirmed.")
      .extra(Button::new("View order").theme(t).on_press(Message::ButtonClick));

    column![
      self.heading("Feedback", "Alerts, messages, notifications, modal, drawer and result."),
      self.card("Alert", alerts),
      self.card("Triggers", triggers),
      self.card("Result", result),
    ]
    .spacing(16.0)
    .into()
  }

  fn section_navigation(&self) -> Element<'_, Message> {
    let t = self.theme;

    let overview = column![
      text("Content for the active tab.").size(14.0).color(t.text_secondary),
      Divider::horizontal().theme(t),
      row![
        Button::new("Action").theme(t).on_press(Message::ButtonClick),
        Button::new("Secondary")
          .theme(t)
          .variant(ButtonVariant::Text)
          .on_press(Message::ButtonClick),
      ]
      .spacing(8.0),
    ]
    .spacing(12.0);

    let tabs = Tabs::<Message>::new()
      .theme(t)
      .active(self.tabs)
      .on_change(Message::Tabs)
      .pane(TabPane::new("Overview", overview))
      .pane(TabPane::new("Details", text("Details pane").size(14.0)))
      .pane(TabPane::new("Settings", text("Settings pane").size(14.0)).disabled(true));

    let card_tabs = Tabs::<Message>::new()
      .theme(t)
      .variant(TabsVariant::Card)
      .active(self.tabs)
      .on_change(Message::Tabs)
      .pane(TabPane::new("Tab A", text("A").size(14.0)))
      .pane(TabPane::new("Tab B", text("B").size(14.0)));

    let breadcrumb = Breadcrumb::new(vec!["Home", "Components", "Navigation"])
      .theme(t)
      .on_navigate(|i| Message::Nav(i.min(4)));

    let steps = Steps::new(
      vec![
        Step::new("Account").description("Create your account"),
        Step::new("Profile").description("Fill details"),
        Step::new("Confirm"),
      ],
      1,
    )
    .theme(t);

    let pagination = Pagination::new(self.page, 10).theme(t).on_change(Message::Page);

    let divider: Divider<Message> = Divider::horizontal().theme(t).label("Divider with text");

    column![
      self.heading("Navigation", "Tabs, breadcrumbs, steps, pagination and dividers."),
      self.card("Tabs (line)", tabs),
      self.card("Tabs (card)", card_tabs),
      self.card("Breadcrumb", breadcrumb),
      self.card("Steps", steps),
      self.card("Pagination", pagination),
      self.card("Divider", divider),
    ]
    .spacing(16.0)
    .into()
  }
}
