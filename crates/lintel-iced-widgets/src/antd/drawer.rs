//! Ant Design [`Drawer`](https://ant.design/components/drawer-cn) — side
//! panel overlay. Desktop apps use these for inspectors / detail panes.

use lintel_lib_iced::bold_font;
use lintel_lib_iced::widget::{button as iced_button, column, container, row, stack, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::tokens::AntTheme;
use crate::mouse_area::MouseArea;

/// Drawer side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerPlacement {
  #[default]
  Right,
  Left,
  Top,
  Bottom,
}

/// A side drawer.
pub struct Drawer<'a, Message> {
  theme: AntTheme,
  open: bool,
  placement: DrawerPlacement,
  width: f32,
  title: Option<String>,
  body: Option<Element<'a, Message>>,
  footer: Option<Element<'a, Message>>,
  closable: bool,
  mask_closable: bool,
  on_close: Option<Message>,
}

impl<'a, Message: Clone + 'static> Drawer<'a, Message> {
  /// Creates a closed right drawer.
  pub fn new() -> Self {
    Self {
      theme: AntTheme::light(),
      open: false,
      placement: DrawerPlacement::Right,
      width: 378.0,
      title: None,
      body: None,
      footer: None,
      closable: true,
      mask_closable: true,
      on_close: None,
    }
  }

  /// Sets open state.
  pub fn open(mut self, open: bool) -> Self {
    self.open = open;
    self
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets placement.
  pub fn placement(mut self, placement: DrawerPlacement) -> Self {
    self.placement = placement;
    self
  }

  /// Sets panel width (or height for top/bottom).
  pub fn width(mut self, width: f32) -> Self {
    self.width = width;
    self
  }

  /// Sets title.
  pub fn title(mut self, title: impl Into<String>) -> Self {
    self.title = Some(title.into());
    self
  }

  /// Sets body.
  pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
    self.body = Some(body.into());
    self
  }

  /// Sets footer.
  pub fn footer(mut self, footer: impl Into<Element<'a, Message>>) -> Self {
    self.footer = Some(footer.into());
    self
  }

  /// Toggles close button.
  pub fn closable(mut self, closable: bool) -> Self {
    self.closable = closable;
    self
  }

  /// Toggles scrim close.
  pub fn mask_closable(mut self, v: bool) -> Self {
    self.mask_closable = v;
    self
  }

  /// Close message.
  pub fn on_close(mut self, message: Message) -> Self {
    self.on_close = Some(message);
    self
  }

  /// Wraps base content.
  pub fn wrap(self, base: Element<'a, Message>) -> Element<'a, Message> {
    if !self.open {
      return base;
    }
    let overlay: Element<'a, Message> = self.into();
    stack![base, overlay].into()
  }

  fn panel(self) -> Element<'a, Message> {
    let t = self.theme;

    let mut header_children: Vec<Element<'a, Message>> = Vec::new();
    header_children.push(
      text(self.title.unwrap_or_default())
        .font(bold_font())
        .size(t.font_size_lg)
        .color(t.text)
        .into(),
    );
    header_children.push(container("").width(Length::Fill).into());
    if self.closable {
      let close = iced_button(crate::antd::util::fill_center(icon_inherit(Icon::Close, 16.0)))
        .padding(Padding::ZERO)
        .width(32.0)
        .height(32.0)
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
        top: 16.0,
        right: 24.0,
        bottom: 16.0,
        left: 24.0,
      });

    let mut col = column![header];
    col = col.push(
      container("")
        .width(Length::Fill)
        .height(1.0)
        .style(move |_| container::Style {
          background: Some(Background::Color(t.border_secondary)),
          ..Default::default()
        }),
    );

    if let Some(body) = self.body {
      col = col.push(container(body).width(Length::Fill).height(Length::Fill).padding(24.0));
    }

    if let Some(footer) = self.footer {
      col = col.push(
        container(footer)
          .width(Length::Fill)
          .padding(Padding {
            top: 8.0,
            right: 16.0,
            bottom: 8.0,
            left: 16.0,
          })
          .style(move |_| container::Style {
            border: Border {
              radius: 0.0.into(),
              width: 1.0,
              color: t.border_secondary,
            },
            ..Default::default()
          }),
      );
    }

    // Left/right drawers use `width` as panel width and fill height;
    // top/bottom drawers use `width` as panel height and fill width.
    let horizontal = matches!(self.placement, DrawerPlacement::Left | DrawerPlacement::Right);
    let panel_width = if horizontal {
      Length::Fixed(self.width)
    } else {
      Length::Fill
    };
    let panel_height = if horizontal {
      Length::Fill
    } else {
      Length::Fixed(self.width)
    };

    let panel = container(col)
      .width(panel_width)
      .height(panel_height)
      .style(move |_| container::Style {
        background: Some(Background::Color(t.bg_elevated)),
        border: Border::default(),
        shadow: t.shadow_elevated,
        text_color: Some(t.text),
        ..Default::default()
      });

    MouseArea::new(panel, Some("antd-drawer-panel".to_string()))
      .capture_clicks()
      .into()
  }
}

impl<'a, Message: Clone + 'static> Default for Drawer<'a, Message> {
  fn default() -> Self {
    Self::new()
  }
}

impl<'a, Message: Clone + 'static> From<Drawer<'a, Message>> for Element<'a, Message> {
  fn from(drawer: Drawer<'a, Message>) -> Self {
    let t = drawer.theme;
    let on_close = drawer.on_close.clone();
    let mask_closable = drawer.mask_closable;
    let placement = drawer.placement;
    let panel = drawer.panel();

    let mut mask = iced_button(container("").width(Length::Fill).height(Length::Fill))
      .width(Length::Fill)
      .height(Length::Fill)
      .padding(Padding::ZERO)
      .style(move |_theme, _status| iced_button::Style {
        background: Some(Background::Color(t.mask)),
        border: Border::default(),
        ..Default::default()
      });
    if mask_closable {
      if let Some(msg) = on_close {
        mask = mask.on_press(msg);
      }
    }

    let (align_x, align_y) = match placement {
      DrawerPlacement::Right => (Alignment::End, Alignment::Start),
      DrawerPlacement::Left => (Alignment::Start, Alignment::Start),
      DrawerPlacement::Top => (Alignment::Start, Alignment::Start),
      DrawerPlacement::Bottom => (Alignment::Start, Alignment::End),
    };

    let layer = container(panel)
      .width(Length::Fill)
      .height(Length::Fill)
      .align_x(align_x)
      .align_y(align_y);

    stack![mask, layer].width(Length::Fill).height(Length::Fill).into()
  }
}
