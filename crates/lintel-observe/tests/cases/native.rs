use super::*;
use std::fs;

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "需要 OBS_MACOS_PROBE 和 OBS_MACOS_DWARF 指向同一构建"]
async fn real_macos_snapshot() -> Result<()> {
  let d = TempDir::new()?;
  let s = Server::start(&d.path().join("store"), None)?;
  let bin = std::env::var("OBS_MACOS_PROBE")?;
  let dsym = std::env::var("OBS_MACOS_DWARF")?;
  let dump = d.path().join("self.dmp");
  ensure!(Command::new(bin).arg(&dump).env_clear().status()?.success(), "采集失败");
  s.http
    .post(format!("{}/api/symbols", s.url))
    .bearer_auth(ADMIN)
    .multipart(
      Form::new()
        .text("application_id", A)
        .part("file", Part::bytes(fs::read(dsym)?).file_name("probe")),
    )
    .send()
    .await?
    .error_for_status()?;
  let r = s
    .lintel(&meta("manual_snapshot"), fs::read(dump)?)
    .await?
    .error_for_status()?
    .json::<V>()
    .await?;
  let result = s.done(r["receipt_id"].as_str().unwrap()).await?;
  let f = result["stack"]["threads"]
    .as_array()
    .unwrap()
    .iter()
    .flat_map(|t| t["frames"].as_array().unwrap().iter())
    .find(|f| {
      f["function"]
        .as_str()
        .is_some_and(|name| name.contains("capture_own_snapshot"))
        && f["file"] == "main.rs"
        && f["line"].as_u64().unwrap_or(0) > 0
    })
    .context("没有还原到真实源码")?;
  println!("{}:{} {}", f["file"], f["line"], f["function"]);
  Ok(())
}

#[tokio::test]
#[ignore = "需要独立 Electron 可执行文件 OBS_ELECTRON_BIN"]
async fn real_electron() -> Result<()> {
  let dir = TempDir::new()?;
  let root = dir.path();
  let role = std::env::var("OBS_PROBE_ROLE").unwrap_or("renderer".into());
  ensure!(matches!(role.as_str(), "renderer" | "browser"));
  let replay = std::env::var("OBS_ELECTRON_REPLAY").as_deref() == Ok("1");
  let s = Server::start(&root.join("store"), None)?;
  for p in ["profile", "dumps"] {
    fs::create_dir(root.join(p))?;
  }
  let mut cmd = Command::new(std::env::var("OBS_ELECTRON_BIN")?);
  cmd.env_clear();
  for k in [
    "PATH",
    "HOME",
    "TMPDIR",
    "DISPLAY",
    "XDG_RUNTIME_DIR",
    "WAYLAND_DISPLAY",
    "LANG",
  ] {
    if let Some(v) = std::env::var_os(k) {
      cmd.env(k, v);
    }
  }
  let url = format!("{}/v1/minidumps/{ROUTE}", s.url);
  cmd
    .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/electron"))
    .env("OBS_PROBE_DIR", root)
    .env("OBS_PROBE_URL", &url)
    .env("OBS_PROBE_ROLE", &role)
    .env("OBS_PROBE_REPLAY", if replay { "1" } else { "0" })
    .stdout(Stdio::null())
    .stderr(Stdio::null());
  struct Probe(Child);
  impl Drop for Probe {
    fn drop(&mut self) {
      let _ = self.0.kill();
      let _ = self.0.wait();
    }
  }
  let _probe = Probe(cmd.spawn()?);
  let start = Instant::now();
  let receipt = loop {
    ensure!(
      start.elapsed() < Duration::from_secs(70),
      "未收到真实报告，原生发送器可能被系统或网络限制"
    );
    if replay {
      let mut file = None;
      for dir in ["pending", "completed", "reports"] {
        if let Ok(it) = fs::read_dir(root.join("dumps").join(dir)) {
          file = it
            .flatten()
            .map(|f| f.path())
            .find(|p| p.extension().is_some_and(|x| x == "dmp"));
          if file.is_some() {
            break;
          }
        }
      }
      if let Some(file) = file {
        let fields: V = serde_json::from_slice(&fs::read(root.join("fields.json"))?)?;
        let items = fields
          .as_object()
          .unwrap()
          .iter()
          .map(|(k, v)| (k.as_str(), v.as_str().unwrap()))
          .collect::<Vec<_>>();
        let (ct, b) = crash_wire(&items, &fs::read(file)?, true)?;
        break s
          .http
          .post(&url)
          .header("Content-Type", ct)
          .header("Content-Encoding", "gzip")
          .body(b)
          .send()
          .await?
          .error_for_status()?
          .text()
          .await?;
      }
    } else if let Some(id) = s.get("/api/overview").await?["recent"][0]["receipt"].as_str() {
      break id.to_string();
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
  };
  assert_eq!(receipt.len(), 16);
  let result = s.done(&receipt).await?;
  assert_eq!(result["metadata"]["source"]["process_type"], role);
  assert_eq!(result["metadata"]["application_version"], "1.4.2");
  assert!(result["stack"]["thread_count"].as_i64().unwrap() > 0);
  let analysis = s
    .post(
      &format!("/api/ai/groups/{}", result["fp"].as_str().unwrap()),
      &json!({}),
    )
    .await?;
  println!(
    "{}: {} / {}，{} 线程，{}",
    if replay { "gzip 回放" } else { "原生直传" },
    result["metadata"]["source"]["runtime_version"],
    role,
    result["stack"]["thread_count"],
    analysis["evidence"]["suggested_owner"]
  );
  Ok(())
}
