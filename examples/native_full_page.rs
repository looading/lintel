//! macOS executable for the full-page CEF pilot. Windows uses the windows_cef_entry DLL.
use lintel::Result;

#[cfg(target_os = "macos")]
#[path = "native_full_page/app.rs"]
mod pilot;

#[cfg(target_os = "macos")]
fn main() -> Result<()> {
  pilot::run()
}

#[cfg(not(target_os = "macos"))]
fn main() -> Result<()> {
  anyhow::bail!("Use the windows_cef_entry cdylib with the official bootstrap on Windows")
}
