//! Ant Design [`Breadcrumb`](https://ant.design/components/breadcrumb-cn).

use lintel_lib_iced::normal_font;
use lintel_lib_iced::widget::{button as iced_button, row, text};
use lintel_lib_iced::{Alignment, Border, Element, Padding};

use crate::antd::tokens::AntTheme;

/// A breadcrumb trail.
pub struct Breadcrumb<'a, Message> {
  theme: AntTheme,
  items: Vec<String>,
  on_navigate: Option<Box<dyn Fn(usize) -> Message + 'a>>,
  separator: String,
}

impl<'a, Message: Clone + 'static> Breadcrumb<'a, Message> {
  /// Creates a breadcrumb.
  pub fn new(items: impl IntoIterator<Item = impl Into<String>>) -> Self {
    Self {
      theme: AntTheme::light(),
      items: items.into_iter().map(Into::into).collect(),
      on_navigate: None,
      separator: "/".to_string(),
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets the separator glyph.
  pub fn separator(mut self, separator: impl Into<String>) -> Self {
    self.separator = separator.into();
    self
  }

  /// Sets navigation callback for non-current items (receives index).
  pub fn on_navigate(mut self, f: impl Fn(usize) -> Message + 'a) -> Self {
    self.on_navigate = Some(Box::new(f));
    self
  }
}

impl<'a, Message: Clone + 'static> From<Breadcrumb<'a, Message>> for Element<'a, Message> {
  fn from(b: Breadcrumb<'a, Message>) -> Self {
    let t = b.theme;
    let last = b.items.len().saturating_sub(1);
    let mut children = Vec::new();

    for (i, label) in b.items.iter().enumerate() {
      let is_current = i == last;
      let label_el = text(label.clone())
        .font(normal_font())
        .size(t.font_size)
        .color(if is_current { t.text } else { t.text_secondary });

      if is_current || b.on_navigate.is_none() {
        children.push(label_el.into());
      } else {
        let mut btn = iced_button(label_el)
          .padding(Padding::ZERO)
          .style(move |_theme, status| {
            let hovered = matches!(status, lintel_lib_iced::widget::button::Status::Hovered);
            iced_button::Style {
              background: None,
              text_color: if hovered {
                t.color_primary_hover
              } else {
                t.text_secondary
              },
              border: Border::default(),
              ..Default::default()
            }
          });
        if let Some(f) = &b.on_navigate {
          btn = btn.on_press(f(i));
        }
        children.push(btn.into());
      }

      if i < last {
        children.push(
          text(b.separator.clone())
            .font(normal_font())
            .size(t.font_size)
            .color(t.text_quaternary)
            .into(),
        );
      }
    }

    row(children).spacing(8.0).align_y(Alignment::Center).into()
  }
}

/// Re-export separator glyph option for callers that prefer a slash.
pub const DEFAULT_SEPARATOR: &str = "/";
