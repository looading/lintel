#[path = "smoke.rs"]
mod smoke;

pub fn run() -> lintel::Result<()> {
  let native = !std::env::args_os().any(|arg| arg == "--osr");
  let verify = std::env::args_os().any(|arg| arg == "--smoke");
  let app = lintel::webview_app()
    .id("dev.lintel.fullpage")
    .title("Lintel WebView Pilot")
    .local_page(include_str!("index.html"))
    .command("greet", |name: String| Ok(format!("你好，{name}！")))
    .command("presentation", move |_: ()| {
      Ok(match (native, cfg!(windows)) {
        (true, true) => "Windows 原生子窗口",
        (true, false) => "macOS 原生子视图",
        (false, _) => "Iced OSR",
      })
    });
  let app = if native { app.native_full_page("main") } else { app };
  // A helper may inherit the pilot switches. Only the browser checks the final evidence.
  let helper = std::env::args_os().any(|arg| arg == "--type" || arg.as_encoded_bytes().starts_with(b"--type="));
  if verify && !helper {
    smoke::run(app, native)
  } else {
    app.run(env!("CARGO_PKG_VERSION"))
  }
}
