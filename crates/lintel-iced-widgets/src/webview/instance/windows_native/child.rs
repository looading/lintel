use windows::{
  Win32::{
    Foundation::{HWND, RECT},
    System::Threading::GetCurrentThreadId,
    UI::WindowsAndMessaging::{
      DestroyWindow, GA_PARENT, GUITHREADINFO, GetAncestor, GetClientRect, GetForegroundWindow, GetGUIThreadInfo,
      GetWindowThreadProcessId, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
    },
  },
  core::Result,
};

pub(super) fn client_size(parent: HWND) -> Result<(i32, i32)> {
  let mut rect = RECT::default();
  unsafe { GetClientRect(parent, &mut rect) }?;
  Ok((rect.right - rect.left, rect.bottom - rect.top))
}

/// Transient borrow on the child window's own thread, never stored between callbacks.
pub(super) struct Child {
  parent: HWND,
  hwnd: HWND,
}

impl Child {
  pub(super) fn for_parent(parent: HWND, hwnd: HWND) -> Option<Self> {
    if parent.is_invalid() || hwnd.is_invalid() || hwnd == parent {
      return None;
    }
    // GA_PARENT checks actual hierarchy (unlike GetParent, which can return a popup owner).
    let owned =
      unsafe { GetWindowThreadProcessId(hwnd, None) == GetCurrentThreadId() && GetAncestor(hwnd, GA_PARENT) == parent };
    owned.then_some(Self { parent, hwnd })
  }

  pub(super) fn fit(&self) -> Result<()> {
    let (w, h) = client_size(self.parent)?;
    unsafe { SetWindowPos(self.hwnd, None, 0, 0, w, h, SWP_NOZORDER | SWP_NOACTIVATE) }
  }

  pub(super) fn parent_has_focus(&self) -> bool {
    let mut gui = GUITHREADINFO {
      cbSize: size_of::<GUITHREADINFO>() as _,
      ..Default::default()
    };
    // A delayed activation for another window or focus already inside an IME/popup
    // must be left alone. Thread ID 0 asks for the foreground input queue.
    unsafe {
      GetForegroundWindow() == self.parent && GetGUIThreadInfo(0, &mut gui).is_ok() && gui.hwndFocus == self.parent
    }
  }

  pub(super) fn close(self) -> Result<()> {
    unsafe { DestroyWindow(self.hwnd) }
  }
}
