//! Iced owns the top-level HWND on the app thread. CEF's multi-threaded loop
//! creates, resizes and closes its child on TID_UI. Neither thread waits for the other.
use super::{BrowserId, CefBrowser, CefMessage, DisplayInfo, LaunchConfig, LaunchId, RawHandle};
use crate::webview::{WebviewFocusReason, WebviewUiCommand};
use cef::{ImplBrowser, ImplBrowserHost};
use child::{Child, client_size};
use lintel_lib_iced::{self as iced, Subscription, Task, iced_wgpu::wgpu::rwh::RawWindowHandle, window};
use std::{
  num::NonZeroIsize,
  sync::{
    Arc, OnceLock,
    atomic::{AtomicBool, Ordering},
  },
};
use windows::Win32::Foundation::HWND;

mod child;

struct Parent {
  hwnd: NonZeroIsize,
  // The number alone could be recycled. Release with this launch on failure or OnBeforeClose.
  _owner: Arc<dyn window::Window + Send + Sync>,
}

#[derive(Default)]
pub(super) struct NativePage {
  parent: OnceLock<Parent>,
  resize_queued: AtomicBool,
  close_after_create: AtomicBool,
}

impl NativePage {
  pub(super) fn launch(
    self: Arc<Self>,
    window_id: window::Id,
    launch_id: LaunchId,
    build: impl FnOnce(DisplayInfo) -> LaunchConfig + Send + 'static,
  ) -> Task<CefMessage> {
    let lease = self.clone();
    window::run_owned(window_id, move |owner| {
      let Ok(RawWindowHandle::Win32(win)) = owner.window_handle().map(|h| h.as_raw()) else {
        return Err("native Win32 parent unavailable");
      };
      lease
        .parent
        .set(Parent {
          hwnd: win.hwnd,
          _owner: owner,
        })
        .map_err(|_| "native parent already bound")?;
      Ok(build(DisplayInfo {
        window_id,
        screen_info: None,
        device_scale_factor: 1.0, // OSR-only metadata; native sizing reads physical client pixels.
        raw_handle: RawHandle(RawWindowHandle::Win32(win)),
        is_gpu_rendering: false,
      }))
    })
    .collect()
    .then(
      move |mut result| match result.pop().unwrap_or(Err("native parent closed during creation")) {
        Ok(config) => Task::perform(self.clone().create(config), move |result| {
          result.unwrap_or_else(|reason| CefMessage::CreationFailed(launch_id, reason))
        }),
        Err(reason) => Task::done(CefMessage::CreationFailed(launch_id, reason)),
      },
    )
  }

  async fn create(self: Arc<Self>, config: LaunchConfig) -> Result<CefMessage, &'static str> {
    // CreateBrowserSync requires an initialized context; a new incognito or
    // partitioned profile need not be ready when CreateContext returns.
    let (ready, wait) = tokio::sync::oneshot::channel();
    let mut context =
      CefBrowser::request_context(&config, Some(ready)).ok_or("CEF refused the page request context")?;
    tokio::time::timeout(std::time::Duration::from_secs(30), wait)
      .await
      .map_err(|_| "CEF page request context initialization timed out")?
      .map_err(|_| "CEF canceled page request context initialization")?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    crate::post_task_sync_ui!(move || {
      // Retain the parent across CreateBrowserSync; read its size after the wait.
      let result = match self.hwnd().and_then(|hwnd| client_size(hwnd).ok()) {
        Some((width, height)) => CefBrowser::launch_in_context(
          config,
          Some(cef::Rect {
            width,
            height,
            ..Default::default()
          }),
          &mut context,
        ),
        None => CefMessage::CreationFailed(config.launch_id, "cannot read native parent client bounds"),
      };
      let _ = tx.send(result);
    })
    .map_err(|_| "cannot schedule native browser creation on CEF UI")?;
    rx.await.map_err(|_| "CEF canceled native browser creation")
  }

  fn hwnd(&self) -> Option<HWND> {
    Some(HWND(self.parent.get()?.hwnd.get() as _))
  }

  pub(super) fn close_after_create(&self) -> bool {
    self.close_after_create.load(Ordering::Relaxed)
  }

  /// Resolve the live browser every time. No child HWND escapes its owning thread
  /// or survives a close/reopen. An OSR host would return the parent itself.
  fn child(&self, id: BrowserId) -> Option<(cef::BrowserHost, Child)> {
    live_child(self.hwnd()?, id)
  }

  fn post(self: &Arc<Self>, f: impl FnOnce(&Self) + Send + 'static) -> crate::webview::Result<()> {
    let page = Arc::downgrade(self);
    crate::post_task_sync_ui!(move || {
      if let Some(page) = page.upgrade() {
        f(&page);
      }
    })
  }

  pub(super) fn sync_bounds(self: &Arc<Self>, id: BrowserId) {
    if self.resize_queued.swap(true, Ordering::AcqRel) {
      return;
    }
    if let Err(error) = self.post(move |page| {
      page.resize_queued.store(false, Ordering::Release);
      if let Some((_host, child)) = page.child(id)
        && let Err(error) = child.fit()
      {
        tracing::warn!(?id, %error, "cannot resize native CEF child");
      }
    }) {
      self.resize_queued.store(false, Ordering::Release);
      tracing::warn!(?id, %error, "cannot queue native CEF resize");
    }
  }

  pub(super) fn focus_if_parent_focused(self: &Arc<Self>, id: BrowserId) {
    if let Err(error) = self.post(move |page| {
      if let Some((host, child)) = page.child(id)
        && child.parent_has_focus()
      {
        host.set_focus(1);
      }
    }) {
      tracing::warn!(?id, %error, "cannot queue native CEF focus");
    }
  }
}

fn live_child(parent: HWND, id: BrowserId) -> Option<(cef::BrowserHost, Child)> {
  let host = cef::browser_host_get_browser_by_identifier(id.inner())
    .filter(|b| b.is_valid() == 1)?
    .host()?;
  if host.is_window_rendering_disabled() != 0 {
    return None;
  }
  let child = Child::for_parent(parent, HWND(host.window_handle().0.cast()))?;
  Some((host, child))
}

/// Alloy has finished unload. If Iced has logically retired the window it will no
/// longer deliver WM_CLOSE for the retained parent. Complete our own child's close
/// on the next CEF UI turn instead. Never destroy a window inside DoClose itself.
pub(in crate::webview) fn defer_accepted_close(parent: isize, id: BrowserId) -> bool {
  if live_child(HWND(parent as _), id).is_none() {
    return false;
  }
  let mut task = crate::webview::task::IcyTask::build(move || {
    if let Some((_host, child)) = live_child(HWND(parent as _), id)
      && let Err(error) = child.close()
    {
      tracing::error!(?id, %error, "cannot finish accepted native CEF close");
    }
  });
  // cef_post_task would execute inline here. If posting fails, leave Alloy's
  // standard root WM_CLOSE protocol in effect.
  cef::post_task(cef::sys::cef_thread_id_t::TID_UI.into(), Some(&mut task)) == 1
}

impl CefBrowser {
  /// Handle a close request, including a mandatory WM_CLOSE from Alloy.
  /// Only OnBeforeClose completes the close and releases the parent.
  pub fn request_windows_native_close(&self) -> anyhow::Result<()> {
    let page = self
      .native_parent
      .as_ref()
      .ok_or_else(|| anyhow::anyhow!("no native parent"))?;
    let Some(id) = self.id else {
      page.close_after_create.store(true, Ordering::Relaxed);
      return Ok(());
    };
    page.post(move |page| {
      let Some((host, child)) = page.child(id) else { return };
      if host.is_ready_to_be_closed() != 1 {
        host.close_browser(1);
      } else if let Err(error) = child.close() {
        tracing::error!(?id, %error, "cannot close native CEF child");
      }
    })?;
    Ok(())
  }
}

pub(super) fn window_events(window: window::Id, browser: BrowserId) -> Subscription<CefMessage> {
  window::events()
    .with((window, browser))
    .filter_map(|((own, browser), (id, event))| {
      if own != id {
        return None;
      }
      match event {
        window::Event::Resized(size) => Some(CefMessage::BoundsChanged(browser, iced::Rectangle::with_size(size))),
        window::Event::Rescaled(scale) => Some(CefMessage::Rescaled(browser, scale)),
        window::Event::Focused => Some(CefMessage::UiCommand(WebviewUiCommand::SetWebviewFocus {
          browser_id: browser,
          focused: true,
          reason: WebviewFocusReason::ApiRequested,
        })),
        _ => None,
      }
    })
}
