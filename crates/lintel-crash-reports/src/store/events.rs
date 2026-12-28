//! 文本故障和会话共用原有报告索引、配额、上传策略和回执。正文和索引同事务提交。
use super::*;
use crate::ReportSource;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

pub(super) const SOURCES: [&str; 3] = ["rust-panic", "webview-js", "host-session"];
pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS event_bodies(report_id TEXT PRIMARY KEY REFERENCES reports(id) ON DELETE CASCADE, body TEXT NOT NULL);
CREATE TRIGGER IF NOT EXISTS expire_body AFTER UPDATE OF state ON reports WHEN NEW.state='expired'
 BEGIN DELETE FROM event_bodies WHERE report_id=NEW.id; END;
CREATE TABLE IF NOT EXISTS host_sessions(id TEXT PRIMARY KEY, started INTEGER NOT NULL, version TEXT NOT NULL,
 native_id TEXT UNIQUE, outcome TEXT NOT NULL DEFAULT 'unfinished');
CREATE INDEX IF NOT EXISTS host_sessions_started ON host_sessions(started);";
const MAX_EVENT: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(Uuid);

impl std::fmt::Display for SessionId {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    self.0.fmt(f)
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionEnd {
  Clean,
  ReturnedError,
  Unwound,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SessionCounts {
  pub starts: u64,
  pub clean: u64,
  pub returned_error: u64,
  pub unwound: u64,
  pub confirmed_crashes: u64,
  pub unfinished: u64,
}

impl SessionCounts {
  /// 分母为区间内启动的宿主会话，包括仍在运行或未能确认结局的会话。
  pub fn confirmed_crash_rate(&self) -> Option<f64> {
    (self.starts != 0).then(|| self.confirmed_crashes as f64 / self.starts as f64)
  }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "snake_case")]
pub enum JavascriptErrorKind {
  Error,
  UnhandledRejection,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct JavascriptError {
  pub kind: JavascriptErrorKind,
  pub message: String,
  pub line: Option<u32>,
  pub column: Option<u32>,
}

#[derive(Serialize, Deserialize)]
struct PanicLocation {
  file: Option<String>,
  line: Option<u32>,
  column: Option<u32>,
}

#[derive(Serialize, Deserialize)]
struct PanicRecord {
  format: String,
  application_id: String,
  version: String,
  os: String,
  architecture: String,
  session_id: Option<SessionId>,
  occurred_at_unix_ms: u64,
  location: PanicLocation,
  message: String,
  thread: String,
  backtrace: String,
}

impl ReportKind {
  pub(super) fn is_event(self) -> bool {
    !matches!(self, Self::Fatal | Self::ManualSnapshot)
  }
}

impl ReportStore {
  pub(super) fn events_enabled(&self) -> bool {
    self.config.upload.as_ref().is_some_and(|u| u.structured_events)
  }

  pub fn panic_directory(&self) -> PathBuf {
    self.config.directory.join("panics")
  }

  // 只有宿主运行入口调用；打开队列的 uploader、查询以及第二实例均不会创建会话。
  pub fn begin_session(&self, version: &str, native_directory: Option<&Path>) -> Result<SessionId, ReportError> {
    if !importer::valid_text(version, 128) {
      return Err(ReportError::InvalidConfiguration);
    }
    let native_id = native_directory.and_then(Path::file_name).and_then(|p| p.to_str());
    let _lock = self.import_lock_until(|| false)?;
    let mut db = self.connection()?;
    self.ensure_current(&read_settings(&db)?)?;
    let id = SessionId(Uuid::new_v4());
    let time = now_ms();
    let tx = db.transaction()?;
    tx.execute(
      "INSERT INTO host_sessions(id,started,version,native_id) VALUES(?,?,?,?)",
      params![id.to_string(), time, version, native_id],
    )?;
    tx.commit()?;
    self.session_event(&mut db, id, "started", version, time)?;
    Ok(id)
  }

  pub fn end_session(&self, id: SessionId, reason: SessionEnd) -> Result<(), ReportError> {
    let phase = match reason {
      SessionEnd::Clean => "clean",
      SessionEnd::ReturnedError => "returned_error",
      SessionEnd::Unwound => "unwound",
    };
    let _lock = self.import_lock_until(|| false)?;
    let mut db = self.connection()?;
    if let Some((version, started)) = db
      .query_row(
        "UPDATE host_sessions SET outcome=? WHERE id=? AND outcome='unfinished' RETURNING version,started",
        params![phase, id.to_string()],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, u64>(1)?)),
      )
      .optional()?
    {
      self.session_event(&mut db, id, phase, &version, started)?;
    }
    Ok(())
  }

  /// 以 UTC 毫秒的半开区间筛选启动时间，不把 worker、renderer、JS 或单个 panic 当作宿主崩溃。
  pub fn session_counts(&self, from: u64, until: u64, version: Option<&str>) -> Result<SessionCounts, ReportError> {
    if from > until || until > i64::MAX as u64 {
      return Err(ReportError::InvalidConfiguration);
    }
    Ok(self.connection()?.query_row("SELECT count(*),count(*) FILTER(WHERE outcome='clean'),count(*) FILTER(WHERE outcome='returned_error'),
      count(*) FILTER(WHERE outcome='unwound'),count(*) FILTER(WHERE outcome='crashed'),count(*) FILTER(WHERE outcome='unfinished')
      FROM host_sessions WHERE started>=?1 AND started<?2 AND (?3 IS NULL OR version=?3)",params![from,until,version],
      |r| Ok(SessionCounts { starts:r.get(0)?, clean:r.get(1)?, returned_error:r.get(2)?, unwound:r.get(3)?, confirmed_crashes:r.get(4)?, unfinished:r.get(5)? } ))?)
  }

  pub(super) fn native_session(&self, db: &Connection, backend: &str) -> Result<Option<SessionId>, ReportError> {
    db.query_row("SELECT id FROM host_sessions WHERE native_id=?", [backend], |r| {
      r.get::<_, String>(0)
    })
    .optional()?
    .map(|s| {
      Uuid::parse_str(&s)
        .map(SessionId)
        .map_err(|_| ReportError::InvalidReport)
    })
    .transpose()
  }

  pub(super) fn publish_manifest(&self, db: &Connection, m: &Manifest) -> Result<(), ReportError> {
    let tx = db.unchecked_transaction()?;
    record_manifest(&tx, m, "ready", None)?;
    if m.metadata.kind == ReportKind::Fatal
      && m.metadata.source == ReportSource::Native
      && let Some(id) = m.metadata.session_id
    {
      tx.execute(
        "UPDATE host_sessions SET outcome='crashed' WHERE id=? AND native_id=?",
        params![id.to_string(), m.backend_id],
      )?;
    }
    tx.commit()?;
    Ok(())
  }

  fn session_event(
    &self,
    db: &mut Connection,
    id: SessionId,
    phase: &str,
    version: &str,
    started: u64,
  ) -> Result<(), ReportError> {
    let result = self.save_event(
      db,
      ReportKind::Session,
      &format!("{id}:{phase}"),
      Some(id),
      version,
      now_ms(),
      json!({"phase":phase,"started_at_unix_ms":started}),
    );
    // 会话计数独立于报告配额。磁盘队列已满时仍保留正确分母。
    match result {
      Ok(_) | Err(ReportError::FileTooLarge | ReportError::QuotaExceeded) => Ok(()),
      Err(e) => Err(e),
    }
  }

  pub fn record_javascript(
    &self,
    version: &str,
    session: Option<SessionId>,
    error: JavascriptError,
  ) -> Result<ReportId, ReportError> {
    if error.message.len() > 2048 || !importer::valid_text(version, 128) {
      return Err(ReportError::InvalidReport);
    }
    let _lock = self.import_lock_until(|| false)?;
    let mut db = self.connection()?;
    self.ensure_current(&read_settings(&db)?)?;
    self.save_event(
      &mut db,
      ReportKind::JavascriptError,
      &Uuid::new_v4().to_string(),
      session,
      version,
      now_ms(),
      serde_json::to_value(error)?,
    )
  }

  pub(super) fn import_panics(&self, db: &mut Connection, keep: impl Fn() -> bool) -> Result<(), ReportError> {
    let root = match importer::open_root(&self.panic_directory()) {
      Ok(r) => r,
      Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
      Err(e) => return Err(e.into()),
    };
    for entry in root.entries()?.flatten() {
      if !keep() {
        break;
      }
      let name = entry.file_name();
      let Some(name) = name
        .to_str()
        .filter(|n| n.starts_with("panic-") && n.ends_with(".json") && n.len() < 128)
      else {
        continue;
      };
      let Ok(file) = importer::regular_file(&root, Path::new(name)) else {
        continue;
      };
      if file.metadata()?.len() > MAX_EVENT {
        continue;
      }
      let Ok(p) = serde_json::from_reader::<_, PanicRecord>(file.take(MAX_EVENT + 1)) else {
        continue;
      };
      if p.format != "lintel-rust-panic-v1"
        || p.application_id != self.config.application_id
        || !importer::valid_text(&p.version, 128)
        || p.occurred_at_unix_ms < self.retention_cutoff()
        || p.occurred_at_unix_ms > now_ms()
        || p.message.len() > 4096
        || p.backtrace.len() > 48 * 1024
        || p.thread.len() > 128
        || p.location.file.as_ref().is_some_and(|s| s.len() > 512)
      {
        continue;
      }
      let result = self.save_event(
        db,
        ReportKind::RustPanic,
        name,
        p.session_id,
        &p.version,
        p.occurred_at_unix_ms,
        json!({"message":p.message,"location":p.location,"thread":p.thread,"backtrace":p.backtrace}),
      );
      match result {
        Ok(_) => {
          let _ = root.remove_file(name);
        }
        Err(ReportError::QuotaExceeded | ReportError::FileTooLarge) => continue,
        Err(e) => return Err(e),
      }
    }
    Ok(())
  }

  fn save_event(
    &self,
    db: &mut Connection,
    kind: ReportKind,
    key: &str,
    session: Option<SessionId>,
    version: &str,
    time: u64,
    value: Value,
  ) -> Result<ReportId, ReportError> {
    let (source_id, source) = match kind {
      ReportKind::Session => (SOURCES[2], ReportSource::Native),
      ReportKind::RustPanic => (SOURCES[0], ReportSource::Native),
      ReportKind::JavascriptError => (SOURCES[1], ReportSource::Cef),
      _ => return Err(ReportError::InvalidReport),
    };
    if let Some(id) = db
      .query_row(
        "SELECT id FROM reports WHERE source_id=? AND backend_id=?",
        params![source_id, key],
        |r| parse_id(r.get(0)?),
      )
      .optional()?
    {
      return Ok(id);
    }
    let body = serde_json::to_string(&value)?;
    let size = body.len() as u64;
    if size > self.config.limits.max_report_bytes.min(MAX_EVENT) {
      return Err(ReportError::FileTooLarge);
    }
    if !self.make_room(db, size)? {
      return Err(ReportError::QuotaExceeded);
    }
    let id = ReportId(Uuid::new_v4());
    let m = Manifest {
      backend_id: key.into(),
      retention_time: time,
      size_bytes: size,
      metadata: UploadMetadata {
        schema_version: 1,
        report_id: id,
        application_id: self.config.application_id.clone(),
        source_id: source_id.into(),
        source,
        kind,
        session_id: session,
        captured_at_unix_ms: Some(time),
        application_version: Some(version.into()),
        platform: Some(std::env::consts::OS.into()),
        architecture: Some(std::env::consts::ARCH.into()),
      },
    };
    let tx = db.transaction()?;
    record_manifest(&tx, &m, "ready", None)?;
    tx.execute("INSERT INTO event_bodies VALUES(?,?)", params![id.to_string(), body])?;
    tx.commit()?;
    Ok(id)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::test_data::{config, fatal};

  #[test]
  fn migration_keeps_old_dumps_and_only_matching_fatal_sessions_count() {
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path());
    cfg.sources[0].id = "native-host".into();
    let old = ReportStore::open(cfg.clone()).unwrap();
    fatal(&cfg, "report-before", Some(now_ms() - 1), true);
    old.collect().unwrap();
    let previous = old.list_reports(Default::default()).unwrap()[0].id;
    let db = old.connection().unwrap();
    db.execute_batch(
      "DROP TRIGGER expire_body; DROP TABLE event_bodies; DROP TABLE host_sessions; PRAGMA user_version=1",
    )
    .unwrap();
    drop(db);
    let store = ReportStore::open(cfg.clone()).unwrap();
    assert_eq!(store.status(previous).unwrap().kind, ReportKind::Fatal);
    let crashed = store
      .begin_session("2", Some(&cfg.sources[0].directory.join("report-matching")))
      .unwrap();
    let clean = store.begin_session("2", None).unwrap();
    store.end_session(clean, SessionEnd::Clean).unwrap();
    store.end_session(clean, SessionEnd::ReturnedError).unwrap();
    let _open = store.begin_session("2", None).unwrap();
    let _other = store.begin_session("1", None).unwrap();
    fatal(&cfg, "report-unrelated", Some(now_ms()), true);
    fatal(&cfg, "report-matching", Some(now_ms()), true);
    store.collect().unwrap();
    let reopened = ReportStore::open(cfg).unwrap();
    reopened.collect().unwrap();
    let counts = reopened.session_counts(0, i64::MAX as u64, Some("2")).unwrap();
    assert_eq!(
      (counts.starts, counts.confirmed_crashes, counts.clean, counts.unfinished),
      (3, 1, 1, 1)
    );
    assert_eq!(counts.confirmed_crash_rate(), Some(1.0 / 3.0));
    assert!(
      reopened
        .session_counts(0, 0, None)
        .unwrap()
        .confirmed_crash_rate()
        .is_none()
    );
    let db = reopened.connection().unwrap();
    let id: String = db
      .query_row(
        "SELECT json_extract(metadata,'$.session_id') FROM reports WHERE backend_id='report-matching'",
        [],
        |row| row.get(0),
      )
      .unwrap();
    assert_eq!(id, crashed.to_string());
  }

  #[test]
  fn panic_without_dump_is_imported_once_and_needs_receiver_opt_in() {
    let root = tempfile::tempdir().unwrap();
    let mut cfg = config(root.path());
    let store = ReportStore::open(cfg.clone()).unwrap();
    create_private_dir(&store.panic_directory()).unwrap();
    let path = store.panic_directory().join("panic-test.json");
    let raw = json!({"format":"lintel-rust-panic-v1","application_id":cfg.application_id,"version":"2.0","os":"macos","architecture":"aarch64",
      "occurred_at_unix_ms":now_ms(),"thread":"main","message":"caught","location":{"file":"lib.rs","line":11,"column":2},"backtrace":"sample frame","untrusted_extra":"do not send"});
    for _ in 0..2 {
      fs::write(&path, raw.to_string()).unwrap();
      store.collect().unwrap();
    }
    let reports = store.list_reports(Default::default()).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].kind, ReportKind::RustPanic);
    let id = reports[0].id;
    assert!(matches!(store.request_upload(id), Err(ReportError::Unsupported)));
    cfg.upload = cfg.upload.map(|t| t.with_structured_events());
    let store = ReportStore::open(cfg).unwrap();
    let policy = crate::UploadPolicy {
      mode: UploadMode::Automatic,
      include_existing: true,
      ..Default::default()
    };
    let state = store.set_upload_policy(policy.clone(), Duration::ZERO).unwrap();
    assert!(store.claim(state.version).unwrap().is_none());
    let state = store
      .set_upload_policy(
        crate::UploadPolicy {
          include_structured_events: true,
          ..policy
        },
        Duration::ZERO,
      )
      .unwrap();
    let item = store.claim(state.version).unwrap().unwrap();
    assert_eq!(item.id, id);
    store.complete(&item, UploadOutcome::Interrupted).unwrap();
    store.request_upload(id).unwrap();
    let item = store.claim(store.settings().unwrap().version).unwrap().unwrap();
    let body: Value = serde_json::from_str(item.event.as_deref().unwrap()).unwrap();
    assert_eq!(body["location"]["line"], 11);
    assert_eq!(body["backtrace"], "sample frame");
    assert!(body.get("untrusted_extra").is_none());
    assert_eq!(
      store
        .session_counts(0, i64::MAX as u64, None)
        .unwrap()
        .confirmed_crashes,
      0
    );
  }
}
