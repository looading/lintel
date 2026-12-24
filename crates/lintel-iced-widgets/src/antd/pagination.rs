//! Ant Design [`Pagination`](https://ant.design/components/pagination-cn).

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Padding};

use crate::antd::icon::{Icon, icon_inherit};
use crate::antd::tokens::AntTheme;

/// Controlled pagination.
pub struct Pagination<'a, Message> {
  theme: AntTheme,
  current: usize,
  page_count: usize,
  on_change: Option<Box<dyn Fn(usize) -> Message + 'a>>,
  show_size_changer: bool,
}

impl<'a, Message: Clone + 'static> Pagination<'a, Message> {
  /// Creates pagination with 1-based `current` and total `page_count`.
  pub fn new(current: usize, page_count: usize) -> Self {
    Self {
      theme: AntTheme::light(),
      current: current.max(1),
      page_count: page_count.max(1),
      on_change: None,
      show_size_changer: false,
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the page callback (1-based page).
  pub fn on_change(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
    self.on_change = Some(Box::new(f));
    self
  }

  fn page_button(&self, label: String, page: Option<usize>, active: bool, icon: Option<Icon>) -> Element<'a, Message> {
    let t = self.theme;
    let mut content: Vec<Element<'a, Message>> = Vec::new();
    if let Some(kind) = icon {
      content.push(icon_inherit(kind, 14.0).into());
    }
    if !label.is_empty() {
      content.push(text(label).font(normal_font()).size(t.font_size).into());
    }
    let content = row(content).spacing(4.0).align_y(Alignment::Center);
    let content = crate::antd::util::fill_center(content);

    let mut btn = iced_button(content)
      .width(32.0)
      .height(32.0)
      .padding(Padding::ZERO)
      .style(move |_theme, status| {
        use lintel_lib_iced::widget::button::Status;
        let hovered = matches!(status, Status::Hovered | Status::Pressed);
        let (bg, fg, border) = if active {
          (t.color_primary_bg, t.color_primary, t.color_primary)
        } else if hovered {
          (t.fill_tertiary, t.color_primary_hover, Color::TRANSPARENT)
        } else {
          (Color::TRANSPARENT, t.text, Color::TRANSPARENT)
        };
        iced_button::Style {
          background: Some(Background::Color(bg)),
          text_color: fg,
          border: Border {
            radius: t.radius.into(),
            width: if active { 1.0 } else { 0.0 },
            color: border,
          },
          ..Default::default()
        }
      });

    if let (Some(p), Some(f)) = (page, &self.on_change) {
      btn = btn.on_press(f(p));
    }
    btn.into()
  }
}

impl<'a, Message: Clone + 'static> From<Pagination<'a, Message>> for Element<'a, Message> {
  fn from(p: Pagination<'a, Message>) -> Self {
    let current = p.current.min(p.page_count);
    let mut items: Vec<Element<'a, Message>> = Vec::new();

    items.push(p.page_button(
      String::new(),
      (current > 1).then_some(current - 1),
      false,
      Some(Icon::ChevronLeft),
    ));

    // Compact window: always show first, last, current and neighbours.
    let mut pages: Vec<usize> = vec![1, p.page_count, current];
    for d in 1..=1 {
      if current + d <= p.page_count {
        pages.push(current + d);
      }
      if current.saturating_sub(d) >= 1 {
        pages.push(current - d);
      }
    }
    pages.sort_unstable();
    pages.dedup();

    let mut prev: Option<usize> = None;
    for page in pages {
      if let Some(pp) = prev
        && page - pp > 1
      {
        items.push(text("…").size(p.theme.font_size).color(p.theme.text_tertiary).into());
      }
      items.push(p.page_button(page.to_string(), Some(page), page == current, None));
      prev = Some(page);
    }

    items.push(p.page_button(
      String::new(),
      (current < p.page_count).then_some(current + 1),
      false,
      Some(Icon::ChevronRight),
    ));

    row(items).spacing(6.0).align_y(Alignment::Center).into()
  }
}
