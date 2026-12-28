use std::{fmt::Debug, ptr::null_mut, sync::Arc};

use atomic_take::AtomicTake;
use cef::{ImplBrowser, ImplBrowserHost, ImplLifeSpanHandler, LifeSpanHandler, WrapLifeSpanHandler, rc::*, sys};
use tokio::sync::mpsc::{OwnedPermit, Receiver, Sender};

use crate::webview::{
  BrowserId,
  client::IcyClientState,
  instance::{LaunchId, remove_webview, webview_states},
};

#[derive(Clone)]
pub enum LifeSpanEvent {
  Created {
    launch_id: LaunchId,
    browser_id: BrowserId,
    is_popup: bool,
  },
  Closed {
    browser_id: BrowserId,
  },
  CreatePopup {
    browser_id: BrowserId,
    target_url: String,
  },
}

impl Debug for LifeSpanEvent {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      Self::Closed { browser_id } => f
        .debug_struct("LifeSpanEvent::Closed")
        .field("browser_id", &browser_id)
        .finish(),
      Self::Created {
        launch_id,
        browser_id,
        is_popup,
      } => f
        .debug_struct("LifeSpanEvent::Created")
        .field("launch_id", &launch_id)
        .field("browser_id", &browser_id)
        .field("is_popup", &is_popup)
        .finish(),
      Self::CreatePopup { browser_id, .. } => f
        .debug_struct("LifeSpanEvent::CreatePopup")
        .field("browser_id", &browser_id)
        .finish(),
    }
  }
}

#[derive(Clone)]
pub struct IcyLifeSpanHandler {
  tx: Sender<LifeSpanEvent>,
  launch_id: LaunchId,
  render_state: Option<Arc<AtomicTake<IcyClientState>>>,
  #[cfg(target_os = "windows")]
  native_parent: Option<isize>,
  // A burst of rejected popup requests must not strand an accepted close.
  main_close: Arc<AtomicTake<OwnedPermit<LifeSpanEvent>>>,
}

impl IcyLifeSpanHandler {
  pub fn new(launch_id: LaunchId) -> (Self, Receiver<LifeSpanEvent>) {
    let (tx, rx) = tokio::sync::mpsc::channel(8);
    let main_close = tx.clone().try_reserve_owned().expect("fresh life span queue");
    (
      Self {
        tx,
        launch_id,
        render_state: None,
        #[cfg(target_os = "windows")]
        native_parent: None,
        main_close: Arc::new(AtomicTake::new(main_close)),
      },
      rx,
    )
  }

  pub(super) fn with_render_state(mut self, state: IcyClientState) -> Self {
    self.render_state = Some(Arc::new(AtomicTake::new(state)));
    self
  }

  #[cfg(target_os = "windows")]
  pub(super) fn with_native_parent(mut self, parent: Option<isize>) -> Self {
    self.native_parent = parent;
    self
  }

  fn closed(&self, browser_id: BrowserId, is_popup: bool) {
    let event = LifeSpanEvent::Closed { browser_id };
    if !is_popup && let Some(slot) = self.main_close.take() {
      slot.send(event);
    } else if let Err(err) = self.tx.try_send(event) {
      tracing::warn!(?browser_id, is_popup, %err, "cannot send life span event");
    }
  }
}

impl LifeSpanHandlerBuilder {
  pub fn build(handler: IcyLifeSpanHandler) -> LifeSpanHandler {
    LifeSpanHandler::new(Self {
      object: null_mut(),
      handler,
    })
  }
}

pub(crate) struct LifeSpanHandlerBuilder {
  object: *mut RcImpl<sys::cef_life_span_handler_t, Self>,
  handler: IcyLifeSpanHandler,
}

impl Rc for LifeSpanHandlerBuilder {
  fn as_base(&self) -> &sys::cef_base_ref_counted_t {
    unsafe {
      let base = &*self.object;
      std::mem::transmute(&base.cef_object)
    }
  }
}

impl WrapLifeSpanHandler for LifeSpanHandlerBuilder {
  fn wrap_rc(&mut self, object: *mut RcImpl<sys::_cef_life_span_handler_t, Self>) {
    self.object = object;
  }
}

impl Clone for LifeSpanHandlerBuilder {
  fn clone(&self) -> Self {
    let object = unsafe {
      let rc_impl = &mut *self.object;
      rc_impl.interface.add_ref();
      rc_impl
    };

    Self {
      object,
      handler: self.handler.clone(),
    }
  }
}

impl ImplLifeSpanHandler for LifeSpanHandlerBuilder {
  fn get_raw(&self) -> *mut sys::_cef_life_span_handler_t {
    self.object.cast()
  }

  fn on_after_created(&self, browser: Option<&mut cef::Browser>) {
    let Some(browser) = browser else {
      return;
    };
    if let Some(host) = browser.host() {
      if host.is_window_rendering_disabled() == 1 {
        host.set_focus(0);
      } else {
        #[cfg(target_os = "macos")]
        tracing::info!(
          native_handle = !host.window_handle().is_null(),
          "windowed CEF browser created"
        );
      }
    }

    let browser_id = browser.identifier().into();
    let is_popup = browser.is_popup() == 1;
    let launch_id = self.handler.launch_id;
    let event = LifeSpanEvent::Created {
      launch_id,
      browser_id,
      is_popup,
    };
    tracing::info!(?event, "browser created in cef");
    // OnAfterCreated can run on Windows TID_UI before the caller returns from
    // CreateBrowser. Carry the OSR state with the client instead of posting it later.
    if !is_popup && let Some(state) = self.handler.render_state.as_ref().and_then(|s| s.take()) {
      webview_states().with_borrow_mut(|states| states.insert(browser_id, state));
    }
    if let Err(err) = self.handler.tx.try_send(event) {
      tracing::warn!(?browser_id, is_popup, %err, "cannot send life span event");
    }
  }

  #[cfg(target_os = "windows")]
  fn do_close(&self, browser: Option<&mut cef::Browser>) -> i32 {
    match (self.handler.native_parent, browser) {
      (Some(parent), Some(browser)) if browser.is_popup() == 0 => {
        crate::webview::instance::windows_native::defer_accepted_close(parent, browser.identifier().into()) as i32
      }
      _ => 0,
    }
  }

  fn on_before_close(&self, browser: Option<&mut cef::Browser>) {
    let Some(browser) = browser else {
      return;
    };
    let browser_id = browser.identifier().into();

    remove_webview(browser_id);
    let is_popup = browser.is_popup() == 1;
    tracing::info!(?browser_id, "browser closed");
    self.handler.closed(browser_id, is_popup);
  }

  fn on_before_popup(
    &self,
    browser: Option<&mut cef::Browser>,
    _frame: Option<&mut cef::Frame>,
    popup_id: ::std::os::raw::c_int,
    target_url: Option<&cef::CefString>,
    _target_frame_name: Option<&cef::CefString>,
    _target_disposition: cef::WindowOpenDisposition,
    user_gesture: ::std::os::raw::c_int,
    _popup_features: Option<&cef::PopupFeatures>,
    _window_info: Option<&mut cef::WindowInfo>,
    _client: Option<&mut Option<cef::Client>>,
    _settings: Option<&mut cef::BrowserSettings>,
    _extra_info: Option<&mut Option<cef::DictionaryValue>>,
    _no_javascript_access: Option<&mut ::std::os::raw::c_int>,
  ) -> ::std::os::raw::c_int {
    tracing::info!(popup_id, user_gesture, "new popup browser");
    if let Some(browser) = browser
      && let Some(target_url) = target_url.map(|url| url.to_string())
    {
      if let Err(err) = self.handler.tx.try_send(LifeSpanEvent::CreatePopup {
        browser_id: browser.identifier().into(),
        // subscribers: std::sync::Arc::new(AtomicTake::new(subscribers)),
        target_url,
      }) {
        tracing::warn!(%err, "cannot send life span event");
      }

      tracing::info!(popup_id, "popup to be created");

      // 取消创建popup
      return true as _;
    }
    true as _
  }

  fn on_before_popup_aborted(&self, browser: Option<&mut cef::Browser>, popup_id: ::std::os::raw::c_int) {
    let browser_id: Option<BrowserId> = browser.map(|b| b.identifier().into());
    tracing::warn!(?browser_id, popup_id, "popup aborted");
  }

  fn on_before_dev_tools_popup(
    &self,
    _browser: Option<&mut cef::Browser>,
    _window_info: Option<&mut cef::WindowInfo>,
    _client: Option<&mut Option<cef::Client>>,
    _settings: Option<&mut cef::BrowserSettings>,
    _extra_info: Option<&mut Option<cef::DictionaryValue>>,
    use_default_window: Option<&mut ::std::os::raw::c_int>,
  ) {
    tracing::info!("open devtools window");
    if let Some(default_window) = use_default_window {
      *default_window = true as _;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn main_close_survives_a_full_popup_queue_in_fifo_order() {
    let (handler, mut events) = IcyLifeSpanHandler::new(LaunchId::unique());
    let id = BrowserId::new(7);
    let mut queued = 0;
    while handler
      .tx
      .try_send(LifeSpanEvent::CreatePopup {
        browser_id: id,
        target_url: String::new(),
      })
      .is_ok()
    {
      queued += 1;
    }
    assert!(queued > 0);
    // The callback's clone shares one reserved slot with the original handler.
    handler.clone().closed(id, false);
    for _ in 0..queued {
      assert!(matches!(events.try_recv(), Ok(LifeSpanEvent::CreatePopup { .. })));
    }
    assert!(matches!(events.try_recv(), Ok(LifeSpanEvent::Closed { browser_id }) if browser_id == id));
    assert!(events.try_recv().is_err());
  }
}
