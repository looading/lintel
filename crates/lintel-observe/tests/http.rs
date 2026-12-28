#[path = "cases/acceptance.rs"]
mod acceptance;
#[path = "../src/fixture.rs"]
mod fixture;
#[path = "cases/native.rs"]
mod native;
use anyhow::{Context, Result, ensure};
use fixture::{SYMBOL, crash_wire, fixture};
use reqwest::{
  Client, Response,
  multipart::{Form, Part},
};
use serde_json::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{
  io::{BufRead, BufReader},
  path::Path,
  process::{Child, Command, Stdio},
  time::{Duration, Instant},
};
use tempfile::TempDir;
use uuid::Uuid;

const BIN: &str = env!("CARGO_BIN_EXE_lintel-observe");
const A: &str = "org.example.observe";
const ADMIN: &str = "admin-fixture-not-for-deployment";
const INGEST: &str = "ingest-fixture-not-for-deployment";
const ROUTE: &str = "project-fixture-not-for-deployment";
// 每个实例都会再启动原生解析子进程。限制并行实例，不限制单实例内的并发 HTTP 测试。
static SLOTS: (std::sync::Mutex<usize>, std::sync::Condvar) = (std::sync::Mutex::new(0), std::sync::Condvar::new());
struct Slot;
impl Slot {
  fn claim() -> Self {
    let n = SLOTS.0.lock().unwrap();
    let mut n = SLOTS.1.wait_while(n, |n| *n >= 2).unwrap();
    *n += 1;
    Self
  }
}
impl Drop for Slot {
  fn drop(&mut self) {
    *SLOTS.0.lock().unwrap() -= 1;
    SLOTS.1.notify_one();
  }
}
struct Server {
  _slot: Slot,
  child: Child,
  url: String,
  http: Client,
}
impl Drop for Server {
  fn drop(&mut self) {
    let _ = self.child.kill();
    let _ = self.child.wait();
  }
}
impl Server {
  fn start(dir: &Path, model: Option<&str>) -> Result<Self> {
    let slot = Slot::claim();
    let mut cmd = Command::new(BIN);
    cmd
      .env_clear()
      .env("OBS_HOST", "127.0.0.1")
      .env("OBS_PORT", "0")
      .env("OBS_DATA", dir)
      .env("OBS_ADMIN_TOKEN", ADMIN)
      .env("OBS_INGEST_TOKEN", INGEST)
      .env("OBS_MINIDUMP_KEYS", json!({A:ROUTE,"dev.electron.demo":"legacy-electron-route-000000001","dev.crashpad.demo":"legacy-crashpad-route-000000001"}).to_string())
      .env("OBS_BURST_COUNT", "2")
      .env("TMPDIR", dir);
    if let Some(url) = model {
      cmd
        .env("OPENAI_API_KEY", "fixture-only")
        .env("OPENAI_BASE_URL", url)
        .env("OPENAI_MODEL", "test-model");
    }
    let mut child = cmd.stdout(Stdio::piped()).spawn()?;
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut line)?;
    let url = line
      .trim()
      .strip_prefix("Serving on ")
      .context("服务未启动")?
      .to_string();
    Ok(Self {
      _slot: slot,
      child,
      url,
      http: Client::builder().no_proxy().timeout(Duration::from_secs(15)).build()?,
    })
  }
  async fn get(&self, path: &str) -> Result<V> {
    Ok(
      self
        .http
        .get(format!("{}{path}", self.url))
        .bearer_auth(ADMIN)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?,
    )
  }
  async fn post(&self, path: &str, v: &V) -> Result<V> {
    Ok(
      self
        .http
        .post(format!("{}{path}", self.url))
        .bearer_auth(ADMIN)
        .json(v)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?,
    )
  }
  async fn lintel(&self, m: &V, b: Vec<u8>) -> Result<Response> {
    Ok(
      self
        .http
        .post(format!("{}/v1/crashes", self.url))
        .bearer_auth(INGEST)
        .header("Idempotency-Key", key(m))
        .multipart(
          Form::new()
            .text("metadata", m.to_string())
            .part("dump", Part::bytes(b).file_name("report.dmp")),
        )
        .send()
        .await?,
    )
  }
  async fn event(&self, m: &V, e: V) -> Result<Response> {
    Ok(
      self
        .http
        .post(format!("{}/v1/crashes", self.url))
        .bearer_auth(INGEST)
        .header("Idempotency-Key", key(m))
        .json(&json!({"schema_version":1,"metadata":m,"event":e}))
        .send()
        .await?,
    )
  }
  async fn electron(&self, role: &str, b: &[u8], gzip: bool, route: &str) -> Result<Response> {
    let (ct, body) = crash_wire(
      &[
        ("prod", "Electron"),
        ("_version", "1.4.2"),
        ("ver", "39.2.0"),
        ("ptype", role),
        ("guid", "one-install"),
        ("platform", "win32"),
      ],
      b,
      gzip,
    )?;
    let mut req = self
      .http
      .post(format!("{}/v1/minidumps/{route}", self.url))
      .header("Content-Type", ct);
    if gzip {
      req = req.header("Content-Encoding", "gzip");
    }
    Ok(req.body(body).send().await?)
  }
  async fn upload(&self, sym: &str) -> Result<Response> {
    Ok(
      self
        .http
        .post(format!("{}/api/symbols", self.url))
        .bearer_auth(ADMIN)
        .multipart(
          Form::new()
            .text("application_id", A)
            .part("file", Part::bytes(sym.as_bytes().to_vec()).file_name("orbit.sym")),
        )
        .send()
        .await?,
    )
  }
  async fn done(&self, r: &str) -> Result<V> {
    let start = Instant::now();
    loop {
      let v = self.get(&format!("/api/reports/{r}")).await?;
      if v["status"] == "done" {
        return Ok(v);
      }
      ensure!(
        v["status"] != "failed" && start.elapsed() < Duration::from_secs(20),
        "解析失败或超时：{}",
        v["error"]
      );
      tokio::time::sleep(Duration::from_millis(100)).await;
    }
  }
}
fn key(m: &V) -> String {
  hex::encode(Sha256::digest(format!(
    "{}\0{}",
    m["application_id"].as_str().unwrap(),
    m["report_id"].as_str().unwrap()
  )))
}
fn meta(kind: &str) -> V {
  json!({"schema_version":1,"application_id":A,"report_id":Uuid::new_v4().to_string(),"kind":kind,"source":{"backend":"native"},"source_id":"native-host","application_version":"1.4.2"})
}
fn sample(base: u32) -> Vec<u8> {
  fixture(chrono::Utc::now().timestamp() as u32, base, false)
}

#[tokio::test]
async fn durable_upload_and_retention() -> Result<()> {
  let d = TempDir::new()?;
  let s = Server::start(d.path(), None)?;
  let m = meta("fatal");
  let b = sample(0x400000);
  let (a, c) = tokio::join!(s.lintel(&m, b.clone()), s.lintel(&m, b.clone()));
  let (a, c) = (a?, c?);
  let mut statuses = [a.status().as_u16(), c.status().as_u16()];
  statuses.sort();
  assert_eq!(statuses, [200, 201]);
  let a = a.json::<V>().await?;
  assert_eq!(a, c.json::<V>().await?);
  assert_eq!(a["report_id"], m["report_id"]);
  let receipt = a["receipt_id"].as_str().unwrap();
  s.done(receipt).await?;
  let mut changed = m.clone();
  changed["application_version"] = json!("2");
  assert_eq!(s.lintel(&changed, b.clone()).await?.status(), 409);
  assert_eq!(s.lintel(&m, vec![1]).await?.status(), 409);
  drop(s);
  let c = rusqlite::Connection::open(d.path().join("observe.db"))?;
  c.execute("UPDATE reports SET received=1", [])?;
  drop(c);
  for flag in [false, true] {
    let mut cmd = Command::new(BIN);
    cmd
      .env_clear()
      .env("OBS_DATA", d.path())
      .args(["prune", "--keep-days", "30"]);
    if flag {
      cmd.arg("--apply");
    }
    let out = cmd.output()?;
    assert!(out.status.success());
    let v: V = serde_json::from_slice(&out.stdout)?;
    assert_eq!(v["blobs"], 1);
  }
  let s = Server::start(d.path(), None)?;
  assert_eq!(a, s.lintel(&m, b).await?.json::<V>().await?);
  assert_eq!(
    s.http
      .post(format!("{}/api/reports/{receipt}/retry", s.url))
      .bearer_auth(ADMIN)
      .send()
      .await?
      .status(),
    410
  );
  assert_eq!(s.get("/api/overview").await?["totals"]["total"], 1);
  Ok(())
}
#[tokio::test]
async fn electron_symbols_grouping_and_search() -> Result<()> {
  let d = TempDir::new()?;
  let s = Server::start(d.path(), None)?;
  let b = sample(0x400000);
  let a = s.electron("renderer", &b, true, ROUTE).await?;
  assert_eq!(a.status(), 200);
  assert!(a.headers()["content-type"].to_str()?.starts_with("text/plain"));
  let r = a.text().await?;
  assert_eq!(r.len(), 16);
  assert!(r.bytes().all(|b| b.is_ascii_hexdigit()));
  assert_eq!(s.electron("renderer", &b, false, ROUTE).await?.text().await?, r);
  let before = s.done(&r).await?;
  assert!(before["stack"]["threads"][0]["frames"][0]["function"].is_null());
  let m = s
    .electron("browser", &sample(0x600000), true, ROUTE)
    .await?
    .text()
    .await?;
  assert_ne!(m, r);
  assert_eq!(s.upload(SYMBOL).await?.status(), 201);
  assert_eq!(s.upload(SYMBOL).await?.json::<V>().await?["duplicate"], true);
  assert_eq!(s.upload(&SYMBOL.replace("present", "other")).await?.status(), 409);
  let report = s.done(&r).await?;
  s.done(&m).await?;
  assert_ne!(before["fp"], report["fp"]);
  assert_eq!(report["stack"]["threads"][0]["frames"][0]["line"], 84);
  let fp = report["fp"].as_str().unwrap();
  let answer = s.post(&format!("/api/ai/groups/{fp}"), &json!({})).await?;
  assert_eq!(answer["mode"], "rules");
  assert!(answer["text"].as_str().unwrap().contains("compositor.rs:84"));
  assert_eq!(answer["evidence"]["suggested_owner"], "Electron 渲染进程维护者");
  let q = s
    .post(
      "/api/ai/query",
      &json!({"question":"Electron 39.2.0 应用版本1.4.2 的渲染进程"}),
    )
    .await?;
  assert_eq!(q["evidence"]["reports"], 1);
  let ov = s.get("/api/overview").await?;
  assert_eq!(ov["totals"]["issues"], 2);
  assert!(ov["totals"]["rate"].is_null());
  let page = s
    .http
    .get(format!("{}/?view=report&id={r}", s.url))
    .basic_auth("observe", Some(ADMIN))
    .send()
    .await?
    .error_for_status()?
    .text()
    .await?;
  assert!(page.contains("orbit::compositor::present") && !page.contains("<script"));
  Ok(())
}
#[tokio::test]
async fn events_and_late_session_start() -> Result<()> {
  let d = TempDir::new()?;
  let s = Server::start(d.path(), None)?;
  let sid = Uuid::new_v4().to_string();
  let mut m = meta("fatal");
  m["session_id"] = json!(sid);
  let b = sample(0x400000);
  assert_eq!(s.lintel(&m, b.clone()).await?.status(), 201);
  let mut session = meta("session");
  session["session_id"] = json!(sid);
  let start = chrono::Utc::now().timestamp_millis();
  for phase in ["started", "clean"] {
    session["report_id"] = json!(Uuid::new_v4().to_string());
    let ev = json!({"phase":phase,"started_at_unix_ms":start});
    let first = s.event(&session, ev.clone()).await?;
    assert_eq!(first.status(), 201);
    assert_eq!(
      first.json::<V>().await?,
      s.event(&session, ev).await?.json::<V>().await?
    );
  }
  let totals = s.get("/api/overview").await?["totals"].clone();
  assert_eq!(totals["sessions"], 1);
  assert_eq!(totals["crashed_sessions"], 1);
  for kind in ["rust_panic", "javascript_error"] {
    let mut e = meta(kind);
    let body = json!({"message":"example"});
    let receipt = s.event(&e, body.clone()).await?.json::<V>().await?;
    assert_eq!(
      s.get(&format!("/api/reports/{}", receipt["receipt_id"].as_str().unwrap()))
        .await?["event"],
      body
    );
    assert_eq!(s.event(&e, json!({"message":"changed"})).await?.status(), 409);
    e["kind"] = json!("fatal");
    assert_eq!(s.lintel(&e, b.clone()).await?.status(), 409);
  }
  s.post(
    "/api/sessions",
    &json!({"application_id":A,"day":chrono::Utc::now().date_naive().to_string(),"sessions":100,"crashed_sessions":2}),
  )
  .await?;
  let t = s.get("/api/overview").await?["totals"].clone();
  assert_eq!(t["sessions"], 100);
  assert_eq!(t["rate"], 2.);
  Ok(())
}
#[tokio::test]
async fn boundaries_and_failures() -> Result<()> {
  let d = TempDir::new()?;
  let s = Server::start(d.path(), None)?;
  let b = sample(0x400000);
  assert_eq!(s.electron("renderer", &b, true, A).await?.status(), 404);
  assert_eq!(
    s.http
      .get(format!("{}/api/overview", s.url))
      .bearer_auth(INGEST)
      .send()
      .await?
      .status(),
    401
  );
  assert_eq!(
    s.http
      .post(format!("{}/console/query", s.url))
      .basic_auth("observe", Some(ADMIN))
      .header("origin", "https://other.invalid")
      .send()
      .await?
      .status(),
    403
  );
  assert_eq!(
    s.http
      .post(format!("{}/v1/minidumps/{ROUTE}", s.url))
      .header("Content-Type", "multipart/form-data; boundary=x")
      .header("Content-Encoding", "gzip")
      .body("bad")
      .send()
      .await?
      .status(),
    400
  );
  let mut invalid = vec![0; 32];
  invalid[..6].copy_from_slice(b"MDMP\x93\xa7");
  let rec = s.lintel(&meta("fatal"), invalid).await?.json::<V>().await?;
  let r = rec["receipt_id"].as_str().unwrap();
  for _ in 0..50 {
    if s.get(&format!("/api/reports/{r}")).await?["status"] == "failed" {
      assert_eq!(
        s.post(&format!("/api/reports/{r}/retry"), &json!({})).await?["queued"],
        true
      );
      return Ok(());
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
  }
  anyhow::bail!("未记录解析失败")
}
#[tokio::test]
async fn model_contract_then_fallback() -> Result<()> {
  use axum::{Json, Router, http::HeaderMap, routing::post};
  let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
  let base = format!("http://{}/v1", listener.local_addr()?);
  let fake = tokio::spawn(async move {
    axum::serve(
      listener,
      Router::new().route(
        "/v1/chat/completions",
        post(|h: HeaderMap, Json(v): Json<V>| async move {
          assert_eq!(h["authorization"], "Bearer fixture-only");
          assert_eq!(v["model"], "test-model");
          Json(json!({"choices":[{"message":{"content":"测试摘要"}}]}))
        }),
      ),
    )
    .await
    .unwrap();
  });
  let d = TempDir::new()?;
  let s = Server::start(d.path(), Some(&base))?;
  let q = json!({"question":"今天有哪些崩溃"});
  let r = s.post("/api/ai/query", &q).await?;
  assert_eq!(r["text"], "测试摘要");
  assert_eq!(r["mode"], "llm");
  fake.abort();
  let _ = fake.await;
  assert_eq!(s.post("/api/ai/query", &q).await?["mode"], "rules");
  Ok(())
}
