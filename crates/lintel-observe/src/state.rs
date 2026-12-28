use anyhow::{Context, Result, ensure};
use axum::{
  Json,
  http::StatusCode,
  response::{IntoResponse, Response},
};
use rusqlite::{Connection, Params, types::ValueRef};
use serde_json::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{
  collections::{HashMap, HashSet},
  env, fs,
  path::{Path, PathBuf},
  sync::Arc,
  time::Duration,
};
use tokio::sync::Semaphore;

pub const MIB: usize = 1024 * 1024;
pub const DUMP: usize = 64 * MIB;
pub const SYMBOL: usize = 256 * MIB;
pub const UNKNOWN: &str = "未知";
pub fn now() -> i64 {
  chrono::Utc::now().timestamp_millis()
}
pub fn hash(input: impl AsRef<[u8]>) -> String {
  hex::encode(Sha256::digest(input))
}
pub fn var(k: &str, default: &str) -> String {
  env::var(k).unwrap_or_else(|_| default.into())
}
pub fn project(s: &str) -> bool {
  !s.is_empty()
    && s.len() <= 128
    && s.as_bytes()[0].is_ascii_alphanumeric()
    && s.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
pub fn same(x: &str, y: &str) -> bool {
  use subtle::ConstantTimeEq;
  bool::from(x.as_bytes().ct_eq(y.as_bytes()))
}
pub struct Config {
  pub data: PathBuf,
  pub host: String,
  pub port: u16,
  pub admin: String,
  pub ingest: String,
  pub keys: HashMap<String, String>,
  pub burst: i64,
  pub rate: f64,
  pub minimum: i64,
}
impl Config {
  pub fn load() -> Result<Self> {
    let raw = var("OBS_MINIDUMP_KEYS", "");
    let keys: HashMap<String, String> = if raw.is_empty() {
      HashMap::new()
    } else {
      serde_json::from_str(&raw).context("OBS_MINIDUMP_KEYS 必须是 JSON 映射")?
    };
    let cfg = Self {
      data: std::path::absolute(var("OBS_DATA", "var"))?,
      host: var("OBS_HOST", "127.0.0.1"),
      port: var("OBS_PORT", "8787").parse()?,
      admin: var("OBS_ADMIN_TOKEN", ""),
      ingest: var("OBS_INGEST_TOKEN", ""),
      keys,
      burst: var("OBS_BURST_COUNT", "5").parse()?,
      rate: var("OBS_SESSION_RATE_PCT", "2").parse()?,
      minimum: var("OBS_MIN_SESSIONS", "100").parse()?,
    };
    ensure!(
      cfg.burst > 0 && cfg.minimum > 0 && cfg.rate > 0. && cfg.rate <= 100.,
      "告警阈值无效"
    );
    if !matches!(cfg.host.as_str(), "127.0.0.1" | "::1" | "localhost")
      || !cfg.admin.is_empty()
      || !cfg.ingest.is_empty()
    {
      ensure!(
        cfg.admin.len() >= 24 && cfg.ingest.len() >= 24 && cfg.admin != cfg.ingest,
        "需要两个不同的上传与管理令牌，各至少 24 字符"
      );
    }
    let mut seen = HashSet::new();
    for (app, key) in &cfg.keys {
      ensure!(
        project(app)
          && (24..=128).contains(&key.len())
          && key.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
          && key != &cfg.admin
          && key != &cfg.ingest
          && seen.insert(key),
        "无效或重复的应用路由"
      );
    }
    Ok(cfg)
  }
}
pub struct Inner {
  pub cfg: Config,
  pub uploads: Semaphore,
  pub symbols: Semaphore,
  pub client: reqwest::Client,
}
pub type App = Arc<Inner>;
pub fn state(cfg: Config) -> Result<App> {
  Ok(Arc::new(Inner {
    cfg,
    uploads: Semaphore::new(2),
    symbols: Semaphore::new(1),
    client: reqwest::Client::builder()
      .redirect(reqwest::redirect::Policy::none())
      .timeout(Duration::from_secs(12))
      .build()?,
  }))
}
pub fn lock(dir: &Path) -> Result<fs::File> {
  fs::create_dir_all(dir)?;
  let f = fs::OpenOptions::new()
    .create(true)
    .read(true)
    .write(true)
    .truncate(false)
    .open(dir.join("service.lock"))?;
  fs2::FileExt::try_lock_exclusive(&f).context("此数据目录已由服务或维护命令使用")?;
  Ok(f)
}
pub fn open(dir: &Path) -> rusqlite::Result<Connection> {
  let c = Connection::open(dir.join("observe.db"))?;
  c.busy_timeout(Duration::from_secs(6))?;
  c.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
  Ok(c)
}
pub fn init(dir: &Path) -> Result<()> {
  for d in ["tmp", "symbols"] {
    fs::create_dir_all(dir.join(d))?;
  }
  open(dir)?.execute_batch(include_str!("schema.sql"))?;
  Ok(())
}
#[derive(Debug)]
pub struct Error(pub StatusCode, pub String);
pub type Api<T> = std::result::Result<T, Error>;
pub fn err(code: u16, msg: &str) -> Error {
  Error(StatusCode::from_u16(code).unwrap(), msg.into())
}
impl From<rusqlite::Error> for Error {
  fn from(e: rusqlite::Error) -> Self {
    eprintln!("数据库错误：{e}");
    err(503, "存储暂时不可用")
  }
}
impl From<std::io::Error> for Error {
  fn from(e: std::io::Error) -> Self {
    eprintln!("文件操作失败：{}", e.kind());
    err(503, "本地存储暂时不可用")
  }
}
impl IntoResponse for Error {
  fn into_response(self) -> Response {
    let mut r = (self.0, Json(json!({"error":self.1}))).into_response();
    if matches!(self.0.as_u16(), 429 | 503) {
      r.headers_mut().insert("retry-after", "5".parse().unwrap());
    }
    r
  }
}
pub fn text<'a>(v: &'a V, max: usize) -> Api<&'a str> {
  v.as_str()
    .filter(|s| !s.trim().is_empty() && s.len() <= max && !s.chars().any(char::is_control))
    .ok_or_else(|| err(400, "字符串缺失或无效"))
}
pub async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Api<T> + Send + 'static) -> Api<T> {
  tokio::task::spawn_blocking(f)
    .await
    .map_err(|_| err(500, "后台任务异常"))?
}
pub async fn db<T: Send + 'static>(s: &App, f: impl FnOnce(&mut Connection) -> Api<T> + Send + 'static) -> Api<T> {
  let p = s.cfg.data.clone();
  blocking(move || f(&mut open(&p)?)).await
}
pub fn rows(c: &Connection, sql: &str, args: impl Params) -> Api<Vec<V>> {
  let mut stmt = c.prepare(sql)?;
  let cols = stmt.column_names().map(str::to_owned).collect::<Vec<_>>();
  let rs = stmt.query_map(args, |r| {
    let mut m = serde_json::Map::new();
    for (i, k) in cols.iter().enumerate() {
      let v = match r.get_ref(i)? {
        ValueRef::Null => V::Null,
        ValueRef::Integer(n) => json!(n),
        ValueRef::Real(n) => json!(n),
        ValueRef::Text(s) => json!(String::from_utf8_lossy(s)),
        ValueRef::Blob(_) => V::Null,
      };
      m.insert(k.clone(), v);
    }
    Ok(V::Object(m))
  })?;
  Ok(rs.collect::<rusqlite::Result<_>>()?)
}
pub fn first(c: &Connection, sql: &str, args: impl Params) -> Api<V> {
  rows(c, sql, args)?
    .into_iter()
    .next()
    .ok_or_else(|| err(404, "记录不存在"))
}
pub fn decoded(v: &V) -> V {
  v.as_str().and_then(|x| serde_json::from_str(x).ok()).unwrap_or(V::Null)
}
pub const HAS: &str = "EXISTS(SELECT 1 FROM blobs WHERE sha=reports.dump_sha AND length(data)>0)";
pub trait Exists {
  fn exists(&self, sql: &str, args: impl Params) -> rusqlite::Result<bool>;
}
impl Exists for Connection {
  fn exists(&self, sql: &str, args: impl Params) -> rusqlite::Result<bool> {
    self.prepare(sql)?.exists(args)
  }
}
pub fn requeue(c: &Connection, col: &str, value: &str) -> Api<usize> {
  debug_assert!(matches!(col, "app" | "receipt"));
  Ok(c.execute(
    &format!("UPDATE reports SET status='queued',generation=generation+1,error=NULL WHERE {col}=? AND {HAS}"),
    [value],
  )?)
}
