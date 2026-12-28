use crate::{ingest, state::*};
use axum::{Json, extract::Request};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde_json::{Value as V, json};
use std::{
  collections::HashMap,
  fs,
  io::{Read, Write},
  path::{Path, PathBuf},
  process::Stdio,
  time::Duration,
};
use tempfile::{NamedTempFile, TempDir};
use uuid::Uuid;

// 使用私有普通文件传递清单及结果。子进程完成由进程状态判定，不等待继承的管道关闭。
async fn child(s: &App, mode: &str, path: &Path, out: Option<&Path>, manifest: V) -> Api<V> {
  use std::{
    io::{Seek, SeekFrom},
    process::Command,
    time::Instant,
  };
  let dir = s.cfg.data.join("tmp");
  let mode = mode.to_owned();
  let path = path.to_owned();
  let out = out.map(Path::to_path_buf);
  blocking(move || {
    let mut input = tempfile::tempfile_in(&dir)?;
    serde_json::to_writer(&mut input, &manifest).map_err(|_| err(500, "无法写入符号清单"))?;
    input.seek(SeekFrom::Start(0))?;
    let mut output = tempfile::tempfile_in(&dir)?;
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg(mode).arg(path);
    if let Some(p) = out {
      cmd.arg(p);
    }
    let mut child = cmd
      .current_dir(dir)
      .env_clear()
      .env("LANG", "C")
      .stdin(input)
      .stdout(output.try_clone()?)
      .stderr(Stdio::null())
      .spawn()?;
    let start = Instant::now();
    let status = loop {
      match child.try_wait() {
        Ok(Some(st)) => break st,
        Ok(None) if start.elapsed() < Duration::from_secs(100) => std::thread::sleep(Duration::from_millis(20)),
        _ => {
          let _ = child.kill();
          let _ = child.wait();
          return Err(err(422, "解析失败或超时"));
        }
      }
    };
    if !status.success() {
      return Err(err(422, "原生解析器无法解析文件，请核对格式和构建符号"));
    }
    if output.metadata()?.len() > 32 * MIB as u64 {
      return Err(err(422, "解析结果过大"));
    }
    output.seek(SeekFrom::Start(0))?;
    serde_json::from_reader(output).map_err(|_| err(422, "无效解析结果"))
  })
  .await
}
fn signature(row: &V, stack: &V) -> (String, String, String) {
  let threads = stack["threads"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let t = threads
    .iter()
    .find(|x| x["index"] == stack["crash_thread"])
    .or_else(|| {
      if row["kind"] == "manual_snapshot" {
        threads.first()
      } else {
        None
      }
    });
  let mut keys = Vec::new();
  if let Some(frames) = t.and_then(|t| t["frames"].as_array()) {
    for f in frames {
      if let Some(name) = f["function"].as_str() {
        let clean = name
          .rsplit_once("::h")
          .filter(|(_, h)| h.len() == 16 && h.bytes().all(|c| c.is_ascii_hexdigit()))
          .map(|(n, _)| n)
          .unwrap_or(name);
        keys.push(json!([f["module"], clean]));
      } else if !f["module"].is_null() && !f["offset"].is_null() {
        keys.push(json!([
          f["module"],
          f["debug_id"].as_str().or(row["version"].as_str()),
          f["offset"]
        ]));
      }
      if keys.len() == 4 {
        break;
      }
    }
  }
  let title = keys
    .first()
    .map(|k| {
      [k[0].as_str(), k.as_array().unwrap().last().and_then(V::as_str)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
    })
    .unwrap_or_else(|| "未定位线程".into());
  if keys.is_empty() {
    keys.push(row["rid"].clone());
  }
  let m = decoded(&row["meta"]);
  let scope = m["source"]["process_type"]
    .as_str()
    .or(m["source"]["service_id"].as_str())
    .unwrap_or("");
  let reason = stack["reason"].as_str().unwrap_or(if row["kind"] == "manual_snapshot" {
    "手动快照"
  } else {
    "异常未知"
  });
  (
    hash(json!([row["app"], row["kind"], row["backend"], scope, reason, keys]).to_string())[..32].into(),
    title,
    reason.into(),
  )
}
async fn process(s: &App, row: &V) -> Api<(V, String, String, String)> {
  let digest = row["dump_sha"].clone();
  let app = row["app"].clone();
  let dir = s.cfg.data.clone();
  let (tmp, manifest) = db(s, move |c| {
    let bytes: Vec<u8> = c.query_row("SELECT data FROM blobs WHERE sha=?", [digest.as_str()], |r| r.get(0))?;
    let mut tmp = NamedTempFile::new_in(dir.join("tmp"))?;
    tmp.write_all(&bytes)?;
    tmp.flush()?;
    let list = rows(c, "SELECT debug_id,bundle FROM symbols WHERE app=?", [app.as_str()])?;
    let mut map = HashMap::new();
    for sym in list {
      let id = sym["debug_id"].as_str().unwrap();
      let bundle = sym["bundle"].as_str().unwrap();
      if !bundle.bytes().all(|b| b.is_ascii_hexdigit()) || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(err(422, "无效符号清单"));
      }
      map.insert(
        id.to_string(),
        dir.join("symbols").join(bundle).join(format!("{id}.sym")),
      );
    }
    Ok((tmp, json!(map)))
  })
  .await?;
  let stack = child(s, "walk", tmp.path(), None, manifest).await?;
  let (fp, title, reason) = signature(row, &stack);
  Ok((stack, fp, title, reason))
}
pub async fn one(s: &App) -> Api<bool> {
  let Some(row) = db(s, |c| {
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let r = rows(
      &t,
      "SELECT * FROM reports WHERE status='queued' ORDER BY received LIMIT 1",
      [],
    )?
    .pop();
    if let Some(row) = &r {
      t.execute(
        "UPDATE reports SET status='running' WHERE receipt=?",
        [row["receipt"].as_str()],
      )?;
    }
    t.commit()?;
    Ok(r)
  })
  .await?
  else {
    return Ok(false);
  };
  let res = process(s, &row).await;
  db(s,move|c|{let receipt=row["receipt"].as_str();let generation=row["generation"].as_i64();
 match res{Ok((stack,fp,title,reason))=>{let os=stack["os"].as_str().unwrap_or(UNKNOWN).to_lowercase();let os=match os.as_str(){"mac os x"=>"macos","windows nt"=>"windows",x=>x};
 c.execute("UPDATE reports SET status='done',error=NULL,fp=?,title=?,reason=?,stack=?,platform=CASE WHEN platform='未知' THEN ? ELSE platform END,arch=CASE WHEN arch='未知' THEN ? ELSE arch END WHERE receipt=? AND generation=?",params![fp,title,reason,stack.to_string(),os,stack["arch"].as_str().unwrap_or(UNKNOWN),receipt,generation])?;},
 Err(e)=>{c.execute("UPDATE reports SET status='failed',error=?,fp=NULL,title=NULL,reason=NULL,stack=NULL WHERE receipt=? AND generation=?",params![e.1,receipt,generation])?;}}Ok(())}).await?;
  Ok(true)
}
pub async fn worker(s: App) {
  loop {
    match one(&s).await {
      Ok(true) => continue,
      Ok(false) => {}
      Err(e) => {
        eprintln!("处理队列：{}", e.1);
        let _ = db(&s, |c| {
          c.execute("UPDATE reports SET status='queued' WHERE status='running'", [])?;
          Ok(())
        })
        .await;
      }
    }
    tokio::time::sleep(Duration::from_millis(450)).await;
  }
}
fn prepare(folder: &Path, bytes: bytes::Bytes) -> Api<(TempDir, PathBuf, String)> {
  let stage = TempDir::new_in(folder)?;
  let raw = stage.path().join("original");
  fs::write(&raw, &bytes)?;
  let src = if bytes.starts_with(b"PK\x03\x04") {
    let bad = || err(422, "ZIP 必须包含一个有效的 dSYM DWARF 对象");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes[..])).map_err(|_| bad())?;
    let names = z
      .file_names()
      .filter(|n| n.contains(".dSYM/Contents/Resources/DWARF/") && !n.starts_with("__MACOSX/") && !n.ends_with('/'))
      .map(str::to_string)
      .collect::<Vec<_>>();
    if names.len() != 1 {
      return Err(bad());
    }
    let entry = z.by_name(&names[0]).map_err(|_| bad())?;
    if !(1..=SYMBOL as u64).contains(&entry.size()) {
      return Err(bad());
    }
    let dest = stage.path().join("object");
    let mut f = fs::File::create(&dest)?;
    let n = std::io::copy(&mut entry.take(SYMBOL as u64 + 1), &mut f).map_err(|_| bad())?;
    if n > SYMBOL as u64 {
      return Err(bad());
    }
    dest
  } else {
    raw
  };
  let digest = if src.ends_with("original") {
    hash(bytes)
  } else {
    hash(fs::read(&src)?)
  };
  Ok((stage, src, digest))
}
pub async fn import(s: &App, req: Request) -> Api<(axum::http::StatusCode, Json<V>)> {
  let _slot = s.symbols.try_acquire().map_err(|_| err(429, "符号建索引繁忙"))?;
  let (h, b) = req.into_parts();
  let p = ingest::parts(
    ingest::header(&h.headers, "content-type"),
    ingest::bytes(b, SYMBOL + MIB).await?,
    "file",
    SYMBOL,
    5,
  )
  .await?;
  let app = p
    .fields
    .get("application_id")
    .filter(|s| !s.trim().is_empty() && s.len() <= 253 && !s.chars().any(char::is_control))
    .cloned()
    .ok_or_else(|| err(400, "缺少应用 ID"))?;
  let folder = s.cfg.data.join("tmp");
  let size = p.data.len();
  let (stage, src, digest) = blocking(move || prepare(&folder, p.data)).await?;
  let objects = child(s, "index", &src, Some(stage.path()), json!({})).await?;
  if src.ends_with("object") {
    fs::remove_file(src)?;
  }
  let dest = s.cfg.data.join("symbols");
  let result = db(s, move |c| {
    let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let slices = objects
      .as_array()
      .filter(|x| !x.is_empty())
      .ok_or_else(|| err(422, "空符号索引"))?;
    let mut missing = false;
    for obj in slices {
      let id = text(&obj["debug_id"], 48)?;
      if id.len() < 9 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(err(422, "无效 Debug ID"));
      }
      let old = t
        .query_row(
          "SELECT sha FROM symbols WHERE app=? AND debug_id=?",
          params![app, id],
          |r| r.get::<_, String>(0),
        )
        .optional()?;
      if old.as_ref().is_some_and(|s| *s != digest) {
        return Err(err(409, "符号内容冲突"));
      }
      missing |= old.is_none();
    }
    if !missing {
      return Ok(json!({"objects":objects,"requeued":0,"duplicate":true}));
    }
    let bundle = Uuid::new_v4().simple().to_string();
    fs::rename(stage.path(), dest.join(&bundle))?;
    for o in slices {
      t.execute(
        "INSERT OR IGNORE INTO symbols VALUES(?,?,?,?,?,?,?,?,?)",
        params![
          app,
          o["debug_id"].as_str(),
          p.filename,
          o["format"].as_str(),
          o["arch"].as_str(),
          bundle,
          digest,
          size as i64,
          now()
        ],
      )?;
    }
    let n = requeue(&t, "app", &app)?;
    t.commit()?;
    Ok(json!({"objects":objects,"requeued":n,"duplicate":false}))
  })
  .await?;
  Ok((
    if result["duplicate"] == true {
      axum::http::StatusCode::OK
    } else {
      axum::http::StatusCode::CREATED
    },
    Json(result),
  ))
}
pub fn prune(dir: &Path, days: i64, apply: bool) -> Api<V> {
  if !(1..=36500).contains(&days) || !dir.join("observe.db").is_file() {
    return Err(err(400, "数据目录或保留天数无效"));
  }
  let _lock = lock(dir).map_err(|_| err(409, "请先停止使用该目录的服务"))?;
  let mut c = open(dir)?;
  let t = c.transaction_with_behavior(TransactionBehavior::Immediate)?;
  let cond = "length(data)>0 AND NOT EXISTS(SELECT 1 FROM reports r WHERE r.dump_sha=blobs.sha AND (r.received>=? OR r.status IN ('queued','running')))";
  let cutoff = now() - days * 86400000;
  let mut result = first(
    &t,
    &format!("SELECT count(*) blobs, coalesce(sum(length(data)),0) bytes FROM blobs WHERE {cond}"),
    [cutoff],
  )?;
  let mut unused = Vec::new();
  for p in fs::read_dir(dir.join("symbols"))? {
    let p = p?;
    if p.file_type()?.is_dir()
      && !t.exists(
        "SELECT 1 FROM symbols WHERE bundle=?",
        [p.file_name().to_string_lossy().as_ref()],
      )?
    {
      unused.push(p.path());
    }
  }
  result["symbol_bundles"] = json!(unused.len());
  result["applied"] = json!(apply);
  if apply {
    t.execute(&format!("UPDATE blobs SET data=x'' WHERE {cond}"), [cutoff])?;
  }
  t.commit()?;
  if apply {
    for p in unused {
      fs::remove_dir_all(p)?;
    }
    c.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
  }
  Ok(result)
}
