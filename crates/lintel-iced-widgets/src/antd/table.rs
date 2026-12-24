//! Ant Design [`Table`](https://ant.design/components/table-cn) — a compact
//! token-styled data table built from iced rows/columns. Sorting, selection
//! and virtualization are intentionally left to higher-level wrappers; this
//! covers the common static/list display case with correct antd metrics.

use lintel_lib_iced::widget::{container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::tokens::AntTheme;

/// A table column.
#[derive(Debug, Clone)]
pub struct Column {
  pub title: String,
  pub width: Option<f32>,
  pub align: Alignment,
}

impl Column {
  /// Creates a column.
  pub fn new(title: impl Into<String>) -> Self {
    Self {
      title: title.into(),
      width: None,
      align: Alignment::Start,
    }
  }

  /// Fixes the column width.
  pub fn width(mut self, width: f32) -> Self {
    self.width = Some(width);
    self
  }

  /// Sets text alignment.
  pub fn align(mut self, align: Alignment) -> Self {
    self.align = align;
    self
  }
}

/// A data table.
pub struct Table<'a, Message> {
  theme: AntTheme,
  columns: Vec<Column>,
  header: bool,
  bordered: bool,
  /// Rows: each cell is a pre-built element.
  rows: Vec<Vec<Element<'a, Message>>>,
}

impl<'a, Message> Table<'a, Message> {
  /// Creates a table with columns.
  pub fn new(columns: Vec<Column>) -> Self {
    Self {
      theme: AntTheme::light(),
      columns,
      header: true,
      bordered: false,
      rows: Vec::new(),
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Shows/hides the header.
  pub fn header(mut self, header: bool) -> Self {
    self.header = header;
    self
  }

  /// Toggles outer/inner borders.
  pub fn bordered(mut self, bordered: bool) -> Self {
    self.bordered = bordered;
    self
  }

  /// Appends a row of cell elements.
  pub fn row(mut self, cells: Vec<Element<'a, Message>>) -> Self {
    self.rows.push(cells);
    self
  }

  /// Appends a row of plain strings.
  pub fn text_row(mut self, cells: Vec<impl Into<String>>) -> Self {
    let t = self.theme;
    let els = cells
      .into_iter()
      .map(|s| {
        text(s.into())
          .font(normal_font())
          .size(t.font_size)
          .color(t.text)
          .into()
      })
      .collect();
    self.rows.push(els);
    self
  }
}

impl<'a, Message: 'static> From<Table<'a, Message>> for Element<'a, Message> {
  fn from(table: Table<'a, Message>) -> Self {
    let t = table.theme;
    let mut body: Vec<Element<'a, Message>> = Vec::new();

    let cell_padding = Padding {
      top: 12.0,
      right: 16.0,
      bottom: 12.0,
      left: 16.0,
    };

    if table.header {
      let mut header_cells: Vec<Element<'a, Message>> = Vec::new();
      for col in &table.columns {
        let align = col.align;
        let label = text(col.title.clone())
          .font(bold_font())
          .size(t.font_size)
          .color(t.text);
        let cell = container(label)
          .padding(cell_padding)
          .width(col.width.map(Length::Fixed).unwrap_or(Length::Fill))
          .align_x(match align {
            Alignment::Center => lintel_lib_iced::alignment::Horizontal::Center,
            Alignment::End => lintel_lib_iced::alignment::Horizontal::Right,
            _ => lintel_lib_iced::alignment::Horizontal::Left,
          });
        header_cells.push(cell.into());
      }
      body.push(
        container(row(header_cells).width(Length::Fill))
          .width(Length::Fill)
          .style(move |_| container::Style {
            background: Some(Background::Color(t.fill_quaternary)),
            border: Border {
              radius: 0.0.into(),
              width: 0.0,
              color: Color::TRANSPARENT,
            },
            ..Default::default()
          })
          .into(),
      );
    }

    for (ri, cells) in table.rows.into_iter().enumerate() {
      let mut row_cells: Vec<Element<'a, Message>> = Vec::new();
      for (ci, cell) in cells.into_iter().enumerate() {
        let col = table.columns.get(ci);
        let width = col.and_then(|c| c.width).map(Length::Fixed).unwrap_or(Length::Fill);
        let align = col.map(|c| c.align).unwrap_or(Alignment::Start);
        let wrapped = container(cell).padding(cell_padding).width(width).align_x(match align {
          Alignment::Center => lintel_lib_iced::alignment::Horizontal::Center,
          Alignment::End => lintel_lib_iced::alignment::Horizontal::Right,
          _ => lintel_lib_iced::alignment::Horizontal::Left,
        });
        row_cells.push(wrapped.into());
      }
      let row_bg = if ri % 2 == 1 { t.fill_quaternary } else { t.bg_container };
      body.push(
        container(row(row_cells).width(Length::Fill))
          .width(Length::Fill)
          .style(move |_| container::Style {
            background: Some(Background::Color(row_bg)),
            border: Border::default(),
            ..Default::default()
          })
          .into(),
      );
      body.push(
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

    let table_el = lintel_lib_iced::widget::column(body).width(Length::Fill);

    container(table_el)
      .width(Length::Fill)
      .style(move |_| container::Style {
        background: Some(Background::Color(t.bg_container)),
        border: Border {
          radius: t.radius.into(),
          width: if table.bordered { 1.0 } else { 0.0 },
          color: t.border_secondary,
        },
        ..Default::default()
      })
      .into()
  }
}
