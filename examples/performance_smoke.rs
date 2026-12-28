//! Run a real native window at ~60 Hz for a short fixed interval, export the
//! local diagnostics manifest, and quit. Used for manual frame/interaction
//! regression on a desktop session; not a headless CI assertion.
use std::{path::PathBuf, sync::Arc, time::Duration};

use lintel::{
  core::{
    context::{AppContext, AppContextApi},
    plugin::{Plugin, PluginLifecycle},
    tasks::TaskScope,
  },
  iced::{
    Element, Task,
    widget::{center, column, text},
  },
  services::{DiagnosticConfig, Diagnostics},
};

struct SmokeState {
  ticks: u64,
}

#[derive(Clone, Debug)]
struct Tick;

fn update(state: &mut SmokeState, _message: Tick) -> Task<Tick> {
  state.ticks = state.ticks.saturating_add(1);
  Task::none()
}

fn view(state: &SmokeState) -> Element<'_, Tick> {
  center(
    column![
      text("Lintel performance smoke").size(28),
      text(format!("frame ticks: {}", state.ticks)),
      text("The window updates at the display timer for 3 seconds."),
    ]
    .spacing(14),
  )
  .into()
}

struct ExportPlugin {
  output: PathBuf,
}

impl Plugin for ExportPlugin {
  fn name(&self) -> &str {
    "lintel.performance-export"
  }
}

impl PluginLifecycle for ExportPlugin {
  fn on_start(&self, context: &AppContext) -> lintel::Result<()> {
    let output = self.output.clone();
    let app_context = context.clone();
    context.spawn_task(TaskScope::Application, async move {
      tokio::time::sleep(Duration::from_secs(3)).await;
      let Some(diagnostics) = app_context.get_service::<Diagnostics>() else {
        eprintln!("performance smoke: diagnostics service missing");
        let _ = app_context.exit(1);
        return;
      };
      match diagnostics.export(&output) {
        Ok(path) => {
          println!("LINTEL_PERF_SMOKE_EXPORT {}", path.display());
          let _ = app_context.quit();
        }
        Err(error) => {
          eprintln!("performance smoke export failed: {error:#}");
          let _ = app_context.exit(1);
        }
      }
    })?;
    Ok(())
  }
}

fn main() -> lintel::Result<()> {
  let output = std::env::args()
    .nth(1)
    .map(PathBuf::from)
    .unwrap_or_else(|| std::env::temp_dir().join("lintel-perf-smoke"));
  if output.exists() {
    anyhow::bail!("output directory already exists: {}", output.display());
  }
  let logs = tempfile::tempdir()?;

  lintel::application(|| SmokeState { ticks: 0 }, update, view)
    .id("dev.lintel.performance-smoke")
    .title("Lintel Performance Smoke")
    .subscription(|_| lintel::iced::time::every(Duration::from_millis(16)).map(|_| Tick))
    .plugin(lintel::services::diagnostics(DiagnosticConfig {
      directory: Some(logs.path().join("diagnostics")),
      install_tracing: false,
      capture_panics: false,
      ..Default::default()
    }))
    .plugin(move |context| {
      context.register_plugin(Arc::new(ExportPlugin { output }));
    })
    .run()?;

  println!("LINTEL_PERF_SMOKE_DONE");
  Ok(())
}
