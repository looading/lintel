//! Chained Rust panic capture for native hosts.
//!
//! Installs a panic hook that records the panic message, source location and a bounded
//! backtrace as a private JSON file. The hook chains to the previously installed hook so
//! `lintel::services::diagnostics` and application hooks keep working. With
//! [`PanicAction::Abort`] the process aborts after recording, which lets the native crash
//! helper capture a minidump even when the build profile uses `panic = "unwind"`.

use std::{
  fs::{self, File},
  io::Write,
  path::{Path, PathBuf},
  sync::{
    Arc, Mutex, Once, Weak,
    atomic::{AtomicU64, Ordering},
  },
  time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};

use crate::{ensure_private_directory, private_file, private_tempdir};

/// File format identifier shared with crash report importers.
pub const PANIC_FORMAT: &str = "lintel-rust-panic-v1";
const MAX_MESSAGE_BYTES: usize = 4 * 1024;
const MAX_PATH_BYTES: usize = 512;
const MAX_THREAD_BYTES: usize = 128;
const MAX_BACKTRACE_BYTES: usize = 48 * 1024;
const MAX_RECORD_BYTES: usize = 64 * 1024;
const DEFAULT_MAX_RECORDS: usize = 64;

static OWNER: Mutex<Weak<PanicState>> = Mutex::new(Weak::new());
static INSTALL: Once = Once::new();
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// What the hook does after recording and chaining to the previous hook.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PanicAction {
  /// Keep the normal unwind or abort behaviour of the build profile.
  #[default]
  Continue,
  /// Call [`std::process::abort`] after recording. The installed native crash helper
  /// captures the abort as a fatal report when present.
  Abort,
}

/// App-owned panic record storage and hook behaviour.
#[derive(Clone, Debug)]
pub struct PanicConfig {
  pub directory: PathBuf,
  pub application_id: String,
  pub version: String,
  pub action: PanicAction,
  pub max_records: usize,
}

impl PanicConfig {
  /// 默认只记录 panic；需要将所有 panic 转为致命故障时显式选择 Abort。
  pub fn new(directory: impl Into<PathBuf>, application_id: impl Into<String>, version: impl Into<String>) -> Self {
    Self {
      directory: directory.into(),
      application_id: application_id.into(),
      version: version.into(),
      action: PanicAction::Continue,
      max_records: DEFAULT_MAX_RECORDS,
    }
  }
}

struct PanicState {
  config: PanicConfig,
  session_id: Option<String>,
}

/// Process-lifetime panic hook. Drop deactivates recording; the installed hook remains
/// chained to the previous hook and becomes a pass-through.
pub struct PanicReporter {
  state: Arc<PanicState>,
}

impl PanicReporter {
  pub fn start(config: PanicConfig) -> Result<Self> {
    Self::start_for_session(config, None)
  }

  /// 将异常关联到宿主生成的会话，不依赖 PID 或捕获时间推断身份。
  pub fn start_for_session(config: PanicConfig, session_id: Option<String>) -> Result<Self> {
    ensure!(
      session_id.as_deref().is_none_or(|id| valid_text(id, 64)),
      "invalid session id"
    );
    ensure!(
      config.directory.is_absolute(),
      "panic record directory must be absolute"
    );
    ensure!(
      valid_text(&config.application_id, 253) && valid_text(&config.version, 128),
      "invalid panic reporter metadata"
    );
    ensure!(
      (1..=1024).contains(&config.max_records),
      "invalid panic record retention limit"
    );
    let root = ensure_panic_directory(&config.directory)?;
    let state = Arc::new(PanicState {
      config: PanicConfig {
        directory: root,
        ..config
      },
      session_id,
    });
    // 只安装一次。新一轮宿主运行替换弱引用，不覆盖其他库在本 hook 后安装的 hook。
    INSTALL.call_once(|| {
      let previous = std::panic::take_hook();
      std::panic::set_hook(Box::new(move |info| {
        let state = OWNER.try_lock().ok().and_then(|owner| owner.upgrade());
        if let Some(state) = &state {
          let _ = record_panic(state, info);
        }
        previous(info);
        if state.is_some_and(|state| state.config.action == PanicAction::Abort) {
          std::process::abort();
        }
      }));
    });
    let mut owner = OWNER
      .lock()
      .map_err(|_| anyhow::anyhow!("panic reporter lock poisoned"))?;
    ensure!(
      owner.upgrade().is_none(),
      "a panic reporter is already installed in this process"
    );
    *owner = Arc::downgrade(&state);
    Ok(Self { state })
  }

  pub fn directory(&self) -> &Path {
    &self.state.config.directory
  }

  /// Explicitly stop recording. Drop performs the same deactivation.
  pub fn shutdown(self) {
    drop(self);
  }
}

fn record_panic(state: &PanicState, info: &std::panic::PanicHookInfo<'_>) -> Result<()> {
  let message = info.payload_as_str().unwrap_or("non-string panic payload");
  let location = info.location();
  let thread = std::thread::current()
    .name()
    .map(|name| truncate_chars(name, MAX_THREAD_BYTES))
    .unwrap_or_else(|| "unnamed".to_owned());
  let mut backtrace = StackText(String::new());
  let _ = std::fmt::write(
    &mut backtrace,
    format_args!("{}", std::backtrace::Backtrace::force_capture()),
  );
  let backtrace = backtrace.0;
  let occurred_at = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .ok()
    .and_then(|elapsed| u64::try_from(elapsed.as_millis()).ok())
    .unwrap_or_default();
  let mut record = serde_json::json!({
    "format": PANIC_FORMAT,
    "session_id": state.session_id,
    "application_id": state.config.application_id,
    "version": state.config.version,
    "process_id": std::process::id(),
    "os": std::env::consts::OS,
    "architecture": std::env::consts::ARCH,
    "thread": thread,
    "occurred_at_unix_ms": occurred_at,
    "message": truncate_chars(message, MAX_MESSAGE_BYTES),
    "location": {
      "file": location.map(|location| truncate_chars(location.file(), MAX_PATH_BYTES)),
      "line": location.map(|location| location.line()),
      "column": location.map(|location| location.column()),
    },
    "backtrace": truncate_chars(&backtrace, MAX_BACKTRACE_BYTES),
  });
  let mut bytes = serde_json::to_vec_pretty(&record)?;
  if bytes.len() > MAX_RECORD_BYTES {
    record["backtrace"] = serde_json::Value::String(truncate_chars(&backtrace, MAX_BACKTRACE_BYTES / 8));
    record["message"] = serde_json::Value::String(truncate_chars(message, 1024));
    bytes = serde_json::to_vec_pretty(&record)?;
  }
  ensure!(bytes.len() <= MAX_RECORD_BYTES, "panic record too large");
  write_record(&state.config.directory, &bytes, state.config.max_records)
}

fn write_record(directory: &Path, bytes: &[u8], max_records: usize) -> Result<()> {
  let sequence = SEQUENCE.fetch_add(1, Ordering::AcqRel);
  let stamp = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .ok()
    .and_then(|elapsed| u64::try_from(elapsed.as_millis()).ok())
    .unwrap_or_default();
  let name = format!("panic-{stamp:020}-{}-{sequence:020}.json", std::process::id());
  let staging = private_tempdir(directory, ".panic-")?;
  let temp = staging.path().join("record.json");
  {
    let mut file: File = private_file(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
  }
  fs::rename(&temp, directory.join(&name)).context("cannot publish panic record")?;
  if let Ok(entries) = fs::read_dir(directory)
    && max_records > 0
  {
    let mut records: Vec<_> = entries
      .flatten()
      .map(|entry| entry.file_name())
      .filter_map(|name| name.to_str().map(str::to_owned))
      .filter(|name| name.starts_with("panic-") && name.ends_with(".json"))
      .collect();
    records.sort();
    for old in records.iter().take(records.len().saturating_sub(max_records)) {
      let _ = fs::remove_file(directory.join(old));
    }
  }
  Ok(())
}

struct StackText(String);
impl std::fmt::Write for StackText {
  fn write_str(&mut self, value: &str) -> std::fmt::Result {
    let remaining = MAX_BACKTRACE_BYTES.saturating_sub(self.0.len());
    if value.len() > remaining {
      self.0.push_str(&value[..value.floor_char_boundary(remaining)]);
      return Err(std::fmt::Error);
    }
    self.0.push_str(value);
    Ok(())
  }
}

fn truncate_chars(value: &str, max_bytes: usize) -> String {
  if value.len() <= max_bytes {
    return value.to_owned();
  }
  let mut end = max_bytes;
  while end > 0 && !value.is_char_boundary(end) {
    end -= 1;
  }
  value[..end].to_owned()
}

fn valid_text(value: &str, max_len: usize) -> bool {
  !value.is_empty() && value.len() <= max_len && !value.chars().any(char::is_control)
}

fn ensure_panic_directory(path: &Path) -> Result<PathBuf> {
  let mut builder = fs::DirBuilder::new();
  builder.recursive(true);
  #[cfg(unix)]
  {
    use std::os::unix::fs::DirBuilderExt;
    builder.mode(0o700);
  }
  builder
    .create(path)
    .context("cannot create the panic record directory")?;
  ensure_private_directory(path)?;
  Ok(path.canonicalize()?)
}

#[cfg(test)]
mod tests {
  use std::{
    panic::AssertUnwindSafe,
    sync::{Arc, Mutex},
  };

  use super::*;

  static TEST_LOCK: Mutex<()> = Mutex::new(());

  #[test]
  fn record_contains_message_location_and_backtrace() {
    let _serial = TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let temporary = tempfile::tempdir().unwrap();
    let directory = temporary.path().join("panics");
    let config = PanicConfig {
      action: PanicAction::Continue,
      ..PanicConfig::new(&directory, "dev.example.panic-test", "2.3.4")
    };
    let reporter = PanicReporter::start(config).unwrap();
    assert!(PanicReporter::start(PanicConfig::new(&directory, "dev.example.other", "1.0.0")).is_err());
    let previous_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let previous = previous_calls.clone();
    let chained = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
      previous.fetch_add(1, Ordering::AcqRel);
      chained(info);
    }));
    let caught = std::panic::catch_unwind(AssertUnwindSafe(|| {
      panic!("probe message 中文");
    }));
    assert!(caught.is_err());
    assert_eq!(previous_calls.load(Ordering::Acquire), 1);
    let entries: Vec<_> = fs::read_dir(reporter.directory())
      .unwrap()
      .map(|entry| entry.unwrap().path())
      .collect();
    assert_eq!(entries.len(), 1);
    let record: serde_json::Value = serde_json::from_slice(&fs::read(&entries[0]).unwrap()).unwrap();
    assert_eq!(record["format"], PANIC_FORMAT);
    assert_eq!(record["application_id"], "dev.example.panic-test");
    assert_eq!(record["version"], "2.3.4");
    assert_eq!(record["process_id"], std::process::id());
    assert_eq!(record["message"], "probe message 中文");
    assert_eq!(record["location"]["file"].as_str().unwrap().ends_with("panic.rs"), true);
    assert_eq!(record["location"]["line"].as_u64().unwrap() > 0, true);
    assert!(record["backtrace"].as_str().unwrap().contains("lintel_crash"));
    assert_eq!(record["thread"], std::thread::current().name().unwrap_or("unnamed"));
    #[cfg(unix)]
    {
      use std::os::unix::fs::PermissionsExt;
      assert_eq!(
        fs::metadata(reporter.directory()).unwrap().permissions().mode() & 0o077,
        0
      );
      assert_eq!(fs::metadata(&entries[0]).unwrap().permissions().mode() & 0o077, 0);
    }
    reporter.shutdown();
  }

  #[test]
  fn retention_bounds_stored_records() {
    let _serial = TEST_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    let temporary = tempfile::tempdir().unwrap();
    let directory = temporary.path().join("panics");
    let config = PanicConfig {
      action: PanicAction::Continue,
      max_records: 2,
      ..PanicConfig::new(&directory, "dev.example.retention", "1.0.0")
    };
    let reporter = PanicReporter::start(config).unwrap();
    for index in 0..4 {
      let _ = std::panic::catch_unwind(AssertUnwindSafe(|| panic!("panic {index}")));
    }
    let entries: Vec<_> = fs::read_dir(reporter.directory())
      .unwrap()
      .map(|entry| entry.unwrap().file_name())
      .collect();
    assert!(entries.len() <= 2, "retention kept {entries:?}");
    reporter.shutdown();
  }
}
