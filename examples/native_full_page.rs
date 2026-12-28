//! Same managed CEF page and bridge; opt one macOS window into native presentation.
use lintel::Result;

#[cfg(target_os = "macos")]
#[path = "native_full_page/smoke.rs"]
mod smoke;

#[cfg(target_os = "macos")]
fn main() -> Result<()> {
  let native = !std::env::args().any(|arg| arg == "--osr");
  let verify = std::env::args().any(|arg| arg == "--smoke");
  let app = lintel::webview_app()
    .id("dev.lintel.fullpage")
    .title("Lintel WebView Pilot")
    .local_page(include_str!("native_full_page/index.html"))
    .command("greet", |name: String| Ok(format!("你好，{name}！")))
    .command("presentation", move |_: ()| {
      Ok(if native { "macOS 原生子视图" } else { "Iced OSR" })
    });
  let app = if native { app.native_full_page("main") } else { app };
  if verify {
    smoke::run(app, native)
  } else {
    app.run(env!("CARGO_PKG_VERSION"))
  }
}

#[cfg(not(target_os = "macos"))]
fn main() -> Result<()> {
  anyhow::bail!("The native full-page pilot requires macOS")
}
