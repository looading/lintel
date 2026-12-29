//! Windows pilot DLL; load with the matching official bootstrap (docs/webview-presentation.md).
#![cfg(target_os = "windows")]

#[path = "native_full_page/app.rs"]
mod pilot;

lintel::windows_cef_entry!(pilot::run);
