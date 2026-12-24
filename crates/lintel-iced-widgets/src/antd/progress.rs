//! Ant Design [`Progress`](https://ant.design/components/progress-cn): line
//! and circle indicators.

use lintel_lib_iced::advanced::layout;
use lintel_lib_iced::advanced::renderer;
use lintel_lib_iced::advanced::widget::tree::{self, Tree};
use lintel_lib_iced::advanced::{Clipboard, Shell, Widget};
use lintel_lib_iced::mouse;
use lintel_lib_iced::widget::canvas;
use lintel_lib_iced::{Color, Element, Length, Radians, Rectangle, Renderer, Size, Vector};

use crate::antd::tokens::{AntTheme, StatusKind};

/// Progress line/circle shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressType {
  #[default]
  Line,
  Circle,
}

/// A progress indicator.
pub struct Progress {
  theme: AntTheme,
  percent: f32,
  kind: ProgressType,
  status: Option<StatusKind>,
  show_info: bool,
  stroke_width: f32,
  width: f32,
}

impl Progress {
  /// Creates a line progress at `percent` (clamped 0–100).
  pub fn line(percent: f32) -> Self {
    Self::new(percent, ProgressType::Line)
  }

  /// Creates a circle progress.
  pub fn circle(percent: f32) -> Self {
    Self::new(percent, ProgressType::Circle)
  }

  fn new(percent: f32, kind: ProgressType) -> Self {
    Self {
      theme: AntTheme::light(),
      percent: percent.clamp(0.0, 100.0),
      kind,
      status: None,
      show_info: true,
      stroke_width: 8.0,
      width: 200.0,
    }
  }

  /// Sets the theme.
  pub fn theme(mut self, theme: AntTheme) -> Self {
    self.theme = theme;
    self
  }

  /// Sets an explicit status color.
  pub fn status(mut self, status: StatusKind) -> Self {
    self.status = Some(status);
    self
  }

  /// Hides the percentage label.
  pub fn show_info(mut self, show: bool) -> Self {
    self.show_info = show;
    self
  }

  /// Sets the stroke/bar thickness.
  pub fn stroke_width(mut self, width: f32) -> Self {
    self.stroke_width = width;
    self
  }

  /// Sets the line width (circle uses this as diameter).
  pub fn width(mut self, width: f32) -> Self {
    self.width = width;
    self
  }

  fn color(&self) -> Color {
    if let Some(status) = self.status {
      self.theme.status(status)
    } else if self.percent >= 100.0 {
      self.theme.color_success
    } else {
      self.theme.color_primary
    }
  }
}

#[derive(Debug, Default)]
struct ProgressState {
  cache: canvas::Cache,
}

struct ProgressWidget {
  progress: Progress,
}

impl<Message> Widget<Message, lintel_lib_iced::Theme, Renderer> for ProgressWidget {
  fn tag(&self) -> tree::Tag {
    tree::Tag::of::<ProgressState>()
  }

  fn state(&self) -> tree::State {
    tree::State::new(ProgressState::default())
  }

  fn size(&self) -> Size<Length> {
    match self.progress.kind {
      ProgressType::Line => Size {
        width: Length::Fixed(self.progress.width),
        height: Length::Fixed(self.progress.stroke_width + 2.0),
      },
      ProgressType::Circle => Size {
        width: Length::Fixed(self.progress.width),
        height: Length::Fixed(self.progress.width),
      },
    }
  }

  fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
    let (w, h) = match self.progress.kind {
      ProgressType::Line => (self.progress.width, self.progress.stroke_width + 2.0),
      ProgressType::Circle => (self.progress.width, self.progress.width),
    };
    layout::atomic(limits, w, h)
  }

  fn update(
    &mut self,
    _tree: &mut Tree,
    _event: &lintel_lib_iced::Event,
    _layout: layout::Layout<'_>,
    _cursor: mouse::Cursor,
    _renderer: &Renderer,
    _clipboard: &mut dyn Clipboard,
    _shell: &mut Shell<'_, Message>,
    _viewport: &Rectangle,
  ) {
  }

  fn draw(
    &self,
    tree: &Tree,
    renderer: &mut Renderer,
    _theme: &lintel_lib_iced::Theme,
    _style: &renderer::Style,
    layout: layout::Layout<'_>,
    _cursor: mouse::Cursor,
    _viewport: &Rectangle,
  ) {
    use lintel_lib_iced::advanced::Renderer as _;
    let state = tree.state.downcast_ref::<ProgressState>();
    let bounds = layout.bounds();
    let p = &self.progress;
    let color = p.color();
    let track = p.theme.fill_secondary;

    let geometry = state.cache.draw(renderer, bounds.size(), |frame| match p.kind {
      ProgressType::Line => {
        let h = p.stroke_width;
        let radius = h / 2.0;
        let track_rect = canvas::Path::rounded_rectangle(
          lintel_lib_iced::Point::new(0.0, 1.0),
          lintel_lib_iced::Size::new(frame.width(), h),
          radius.into(),
        );
        frame.fill(&track_rect, track);

        let fill_w = (frame.width() * p.percent / 100.0).max(if p.percent > 0.0 { h } else { 0.0 });
        let fill_rect = canvas::Path::rounded_rectangle(
          lintel_lib_iced::Point::new(0.0, 1.0),
          lintel_lib_iced::Size::new(fill_w, h),
          radius.into(),
        );
        frame.fill(&fill_rect, color);
      }
      ProgressType::Circle => {
        let stroke = p.stroke_width;
        let center = frame.center();
        let radius = (frame.width() / 2.0 - stroke).max(1.0);
        let track_path = canvas::Path::circle(center, radius);
        frame.stroke(
          &track_path,
          canvas::Stroke::default().with_color(track).with_width(stroke),
        );

        let mut builder = canvas::path::Builder::new();
        builder.arc(canvas::path::Arc {
          center,
          radius,
          start_angle: Radians(-std::f32::consts::FRAC_PI_2),
          end_angle: Radians(-std::f32::consts::FRAC_PI_2 + p.percent / 100.0 * std::f32::consts::TAU),
        });
        frame.stroke(
          &builder.build(),
          canvas::Stroke::default()
            .with_color(color)
            .with_width(stroke)
            .with_line_cap(canvas::LineCap::Round),
        );
      }
    });

    renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
      use lintel_lib_iced::advanced::graphics::geometry::Renderer as _;
      renderer.draw_geometry(geometry);
    });
  }
}

impl<'a, Message: 'a> From<Progress> for Element<'a, Message> {
  fn from(p: Progress) -> Self {
    Element::new(ProgressWidget { progress: p })
  }
}
