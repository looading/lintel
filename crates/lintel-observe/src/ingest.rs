use crate::state::*;
use axum::{
  Json,
  body::{Body, Bytes, to_bytes},
  extract::{Path, Request, State},
  http::{HeaderMap, StatusCode},
  response::{IntoResponse, Response},
};
use flate2::read::MultiGzDecoder;
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde_json::{Value as V, json};
use std::{collections::HashMap, io::Read};
use uuid::Uuid;

pub fn header<'a>(h: &'a HeaderMap, k: &str) -> &'a str {
  h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("")
}
pub async fn bytes(b: Body, n: usize) -> Api<Bytes> {
  to_bytes(b, n).await.map_err(|_| err(413, "请求体超出限制或未完整接收"))
}
pub struct Parts {
  pub fields: HashMap<String, String>,
  pub data: Bytes,
  pub filename: String,
}
pub async fn parts(ct: &str, raw: Bytes, file_key: &str, file_max: usize, max_parts: usize) -> Api<Parts> {
  let boundary = multer::parse_boundary(ct).map_err(|_| err(415, "需要带 boundary 的 multipart/form-data"))?;
  let mut mp = multer::Multipart::new(
    futures_util::stream::once(async move { Ok::<_, std::io::Error>(raw) }),
    boundary,
  );
  let mut fields = HashMap::new();
  let mut data = None;
  let mut filename = String::new();
  let mut count = 0;
  while let Some(f) = mp.next_field().await.map_err(|_| err(400, "multipart 格式无效"))? {
    count += 1;
    if count > max_parts {
      return Err(err(413, "multipart 字段数过多"));
    }
    let key = f.name().unwrap_or("").to_owned();
    if key == file_key {
      if data.is_some() || f.file_name().is_none() {
        return Err(err(400, "需要一个文件字段"));
      }
      filename = f
        .file_name()
        .unwrap_or("object")
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("object")
        .chars()
        .take(512)
        .collect();
      let b = f.bytes().await.map_err(|_| err(400, "文件不完整"))?;
      if b.len() > file_max {
        return Err(err(413, "文件过大"));
      }
      data = Some(b);
    } else if f.file_name().is_none()
      && matches!(
        key.as_str(),
        "metadata"
          | "prod"
          | "ver"
          | "_productName"
          | "_version"
          | "process_type"
          | "ptype"
          | "arch"
          | "platform"
          | "application_id"
          | "csrf"
      )
    {
      let b = f.bytes().await.map_err(|_| err(400, "字段不完整"))?;
      if b.len() > 32768 {
        return Err(err(413, "表单字段过大"));
      }
      let value = std::str::from_utf8(&b).map_err(|_| err(400, "字段不是 UTF-8"))?;
      if fields.insert(key, value.into()).is_some() {
        return Err(err(400, "重复的表单字段"));
      }
    }
  }
  Ok(Parts {
    fields,
    data: data.ok_or_else(|| err(400, "缺少报告或符号文件"))?,
    filename,
  })
}
fn id(v: &V) -> Api<&str> {
  let s = text(v, 36)?;
  if Uuid::parse_str(s).ok().is_none_or(|x| x.to_string() != s) {
    return Err(err(400, "需要规范 UUID"));
  }
  Ok(s)
}
fn lintel_meta(m: &V, dump: bool) -> Api<V> {
  if m["schema_version"].as_u64() != Some(1) {
    return Err(err(400, "不支持的 metadata 版本"));
  }
  let app = text(&m["application_id"], 253)?;
  let rid = id(&m["report_id"])?;
  let kind = text(&m["kind"], 32)?;
  if !(if dump {
    matches!(kind, "fatal" | "manual_snapshot")
  } else {
    matches!(kind, "session" | "rust_panic" | "javascript_error")
  }) {
    return Err(err(400, "报告类型与载荷不匹配"));
  }
  let backend = text(&m["source"]["backend"], 32)?;
  if !matches!(backend, "native" | "cef" | "mojo_service") {
    return Err(err(400, "无效的报告来源"));
  }
  let mut out = json!({"schema_version":1,"application_id":app,"report_id":rid,"source_id":text(&m["source_id"],256)?,"source":{"backend":backend},"kind":kind});
  if backend == "mojo_service" {
    out["source"]["service_id"] = json!(text(&m["source"]["service_id"], 256)?);
    if m["source"]["attempt"].as_u64().unwrap_or(0) == 0 {
      return Err(err(400, "无效的服务 attempt"));
    }
    out["source"]["attempt"] = m["source"]["attempt"].clone();
  }
  for k in ["platform", "architecture", "application_version", "device_model"] {
    if !m[k].is_null() {
      out[k] = json!(text(&m[k], 128)?);
    }
  }
  if !m["captured_at_unix_ms"].is_null() {
    out["captured_at_unix_ms"] = json!(
      m["captured_at_unix_ms"]
        .as_u64()
        .ok_or_else(|| err(400, "时间戳无效"))?
    );
  }
  if !m["session_id"].is_null() {
    if let Ok(sid) = id(&m["session_id"]) {
      out["session_id"] = json!(sid);
    } else if kind == "session" {
      return Err(err(400, "会话 ID 无效"));
    }
  }
  Ok(out)
}
fn key(m: &V) -> String {
  hash(format!(
    "{}\0{}",
    m["application_id"].as_str().unwrap(),
    m["report_id"].as_str().unwrap()
  ))
}
fn receipt_json(rid: &V, r: &str, new: bool) -> Response {
  (
    if new { StatusCode::CREATED } else { StatusCode::OK },
    Json(json!({"schema_version":1,"report_id":rid,"receipt_id":r})),
  )
    .into_response()
}
fn linked(c: &rusqlite::Connection, m: &V) -> Api<()> {
  if m["kind"] == "fatal" && m["source"]["backend"] == "native" && m["source_id"] == "native-host" {
    if let Some(sid) = m["session_id"].as_str() {
      c.execute(
        "INSERT INTO lintel_host_sessions(app,sid,crashed) VALUES(?,?,1) ON CONFLICT(app,sid) DO UPDATE SET crashed=1",
        params![m["application_id"].as_str(), sid],
      )?;
    }
  }
  Ok(())
}
async fn persist(s: &App, m: V, b: Bytes, dh: String, mh: String, compat: bool) -> Api<(String, bool)> {
  db(s,move|c|{let t=c.transaction_with_behavior(TransactionBehavior::Immediate)?;let app=m["application_id"].as_str().unwrap();let rid=m["report_id"].as_str().unwrap();let idem=key(&m);
 if t.query_row("SELECT 1 FROM lintel_text_reports WHERE app=? AND rid=?",params![app,rid], |_|Ok(())).optional()?.is_some(){return Err(err(409,"报告 ID 已用于文本事件"));}
 let old=t.query_row("SELECT receipt,meta_sha,dump_sha,backend FROM reports WHERE idem=?",[&idem],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?))).optional()?;
 if let Some((r,old_meta,old_dump,backend))=old{if old_dump!=dh||(!compat&&old_meta!=mh)||matches!(backend.as_str(),"electron"|"crashpad")!=compat{return Err(err(409,"同一报告 ID 对应不同内容"));}linked(&t,&m)?;t.commit()?;return Ok((r,false));}
 if b.len()<32||!b.starts_with(b"MDMP\x93\xa7"){return Err(err(422,"不是可识别的 minidump"));}
 let r=loop{let u=Uuid::new_v4().simple().to_string();let r=if compat{u[..16].to_owned()}else{u};if !t.exists("SELECT 1 FROM reports WHERE receipt=?",[&r])?{break r;}};
 let received=now();let at=m["captured_at_unix_ms"].as_i64().filter(|v|*v>0&&*v<=received).unwrap_or(received);
 t.execute("INSERT INTO blobs VALUES(?,?) ON CONFLICT(sha) DO UPDATE SET data=excluded.data WHERE length(blobs.data)=0",params![dh,&b[..]])?;
 t.execute("INSERT INTO reports(receipt,idem,app,rid,meta_sha,dump_sha,meta,received,at,kind,backend,version,platform,model,arch) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",params![r,idem,app,rid,mh,dh,m.to_string(),received,at,m["kind"].as_str(),m["source"]["backend"].as_str(),m["application_version"].as_str().unwrap_or(UNKNOWN),m["platform"].as_str().unwrap_or(UNKNOWN).to_lowercase(),m["device_model"].as_str().unwrap_or(UNKNOWN),m["architecture"].as_str().unwrap_or(UNKNOWN)])?;
 linked(&t,&m)?;t.commit()?;Ok((r,true))}).await
}
async fn event(s: &App, raw: Bytes, expected: &str) -> Api<Response> {
  let envelope: V = serde_json::from_slice(&raw).map_err(|_| err(400, "事件 JSON 无效"))?;
  if envelope["schema_version"].as_u64() != Some(1) || !envelope["event"].is_object() {
    return Err(err(400, "事件格式无效"));
  }
  let m = lintel_meta(&envelope["metadata"], false)?;
  if !same(expected, &key(&m)) {
    return Err(err(400, "幂等键不匹配"));
  }
  let rid = m["report_id"].clone();
  let (r,new)=db(s,move|c|{let t=c.transaction_with_behavior(TransactionBehavior::Immediate)?;let a=m["application_id"].as_str();let r=m["report_id"].as_str();let kind=m["kind"].as_str();let digest=hash(&raw);
 if t.exists("SELECT 1 FROM reports WHERE app=? AND rid=?",params![a,r])?{return Err(err(409,"报告 ID 已用于 minidump"));}
 if let Some((d,receipt))=t.query_row("SELECT digest,receipt FROM lintel_text_reports WHERE app=? AND rid=?",params![a,r],|x|Ok((x.get::<_,String>(0)?,x.get::<_,String>(1)?))).optional()?{if d!=digest{return Err(err(409,"同一报告内容冲突"));}return Ok((receipt,false));}
 if kind==Some("session"){let sid=id(&m["session_id"])?;let e=&envelope["event"];let start=e["started_at_unix_ms"].as_i64().filter(|n|(1..253402300800000).contains(n)).ok_or_else(||err(400,"无效的会话时间"))?;
 if !matches!(e["phase"].as_str(),Some("started"|"clean"|"returned_error"|"unwound")){return Err(err(400,"无效的会话阶段"));}
 t.execute("INSERT INTO lintel_host_sessions(app,sid,started) VALUES(?,?,?) ON CONFLICT(app,sid) DO UPDATE SET started=coalesce(started,excluded.started)",params![a,sid,start])?;}
 let receipt=Uuid::new_v4().simple().to_string();t.execute("INSERT INTO lintel_text_reports VALUES(?,?,?,?,?,?)",params![a,r,digest,receipt,kind,std::str::from_utf8(&raw).map_err(|_|err(400,"无效 UTF-8"))?])?;t.commit()?;Ok((receipt,true))}).await?;
  Ok(receipt_json(&rid, &r, new))
}
pub async fn lintel(State(s): State<App>, req: Request) -> Api<Response> {
  let _slot = s.uploads.try_acquire().map_err(|_| err(429, "接收繁忙"))?;
  let (h, b) = req.into_parts();
  let ct = header(&h.headers, "content-type");
  let expected = header(&h.headers, "idempotency-key");
  if ct.split(';').next() == Some("application/json") {
    return event(&s, bytes(b, 80 * 1024).await?, expected).await;
  }
  let p = parts(ct, bytes(b, DUMP + MIB).await?, "dump", DUMP, 5).await?;
  let raw = p.fields.get("metadata").ok_or_else(|| err(400, "缺少 metadata"))?;
  let m = lintel_meta(
    &serde_json::from_str(raw).map_err(|_| err(400, "metadata JSON 无效"))?,
    true,
  )?;
  if !same(expected, &key(&m)) {
    return Err(err(400, "幂等键不匹配"));
  }
  let rid = m["report_id"].clone();
  let dh = hash(&p.data);
  let (r, new) = persist(&s, m, p.data, dh, hash(raw), false).await?;
  Ok(receipt_json(&rid, &r, new))
}
pub async fn crashpad(State(s): State<App>, Path(route): Path<String>, req: Request) -> Api<Response> {
  let app = if s.cfg.keys.is_empty() && s.cfg.ingest.is_empty() && project(&route) {
    route
  } else {
    s.cfg
      .keys
      .iter()
      .find(|(_, k)| same(k, &route))
      .map(|(a, _)| a.clone())
      .ok_or_else(|| err(404, "未配置此路由"))?
  };
  let _slot = s.uploads.try_acquire().map_err(|_| err(429, "接收繁忙"))?;
  let (h, b) = req.into_parts();
  let ct = header(&h.headers, "content-type");
  let raw = bytes(b, DUMP + MIB).await?;
  let raw = match header(&h.headers, "content-encoding").trim().to_lowercase().as_str() {
    "" | "identity" => raw,
    "gzip" => {
      blocking(move || {
        let mut out = Vec::new();
        MultiGzDecoder::new(&raw[..])
          .take((DUMP + MIB + 1) as u64)
          .read_to_end(&mut out)
          .map_err(|_| err(400, "gzip 损坏"))?;
        if out.len() > DUMP + MIB {
          return Err(err(413, "解压后超限"));
        }
        Ok(Bytes::from(out))
      })
      .await?
    }
    _ => return Err(err(415, "仅支持 gzip 或 identity")),
  };
  let p = parts(ct, raw, "upload_file_minidump", DUMP, 256).await?;
  let get = |k: &str| p.fields.get(k).map(|s| s.trim()).filter(|s| !s.is_empty());
  for v in p.fields.values() {
    if v.len() > 256 || v.chars().any(char::is_control) {
      return Err(err(400, "上报字段无效"));
    }
  }
  let dh = hash(&p.data);
  let ns = uuid::uuid!("78ce09f0-6ec2-4768-a822-f71e06b825ee");
  let rid = Uuid::new_v5(&ns, format!("{app}\0{dh}").as_bytes());
  let electron = get("prod").is_some_and(|v| v.eq_ignore_ascii_case("Electron"));
  let backend = if electron { "electron" } else { "crashpad" };
  let role = get("process_type").or(get("ptype")).unwrap_or("unknown").to_lowercase();
  let role = match role.as_str() {
    "main" => "browser",
    "gpu" => "gpu-process",
    s => s,
  };
  let mut m = json!({"schema_version":1,"application_id":app,"report_id":rid.to_string(),"kind":"fatal","source_id":format!("{backend}-{role}"),"source":{"backend":backend,"process_type":role}});
  if electron {
    if let Some(v) = get("ver") {
      m["source"]["runtime_version"] = json!(v);
    }
  }
  if let Some(v) = get("_version").or(if electron { None } else { get("ver") }) {
    m["application_version"] = json!(v);
  }
  if let Some(v) = get("_productName").or(get("prod")) {
    m["product_name"] = json!(v);
  }
  if let Some(v) = get("platform") {
    m["platform"] = json!(match v.to_ascii_lowercase().as_str() {
      "win32" => "windows",
      "darwin" => "macos",
      v => v,
    });
  }
  if let Some(v) = get("arch") {
    m["architecture"] = json!(match v.to_ascii_lowercase().as_str() {
      "x64" => "x86_64",
      "arm64" => "aarch64",
      "ia32" => "x86",
      v => v,
    });
  }
  if let Some(ts) = p.data.get(20..24) {
    let n = u32::from_le_bytes(ts.try_into().unwrap()) as u64 * 1000;
    if n > 0 {
      m["captured_at_unix_ms"] = json!(n);
    }
  }
  let mh = hash(m.to_string());
  let (r, _) = persist(&s, m, p.data, dh, mh, true).await?;
  Ok(r.into_response())
}
