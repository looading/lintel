//! Ant Design–style circular loading indicator.
//!
//! A compact custom widget: a track ring plus a rotating arc. Rotation is
//! driven by [`iced::window::Event::RedrawRequested`] frames (the same mechanism
//! as the crate's existing `circular` widget), so host applications do not need
//! a timer subscription.

use std::time::{Duration, Instant};

use lintel_lib_iced::advanced::layout;
use lintel_lib_iced::advanced::renderer;
use lintel_lib_iced::advanced::widget::tree::{self, Tree};
use lintel_lib_iced::advanced::{Clipboard, Shell, Widget};
use lintel_lib_iced::mouse;
use lintel_lib_iced::widget::canvas;
use lintel_lib_iced::{Color, Element, Event, Length, Radians, Rectangle, Renderer, Size, Vector};

use crate::antd::tokens::AntTheme;

/// A spinning arc indicator.
#[derive(Debug, Clone, Copy)]
pub struct Spin {
  size: f32,
  stroke_width: f32,
  color: Color,
  track_color: Option<Color>,
  cycle: Duration,
}

impl Spin {
  /// Creates a spinner with the primary color of `theme`.
  pub fn new(theme: &AntTheme) -> Self {
    Self {
      size: 20.0,
      stroke_width: 2.0,
      color: theme.color_primary,
      track_color: None,
      cycle: Duration::from_millis(900),
    }
  }

  /// Sets the diameter in pixels.
  pub fn size(mut self, size: f32) -> Self {
    self.size = size;
    self.stroke_width = (size / 10.0).max(1.5);
    self
  }

  /// Sets the arc color.
  pub fn color(mut self, color: Color) -> Self {
    self.color = color;
    self
  }

  /// Sets the optional track color (defaults to a faint wash of the arc color).
  pub fn track_color(mut self, color: impl Into<Option<Color>>) -> Self {
    self.track_color = color.into();
    self
  }

  /// Full rotation duration.
  pub fn cycle(mut self, duration: Duration) -> Self {
    self.cycle = duration;
    self
  }

  fn track(&self) -> Color {
    self.track_color.unwrap_or(Color {
      r: self.color.r,
      g: self.color.g,
      b: self.color.b,
      a: 0.2,
    })
  }

  /// Builds the iced element.
  pub fn view<'a, Message: 'a>(self) -> Element<'a, Message> {
    SpinWidget { spin: self }.into()
  }
}

#[derive(Debug)]
struct SpinState {
  start: Option<Instant>,
  progress: f32,
  cache: canvas::Cache,
}

impl Default for SpinState {
  fn default() -> Self {
    Self {
      start: None,
      progress: 0.0,
      cache: canvas::Cache::new(),
    }
  }
}

struct SpinWidget {
  spin: Spin,
}

impl<Message> Widget<Message, lintel_lib_iced::Theme, Renderer> for SpinWidget {
  fn tag(&self) -> tree::Tag {
    tree::Tag::of::<SpinState>()
  }

  fn state(&self) -> tree::State {
    tree::State::new(SpinState::default())
  }

  fn size(&self) -> Size<Length> {
    Size {
      width: Length::Fixed(self.spin.size),
      height: Length::Fixed(self.spin.size),
    }
  }

  fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
    layout::atomic(limits, self.spin.size, self.spin.size)
  }

  fn update(
    &mut self,
    tree: &mut Tree,
    event: &Event,
    _layout: layout::Layout<'_>,
    _cursor: mouse::Cursor,
    _renderer: &Renderer,
    _clipboard: &mut dyn Clipboard,
    shell: &mut Shell<'_, Message>,
    _viewport: &Rectangle,
  ) {
    if let Event::Window(lintel_lib_iced::window::Event::RedrawRequested(now)) = event {
      let state = tree.state.downcast_mut::<SpinState>();
      let start = *state.start.get_or_insert(*now);
      let progress = now.duration_since(start).as_secs_f32() / self.spin.cycle.as_secs_f32();
      state.progress = progress;
      state.cache.clear();
      shell.request_redraw();
    }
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

    let state = tree.state.downcast_ref::<SpinState>();
    let bounds = layout.bounds();
    let progress = state.progress;
    let angle = Radians(progress * std::f32::consts::TAU);

    let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
      let center = frame.center();
      let radius = (frame.width() / 2.0 - self.spin.stroke_width).max(1.0);

      let track = canvas::Path::circle(center, radius);
      frame.stroke(
        &track,
        canvas::Stroke::default()
          .with_color(self.spin.track())
          .with_width(self.spin.stroke_width),
      );

      let mut builder = canvas::path::Builder::new();
      builder.arc(canvas::path::Arc {
        center,
        radius,
        start_angle: angle,
        end_angle: angle + Radians(std::f32::consts::FRAC_PI_2 * 1.5),
      });
      let arc = builder.build();
      frame.stroke(
        &arc,
        canvas::Stroke::default()
          .with_color(self.spin.color)
          .with_width(self.spin.stroke_width)
          .with_line_cap(canvas::LineCap::Round),
      );
    });

    renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
      use lintel_lib_iced::advanced::graphics::geometry::Renderer as _;
      renderer.draw_geometry(geometry);
    });
  }
}

impl<'a, Message> From<SpinWidget> for Element<'a, Message, lintel_lib_iced::Theme, Renderer>
where
  Message: 'a,
{
  fn from(widget: SpinWidget) -> Self {
    Element::new(widget)
  }
}
