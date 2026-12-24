//! Ant Design [`Steps`](https://ant.design/components/steps-cn).

use lintel_lib_iced::widget::{container, row, text};
use lintel_lib_iced::{Alignment, Background, Border, Color, Element, Length};
use lintel_lib_iced::{bold_font, normal_font};

use crate::antd::icon::{Icon, icon};
use crate::antd::tokens::AntTheme;

/// Step status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepStatus {
  Wait,
  #[default]
  Process,
  Finish,
  Error,
}

/// One step definition.
#[derive(Debug, Clone)]
pub struct Step {
  pub title: String,
  pub description: Option<String>,
  pub status: Option<StepStatus>,
}

impl Step {
  /// Creates a step.
  pub fn new(title: impl Into<String>) -> Self {
    Self {
      title: title.into(),
      description: None,
      status: None,
    }
  }

  /// Adds a description.
  pub fn description(mut self, description: impl Into<String>) -> Self {
    self.description = Some(description.into());
    self
  }

  /// Overrides the resolved status.
  pub fn status(mut self, status: StepStatus) -> Self {
    self.status = Some(status);
    self
  }
}

/// A horizontal steps indicator.
pub struct Steps {
  theme: AntTheme,
  steps: Vec<Step>,
  current: usize,
}

impl Steps {
  /// Creates steps with the current index (0-based).
  pub fn new(steps: impl IntoIterator<Item = Step>, current: usize) -> Self {
    Self {
      theme: AntTheme::light(),
      steps: steps.into_iter().collect(),
      current,
    }
  }

  /// Sets theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  fn resolve_status(&self, index: usize, step: &Step) -> StepStatus {
    if let Some(s) = step.status {
      return s;
    }
    if index < self.current {
      StepStatus::Finish
    } else if index == self.current {
      StepStatus::Process
    } else {
      StepStatus::Wait
    }
  }
}

impl<'a, Message: 'static> From<Steps> for Element<'a, Message> {
  fn from(steps: Steps) -> Self {
    let t = steps.theme;
    let n = steps.steps.len();
    let mut children = Vec::new();

    for (i, step) in steps.steps.iter().enumerate() {
      let status = steps.resolve_status(i, step);

      let (circle_bg, circle_fg, border_color, glyph) = match status {
        StepStatus::Finish => (t.color_primary, Color::WHITE, t.color_primary, Some(Icon::Check)),
        StepStatus::Process => (t.bg_container, t.color_primary, t.color_primary, None),
        StepStatus::Error => (t.color_error, Color::WHITE, t.color_error, Some(Icon::Close)),
        StepStatus::Wait => (t.bg_container, t.text_quaternary, t.border, None),
      };

      let circle_inner: Element<'_, Message> = match glyph {
        Some(kind) => icon(kind, 14.0, circle_fg).into(),
        None => text((i + 1).to_string())
          .font(bold_font())
          .size(t.font_size)
          .color(circle_fg)
          .into(),
      };

      let circle = container(circle_inner)
        .width(28.0)
        .height(28.0)
        .align_x(lintel_lib_iced::alignment::Horizontal::Center)
        .align_y(lintel_lib_iced::alignment::Vertical::Center)
        .style(move |_| container::Style {
          background: Some(Background::Color(circle_bg)),
          border: Border {
            radius: 14.0.into(),
            width: 1.0,
            color: border_color,
          },
          ..Default::default()
        });

      let title_color = match status {
        StepStatus::Wait => t.text_tertiary,
        StepStatus::Error => t.color_error,
        _ => t.text,
      };

      let mut text_col: Vec<Element<'_, Message>> = vec![
        text(step.title.clone())
          .font(if matches!(status, StepStatus::Process) {
            bold_font()
          } else {
            normal_font()
          })
          .size(t.font_size)
          .color(title_color)
          .into(),
      ];
      if let Some(desc) = &step.description {
        text_col.push(
          text(desc.clone())
            .font(normal_font())
            .size(t.font_size_sm)
            .color(t.text_tertiary)
            .into(),
        );
      }

      let step_block = row![circle, lintel_lib_iced::widget::column(text_col).spacing(2.0)]
        .spacing(10.0)
        .align_y(Alignment::Start);

      children.push(step_block.into());

      if i + 1 < n {
        let line_color = if i < steps.current {
          t.color_primary
        } else {
          t.border_secondary
        };
        let line = container("")
          .height(2.0)
          .width(Length::Fill)
          .style(move |_| container::Style {
            background: Some(Background::Color(line_color)),
            ..Default::default()
          });
        children.push(
          container(line)
            .width(Length::Fill)
            .padding(lintel_lib_iced::Padding {
              top: 13.0,
              ..Default::default()
            })
            .into(),
        );
      }
    }

    row(children)
      .spacing(12.0)
      .align_y(Alignment::Start)
      .width(Length::Fill)
      .into()
  }
}
