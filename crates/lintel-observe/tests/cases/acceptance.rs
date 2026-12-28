use super::*;
use rusqlite::Connection;
use std::fs;

#[tokio::test]
async fn alert_transitions_and_idempotent_sessions() -> Result<()> {
  let d = TempDir::new()?;
  let s = Server::start(d.path(), None)?;
  let day = chrono::Utc::now().date_naive().to_string();
  for _ in 0..2 {
    s.lintel(&meta("fatal"), sample(0x400000)).await?.error_for_status()?;
    s.post(
      "/api/sessions",
      &json!({"application_id":A,"day":day,"sessions":100,"crashed_sessions":3}),
    )
    .await?;
  }
  drop(s);
  let s = Server::start(d.path(), None)?;
  let mut alerts = V::Null;
  for _ in 0..20 {
    alerts = s.get("/api/alerts").await?;
    if alerts.as_array().unwrap().len() == 2 {
      break;
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
  }
  assert_eq!(alerts.as_array().unwrap().len(), 2);
  assert_eq!(s.get("/api/overview").await?["totals"]["sessions"], 100);
  s.post(
    "/api/sessions",
    &json!({"application_id":A,"day":day,"sessions":100,"crashed_sessions":0}),
  )
  .await?;
  drop(s);
  Connection::open(d.path().join("observe.db"))?.execute("UPDATE reports SET at=1", [])?;
  let s = Server::start(d.path(), None)?;
  for _ in 0..20 {
    if s.get("/api/alerts").await?.as_array().unwrap().is_empty() {
      break;
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
  }
  let events = s.get("/api/alerts?state=all").await?;
  assert_eq!(events.as_array().unwrap().len(), 2);
  assert!(events.as_array().unwrap().iter().all(|v| v["closed"].is_number()));
  Ok(())
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn actual_dsym_pdb_elf_to_source_line() -> Result<()> {
  use std::io::Write;
  let d = TempDir::new()?;
  let data = d.path().join("data");
  let s = Server::start(&data, None)?;
  fs::write(
    d.path().join("probe.c"),
    "__attribute__((noinline)) int report_frame(int x){return x+9;}\nint main(void){return report_frame(2);}\n",
  )?;
  let checked = |cmd: &str, args: &[&str]| -> Result<()> {
    let out = Command::new(cmd).args(args).current_dir(d.path()).output()?;
    ensure!(out.status.success(), "{cmd}: {}", String::from_utf8_lossy(&out.stderr));
    Ok(())
  };
  checked("clang", &["-g", "-O0", "-c", "probe.c", "-o", "mac.o"])?;
  checked("clang", &["mac.o", "-o", "probe"])?;
  checked("dsymutil", &["probe", "-o", "probe.dSYM"])?;
  let dwarf = "probe.dSYM/Contents/Resources/DWARF/probe";
  let mut zip = zip::ZipWriter::new(fs::File::create(d.path().join("probe.zip"))?);
  zip.start_file(dwarf, zip::write::SimpleFileOptions::default())?;
  zip.write_all(&fs::read(d.path().join(dwarf))?)?;
  zip.finish()?;
  let sysroot = Command::new("rustc").args(["--print", "target-libdir"]).output()?;
  ensure!(sysroot.status.success());
  let p = std::path::PathBuf::from(std::str::from_utf8(&sysroot.stdout)?.trim());
  let ll = p.parent().unwrap().join("bin/rust-lld");
  let lld = ll.to_str().unwrap();
  checked(
    "clang",
    &[
      "-target",
      "i686-pc-windows-msvc",
      "-g",
      "-gcodeview",
      "-O0",
      "-c",
      "probe.c",
      "-o",
      "probe.obj",
    ],
  )?;
  checked(
    lld,
    &[
      "-flavor",
      "link",
      "/debug:full",
      "/nodefaultlib",
      "/entry:main",
      "/subsystem:console",
      "/out:probe.exe",
      "probe.obj",
    ],
  )?;
  checked(
    "clang",
    &[
      "-target",
      "i686-unknown-linux-gnu",
      "-gdwarf-4",
      "-g",
      "-O0",
      "-c",
      "probe.c",
      "-o",
      "elf.o",
    ],
  )?;
  checked(
    lld,
    &[
      "-flavor",
      "gnu",
      "-m",
      "elf_i386",
      "--build-id",
      "-e",
      "main",
      "elf.o",
      "-o",
      "probe.debug",
    ],
  )?;
  for (file, format) in [("probe.zip", "macho"), ("probe.pdb", "pdb"), ("probe.debug", "elf")] {
    let obj = s
      .http
      .post(format!("{}/api/symbols", s.url))
      .bearer_auth(ADMIN)
      .multipart(
        Form::new()
          .text("application_id", A)
          .part("file", Part::bytes(fs::read(d.path().join(file))?).file_name(file)),
      )
      .send()
      .await?
      .error_for_status()?
      .json::<V>()
      .await?["objects"][0]
      .clone();
    assert_eq!(obj["format"], format);
    let id = obj["debug_id"].as_str().unwrap();
    let bundle: String = Connection::open(data.join("observe.db"))?.query_row(
      "SELECT bundle FROM symbols WHERE debug_id=?",
      [id],
      |r| r.get(0),
    )?;
    let sym = fs::read_to_string(data.join("symbols").join(bundle).join(format!("{id}.sym")))?;
    let line = sym
      .lines()
      .find(|l| l.starts_with("FUNC ") && l.contains("report_frame"))
      .context("缺少函数记录")?;
    let offset = u32::from_str_radix(line.split_whitespace().nth(1).unwrap(), 16)?;
    let dump = fixture::fixture_at(
      chrono::Utc::now().timestamp() as u32,
      0x400000,
      false,
      offset,
      Uuid::parse_str(&id[..32])?,
      u32::from_str_radix(&id[32..], 16)?,
    );
    let receipt = s
      .lintel(&meta("fatal"), dump)
      .await?
      .error_for_status()?
      .json::<V>()
      .await?;
    let report = s.done(receipt["receipt_id"].as_str().unwrap()).await?;
    let f = &report["stack"]["threads"][0]["frames"][0];
    assert!(f["function"].as_str().unwrap().contains("report_frame"));
    assert_eq!(f["file"], "probe.c");
    assert_eq!(f["line"], 1);
  }
  Ok(())
}

#[tokio::test]
#[ignore = "切换前对旧部署的只读演示数据副本执行；需要 OBS_V1_FIXTURE"]
async fn replay_previous_deployment() -> Result<()> {
  use rusqlite::OpenFlags;
  let source = std::path::PathBuf::from(std::env::var("OBS_V1_FIXTURE")?);
  let old = Connection::open_with_flags(source.join("observe.db"), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
  let d = TempDir::new()?;
  old.execute("VACUUM INTO ?", [d.path().join("observe.db").to_str().unwrap()])?;
  fn copy(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
      let e = e?;
      let t = dst.join(e.file_name());
      if e.file_type()?.is_dir() {
        copy(&e.path(), &t)?;
      } else if e.file_type()?.is_file() {
        fs::copy(e.path(), t)?;
      }
    }
    Ok(())
  }
  copy(&source.join("symbols"), &d.path().join("symbols"))?;
  let s = Server::start(d.path(), None)?;
  let mut stmt=old.prepare("SELECT r.receipt,r.meta,r.meta_sha,r.fp,b.data FROM reports r JOIN blobs b ON b.sha=r.dump_sha WHERE status='done' AND length(b.data)>0")?;
  let mut rs = stmt.query([])?;
  let mut seen = 0;
  while let Some(row) = rs.next()? {
    let (receipt, raw, digest, fp, dump): (String, String, String, String, Vec<u8>) =
      (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?);
    let m: V = serde_json::from_str(&raw)?;
    let backend = m["source"]["backend"].as_str().unwrap();
    if matches!(backend, "electron" | "crashpad") {
      let route = if backend == "electron" {
        "legacy-electron-route-000000001"
      } else {
        "legacy-crashpad-route-000000001"
      };
      let response = s.electron("renderer", &dump, false, route).await?;
      assert_eq!(response.status(), 200);
      assert_eq!(response.text().await?, receipt);
    } else {
      ensure!(
        hex::encode(Sha256::digest(&raw)) == digest,
        "此验收要求演示样本保留可重放的原始 metadata"
      );
      let r = s.lintel(&m, dump).await?;
      assert_eq!(r.status(), 200);
      assert_eq!(r.json::<V>().await?["receipt_id"], receipt);
    }
    s.post(&format!("/api/reports/{receipt}/retry"), &json!({})).await?;
    let r = s.done(&receipt).await?;
    assert_eq!(r["fp"], fp);
    seen += 1;
  }
  let n: i64 = old.query_row("SELECT count(*) FROM reports", [], |r| r.get(0))?;
  let after: i64 =
    Connection::open(d.path().join("observe.db"))?.query_row("SELECT count(*) FROM reports", [], |r| r.get(0))?;
  assert_eq!(n, after);
  ensure!(seen > 0);
  println!("重放并重算 {seen} 份历史报告；回执、指纹与总数一致。");
  Ok(())
}
