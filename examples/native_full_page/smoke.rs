use lintel::{
  Result, WebviewApplication, WebviewWindowEvent, WebviewWindows,
  core::{
    context::{AppContext, AppContextApi},
    tasks::TaskScope,
  },
  iced::ui_perf,
};
#[cfg(target_os = "macos")]
use objc2::Message as _;
use std::{
  sync::{Arc, Mutex},
  time::Duration,
};

#[derive(Default)]
struct Evidence {
  viewport: Option<[u32; 2]>,
  closes: u32,
  passed: bool,
  error: Option<String>,
}
type Shared = Arc<Mutex<Evidence>>;

async fn wait(e: &Shared, until: impl Fn(&Evidence) -> bool) -> Result<()> {
  tokio::time::timeout(Duration::from_secs(6), async {
    loop {
      {
        let e = e.lock().unwrap();
        if let Some(error) = &e.error {
          anyhow::bail!("{error}");
        }
        if until(&e) {
          return Ok(());
        }
      }
      tokio::time::sleep(Duration::from_millis(25)).await;
    }
  })
  .await?
}

async fn viewport(w: &WebviewWindows, e: &Shared, target: [u32; 2]) -> Result<()> {
  // Query with the framework's page bridge. A placeholder, detached view or stale
  // document cannot acknowledge both the current viewport and a typed Unicode reply.
  for _ in 0..80 {
    if w.instance_id("main").is_some() {
      let _=w.eval("main", "void (async()=>{if(await lintel.invoke('greet','测试')==='你好，测试！')await lintel.invoke('viewport',[innerWidth,innerHeight])})().catch(()=>{})");
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
    let evidence = e.lock().unwrap();
    if evidence.viewport == Some(target) {
      return Ok(());
    }
    if let Some(err) = &evidence.error {
      anyhow::bail!("{err}");
    }
  }
  anyhow::bail!(
    "missing bridge/viewport {target:?}, last {:?}",
    e.lock().unwrap().viewport
  )
}

#[cfg(target_os = "macos")]
async fn inspect_and_resize(context: &AppContext, native: bool) -> Result<()> {
  let (tx, rx) = tokio::sync::oneshot::channel();
  context.run_on_app_main_thread(move || {
    fn has_child(view: &objc2_app_kit::NSView) -> bool {
      view.class().name().to_bytes().ends_with(b"CefBrowserHostView") || view.subviews().iter().any(|v| has_child(&v))
    }
    let result = (|| -> Result<()> {
      let mtm = objc2::MainThreadMarker::new().ok_or_else(|| anyhow::anyhow!("expected main thread"))?;
      let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
      let win = app
        .windows()
        .iter()
        .find(|w| w.title().to_string() == "Lintel WebView Pilot")
        .ok_or_else(|| anyhow::anyhow!("pilot window missing"))?;
      let content = win
        .contentView()
        .ok_or_else(|| anyhow::anyhow!("content view missing"))?;
      anyhow::ensure!(
        has_child(&content) == native,
        "native child hierarchy disagrees with requested mode"
      );
      let mut size = content.bounds().size;
      size.width = 704.0;
      size.height = 496.0;
      win.setContentSize(size);
      Ok(())
    })();
    let _ = tx.send(result);
  })?;
  rx.await?
}

#[cfg(target_os = "windows")]
async fn inspect_and_resize(context: &AppContext, native: bool) -> Result<()> {
  use windows::{
    Win32::{
      Foundation::RECT,
      System::Threading::GetCurrentThreadId,
      UI::{
        HiDpi::GetDpiForWindow,
        WindowsAndMessaging::{
          FindWindowExW, FindWindowW, GetClientRect, GetWindowRect, GetWindowThreadProcessId, SWP_NOACTIVATE,
          SWP_NOMOVE, SWP_NOZORDER, SetWindowPos,
        },
      },
    },
    core::w,
  };
  let (tx, rx) = tokio::sync::oneshot::channel();
  context.run_on_app_main_thread(move || {
    // Never resize another process's window, even if another pilot has the same title.
    let result = (|| unsafe {
      let parent = FindWindowW(None, w!("Lintel WebView Pilot"))?;
      anyhow::ensure!(
        GetWindowThreadProcessId(parent, None) == GetCurrentThreadId(),
        "not this pilot's window"
      );
      let child = FindWindowExW(parent, None, w!("CefBrowserWindow"), None);
      anyhow::ensure!(
        child.is_ok() == native,
        "native child hierarchy disagrees with requested mode"
      );
      let (mut client, mut outer) = (RECT::default(), RECT::default());
      GetClientRect(parent, &mut client)?;
      GetWindowRect(parent, &mut outer)?;
      if let Ok(child) = child {
        let mut inner = RECT::default();
        GetClientRect(child, &mut inner)?;
        anyhow::ensure!(inner == client, "CEF child does not fill the client area");
      }
      let dpi = GetDpiForWindow(parent) as i32;
      anyhow::ensure!(dpi > 0, "missing window DPI");
      let px = |dip: i32| (dip * dpi + 48) / 96;
      let width = outer.right - outer.left - client.right + px(704);
      let height = outer.bottom - outer.top - client.bottom + px(496);
      SetWindowPos(
        parent,
        None,
        0,
        0,
        width,
        height,
        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
      )?;
      Ok(())
    })();
    let _ = tx.send(result);
  })?;
  rx.await?
}

async fn pixels(w: &WebviewWindows, changed: bool) -> Result<()> {
  for _ in 0..24 {
    let shot = w.screenshot("main").await?;
    let (ww, hh) = (shot.size.width as usize, shot.size.height as usize);
    let at = |percent: usize| {
      let i = (hh * 90 / 100 * ww + ww * percent / 100) * 4;
      shot.rgba.get(i..i + 3)
    };
    let left: &[u8] = if changed { &[0, 255, 0] } else { &[255, 0, 0] };
    if at(6) == Some(left) && at(94) == Some(&[0, 0, 255]) {
      return Ok(());
    }
    tokio::time::sleep(Duration::from_millis(60)).await;
  }
  anyhow::bail!("compositor did not retain the expected separate left/right pixel colors")
}

async fn scenario(context: &AppContext, w: &WebviewWindows, e: &Shared, native: bool) -> Result<()> {
  viewport(w, e, [840, 580]).await?;
  inspect_and_resize(context, native).await?;
  viewport(w, e, [704, 496]).await?;
  if native {
    anyhow::ensure!(
      w.screenshot("main")
        .await
        .unwrap_err()
        .to_string()
        .contains("native full-page")
    );
  } else {
    pixels(w, false).await?;
    w.eval("main", "document.getElementById('left').style.background='#00ff00'")?;
    pixels(w, true).await?;
  }
  let stats = ui_perf::snapshot();
  let paints: u64 = stats
    .entries
    .iter()
    .filter(|e| e.kind == "webview_paint")
    .map(|e| e.count)
    .sum();
  let count = |key: &str| stats.counters.iter().find(|(k, _)| k == key).map_or(0, |(_, v)| *v);
  let (metal, blit, full, partial) = (
    count("cef_metal_copy"),
    count("cef_metal_blit"),
    count("cef_cpu_full_upload"),
    count("cef_cpu_dirty_upload"),
  );
  println!(
    "PILOT_RENDER native={native} paints={paints} metal_copy={metal} metal_blit={blit} cpu_full={full} cpu_dirty={partial} viewport=704x496"
  );
  let compat = std::env::var("LINTEL_CEF_OSR_COMPAT").as_deref() == Ok("1");
  if native {
    anyhow::ensure!(paints + metal + blit + full + partial == 0);
  } else if cfg!(target_os = "windows") {
    // Software Iced has no texture uploads. Both renderers must pass the pixel and damage checks above.
    anyhow::ensure!(paints > 0 && metal == 0 && blit == 0 && (!compat || partial == 0));
  } else if std::env::var("LINTEL_CEF_OSR_CPU").as_deref() == Ok("1") {
    anyhow::ensure!(full > 0 && if compat { partial == 0 } else { partial > 0 });
  } else {
    anyhow::ensure!(if compat {
      blit > 0 && metal == 0
    } else {
      metal > 0 && blit == 0
    });
  }
  let first = w
    .instance_id("main")
    .ok_or_else(|| anyhow::anyhow!("missing instance"))?;
  w.close("main")?;
  wait(e, |e| e.closes == 1).await?;
  e.lock().unwrap().viewport = None;
  let second = w.reopen("main")?;
  anyhow::ensure!(first != second);
  viewport(w, e, [840, 580]).await?;
  e.lock().unwrap().passed = true;
  w.quit()
}

pub fn run(app: WebviewApplication, native: bool) -> Result<()> {
  let evidence = Shared::default();
  let (ready, events, setup) = (evidence.clone(), evidence.clone(), evidence.clone());
  app
    .exit_on_last_window(false)
    .command("viewport", move |v: [u32; 2]| {
      ready.lock().unwrap().viewport = Some(v);
      Ok(())
    })
    .on_window_event(move |_, event| {
      let mut e = events.lock().unwrap();
      match event {
        WebviewWindowEvent::Closed => e.closes += 1,
        WebviewWindowEvent::OpenFailed { description } => e.error = Some(description),
        WebviewWindowEvent::LoadFailed { description, .. } => e.error = Some(format!("{description:?}")),
        _ => {}
      }
    })
    .try_setup(move |context, w| {
      ui_perf::set_enabled(true);
      let (context_copy, e) = (context.clone(), setup.clone());
      context.spawn_task(TaskScope::Application, async move {
        let r = tokio::time::timeout(Duration::from_secs(25), scenario(&context_copy, &w, &e, native)).await;
        if let Err(error) = r.map_err(anyhow::Error::from).and_then(|r| r) {
          eprintln!("pilot failed: {error:#}");
          e.lock().unwrap().error = Some(error.to_string());
          let _ = w.quit();
        }
      })?;
      Ok(())
    })
    .run(env!("CARGO_PKG_VERSION"))?;
  let e = evidence.lock().unwrap();
  anyhow::ensure!(
    e.passed && e.closes == 2 && e.error.is_none(),
    "pilot did not complete: closes={}, error={:?}",
    e.closes,
    e.error
  );
  println!("LINTEL_FULL_PAGE_SMOKE_OK native={native} closes={}", e.closes);
  Ok(())
}
