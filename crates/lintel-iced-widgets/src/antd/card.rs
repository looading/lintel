//! Ant Design [`Card`](https://ant.design/components/card-cn).

use lintel_lib_iced::widget::{container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Element, Length, Padding};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::tokens::AntTheme;

/// A surface card with optional title/extra header, cover and actions.
pub struct Card<'a, Message> {
  theme: AntTheme,
  title: Option<String>,
  extra: Option<Element<'a, Message>>,
  cover: Option<Element<'a, Message>>,
  body: Option<Element<'a, Message>>,
  actions: Vec<Element<'a, Message>>,
  bordered: bool,
  shadow: bool,
  body_padding: f32,
  width: Option<Length>,
}

impl<'a, Message> Card<'a, Message> {
  /// Creates an empty card.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      title: None,
      extra: None,
      cover: None,
      body: None,
      actions: Vec::new(),
      bordered: true,
      shadow: false,
      body_padding: 24.0,
      width: None,
    }
  }

  /// Creates a card with a title.
  pub fn titled(title: impl Into<String>) -> Self {
    let mut c = Self::new();
    c.title = Some(title.into());
    c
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

  /// Sets the header extra content (right aligned).
  pub fn extra(mut self, extra: impl Into<Element<'a, Message>>) -> Self {
    self.extra = Some(extra.into());
    self
  }

  /// Sets the cover element (drawn full-bleed at the top).
  pub fn cover(mut self, cover: impl Into<Element<'a, Message>>) -> Self {
    self.cover = Some(cover.into());
    self
  }

  /// Sets the body content.
  pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
    self.body = Some(body.into());
    self
  }

  /// Adds an action row item (antd card `actions`).
  pub fn action(mut self, action: impl Into<Element<'a, Message>>) -> Self {
    self.actions.push(action.into());
    self
  }

  /// Toggles the border.
  pub fn bordered(mut self, bordered: bool) -> Self {
    self.bordered = bordered;
    self
  }

  /// Adds the elevated card shadow.
  pub fn shadow(mut self, shadow: bool) -> Self {
    self.shadow = shadow;
    self
  }

  /// Sets the body padding (defaults to 24px).
  pub fn body_padding(mut self, padding: f32) -> Self {
    self.body_padding = padding;
    self
  }

  /// Sets the card width.
  pub fn width(mut self, width: impl Into<Length>) -> Self {
    self.width = Some(width.into());
    self
  }
}

impl<'a, Message> Default for Card<'a, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, Message: 'a> From<Card<'a, Message>> for Element<'a, Message> {
  fn from(card: Card<'a, Message>) -> Self {
    let t = card.theme;
    let mut column_children: Vec<Element<'a, Message>> = Vec::new();

    if card.cover.is_some() {
      column_children.push(card.cover.expect("cover"));
    }

    if card.title.is_some() || card.extra.is_some() {
      let title_el: Element<'a, Message> = match card.title {
        Some(title) => text(title).font(bold_font()).size(t.font_size_lg).color(t.text).into(),
        None => container("").into(),
      };

      let header = row![
        container(title_el).width(Length::Fill),
        card.extra.unwrap_or_else(|| container("").into())
      ]
      .align_y(Alignment::Center)
      .width(Length::Fill)
      .padding(Padding {
        top: 0.0,
        right: t.padding_lg,
        bottom: t.padding_md,
        left: t.padding_lg,
      });

      column_children.push(header.into());
      column_children.push(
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

    if let Some(body) = card.body {
      column_children.push(container(body).width(Length::Fill).padding(card.body_padding).into());
    }

    if !card.actions.is_empty() {
      let actions = row(card.actions).width(Length::Fill).align_y(Alignment::Center);
      column_children.push(
        container(actions)
          .width(Length::Fill)
          .padding(Padding {
            top: t.padding_sm,
            right: t.padding_lg,
            bottom: t.padding_sm,
            left: t.padding_lg,
          })
          .into(),
      );
      column_children.push(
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

    let inner = lintel_lib_iced::widget::column(column_children)
      .width(Length::Fill)
      .spacing(0.0);

    let mut card_el = container(inner).style(move |_| container::Style {
      background: Some(Background::Color(t.bg_container)),
      border: Border {
        radius: t.radius_lg.into(),
        width: if card.bordered { 1.0 } else { 0.0 },
        color: t.border_secondary,
      },
      shadow: if card.shadow { t.shadow_card } else { Default::default() },
      text_color: Some(t.text),
      ..Default::default()
    });

    if let Some(w) = card.width {
      card_el = card_el.width(w);
    }
    card_el.into()
  }
}

/// A simple card action button (icon + label) used in [`Card::action`].
pub fn card_action<'a, Message: Clone + 'a>(
  icon: Option<crate::antd::icon::Icon>,
  label: impl Into<String>,
  message: Message,
  theme: AntTheme,
) -> Element<'a, Message> {
  use crate::antd::button::{Button, ButtonVariant};
  let mut b = Button::new(label)
    .theme(theme)
    .variant(ButtonVariant::Text)
    .on_press(message);
  if let Some(kind) = icon {
    b = b.icon(kind);
  }
  b.into()
}
