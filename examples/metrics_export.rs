//! Export a local diagnostics manifest with UI performance metrics.
//!
//! The output is private and never uploaded. Analyze it with
//! `python3 scripts/analyze-metrics.py <export>/manifest.json`.
#[cfg(feature = "services")]
fn main() -> lintel::Result<()> {
  use std::{path::Path, time::Duration};

  use lintel::services::{DiagnosticConfig, Diagnostics};

  let output = std::env::args()
    .nth(1)
    .ok_or_else(|| anyhow::anyhow!("usage: metrics_export OUTPUT_DIRECTORY"))?;

  let logs = tempfile::tempdir()?;
  let diagnostics = Diagnostics::new(
    DiagnosticConfig {
      install_tracing: false,
      capture_panics: false,
      ..Default::default()
    },
    &logs.path().join("logs"),
  )?;

  lintel::iced::ui_perf::set_enabled(true);
  lintel::iced::ui_perf::record_business_stage("metrics_example::export", Duration::from_millis(12));
  diagnostics.record("metrics_example", serde_json::json!({ "local_only": true }))?;

  let exported = diagnostics.export(Path::new(&output))?;
  println!("LINTEL_METRICS_EXPORT_OK {}", exported.display());
  Ok(())
}

#[cfg(not(feature = "services"))]
fn main() -> lintel::Result<()> {
  anyhow::bail!("enable the services feature to use metrics_export")
}
