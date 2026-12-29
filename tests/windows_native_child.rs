//! Exercises the actual Win32 operations without linking a CEF SDK.
#![cfg(target_os = "windows")]

#[path = "../crates/lintel-iced-widgets/src/webview/instance/windows_native/child.rs"]
mod child;

use child::{Child, client_size};
use windows::{
  Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
      CreateWindowExW, DestroyWindow, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos, WS_CHILD, WS_POPUP,
    },
  },
  core::{Result, w},
};

struct Parent(HWND);

fn window(parent: Option<HWND>) -> Result<HWND> {
  unsafe {
    CreateWindowExW(
      Default::default(),
      w!("STATIC"),
      None,
      if parent.is_some() { WS_CHILD } else { WS_POPUP },
      0,
      0,
      80,
      60,
      parent.unwrap_or_default(),
      None,
      None,
      None,
    )
  }
}

impl Drop for Parent {
  fn drop(&mut self) {
    // Also destroys any surviving test children in the event of an assertion failure.
    let _ = unsafe { DestroyWindow(self.0) };
  }
}

#[test]
fn fits_physical_client_pixels_and_closes_only_the_child() -> Result<()> {
  let parent = Parent(window(None)?);
  let hwnd = window(Some(parent.0))?;
  let child = Child::for_parent(parent.0, hwnd).expect("direct child on creator thread");
  for (w, h) in [(351, 213), (0, 0), (639, 479)] {
    unsafe { SetWindowPos(parent.0, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE) }?;
    child.fit()?;
    assert_eq!(client_size(hwnd)?, (w, h));
  }
  child.close()?;
  assert!(Child::for_parent(parent.0, hwnd).is_none());
  assert_eq!(client_size(parent.0)?, (639, 479));
  Ok(())
}

#[test]
fn rejects_parent_sibling_and_wrong_thread_handles() -> Result<()> {
  let a = Parent(window(None)?);
  let b = Parent(window(None)?);
  let hwnd = window(Some(a.0))?;
  assert!(Child::for_parent(a.0, a.0).is_none());
  assert!(Child::for_parent(b.0, hwnd).is_none());
  let live = (a.0.0 as usize, hwnd.0 as usize);
  std::thread::spawn(move || assert!(Child::for_parent(HWND(live.0 as _), HWND(live.1 as _)).is_none()))
    .join()
    .unwrap();
  assert!(Child::for_parent(a.0, hwnd).is_some());
  Ok(())
}
