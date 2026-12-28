use crate::state::*;
use chrono::{Days, NaiveDate, Utc};
use rusqlite::{Connection, Params, params, params_from_iter, types::Value as Sql};
use serde::Deserialize;
use serde_json::{Value as V, json};
use std::collections::BTreeMap;

#[derive(Default, Deserialize, Clone)]
pub struct Filter {
  #[serde(default)]
  pub app: String,
  pub days: Option<i64>,
  pub state: Option<String>,
}
pub const PROC: &str = "json_extract(meta,'$.source.process_type')";
pub const RUNTIME: &str = "json_extract(meta,'$.source.runtime_version')";
pub fn span(days: i64) -> Api<(NaiveDate, NaiveDate, i64)> {
  if !(1..=90).contains(&days) {
    return Err(err(400, "范围应为 1–90 天"));
  }
  let end = Utc::now().date_naive();
  let start = end - Days::new((days - 1) as u64);
  Ok((
    start,
    end,
    start.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis(),
  ))
}
pub fn groups(c: &Connection, scope: &str, args: impl Params, limit: u8) -> Api<Vec<V>> {
  rows(
    c,
    &format!(
      "SELECT fp,title,reason,app,backend,kind,{PROC} process_type,count(*) count,min(at) first,max(at) last,count(DISTINCT version) versions FROM reports WHERE fp IS NOT NULL AND status='done' AND {scope} GROUP BY fp ORDER BY count DESC,last DESC,fp LIMIT {limit}"
    ),
    args,
  )
}
pub fn list_alerts(c: &Connection, f: &Filter) -> Api<Vec<V>> {
  let state = f.state.as_deref().unwrap_or("open");
  if !matches!(state, "open" | "all") {
    return Err(err(400, "state 仅支持 open/all"));
  }
  rows(
    c,
    "SELECT * FROM alerts WHERE (?1='' OR app=?1) AND (?2='all' OR closed IS NULL) ORDER BY updated DESC,id DESC LIMIT 200",
    params![f.app, state],
  )
}
pub fn dashboard(c: &Connection, cfg: &Config, f: &Filter) -> Api<V> {
  let days = f.days.unwrap_or(7);
  let (start, end, lo) = span(days)?;
  let hi = now();
  let cond = "at BETWEEN ?1 AND ?2 AND (?3='' OR app=?3)";
  let args = vec![Sql::Integer(lo), Sql::Integer(hi), Sql::Text(f.app.clone())];
  let mut totals = first(
    c,
    &format!(
      "SELECT count(*) total,count(CASE WHEN kind='fatal' THEN 1 END) fatal,count(CASE WHEN kind='manual_snapshot' THEN 1 END) snapshots,count(CASE WHEN status IN ('queued','running') THEN 1 END) pending,count(CASE WHEN status='failed' THEN 1 END) failed,count(DISTINCT CASE WHEN kind='fatal' AND status='done' THEN fp END) issues FROM reports WHERE {cond}"
    ),
    params_from_iter(&args),
  )?;
  let apps=rows(c,"SELECT app FROM reports UNION SELECT app FROM sessions UNION SELECT app FROM symbols UNION SELECT app FROM lintel_text_reports ORDER BY app",[])?.into_iter().map(|r|r["app"].clone()).collect::<Vec<_>>();
  let mut dist = json!({});
  for (key, col) in [
    ("version", "version"),
    ("platform", "platform"),
    ("model", "model"),
    ("arch", "arch"),
    ("backend", "backend"),
    ("process_type", PROC),
  ] {
    dist[key] = json!(rows(
      c,
      &format!(
        "SELECT {col} label,count(*) n FROM reports WHERE kind='fatal' AND {col} IS NOT NULL AND {cond} GROUP BY 1 ORDER BY n DESC,label LIMIT 30"
      ),
      params_from_iter(&args)
    )?);
  }
  let daily = rows(
    c,
    "SELECT day,sum(sessions) n,sum(crashed) k FROM observe_cohorts WHERE day BETWEEN ?1 AND ?2 AND (?3='' OR app=?3) GROUP BY day",
    params![start.to_string(), end.to_string(), f.app],
  )?;
  let counts = rows(
    c,
    &format!("SELECT date(at/1000,'unixepoch') day,count(*) n FROM reports WHERE kind='fatal' AND {cond} GROUP BY 1"),
    params_from_iter(&args),
  )?;
  let (n, k) = (
    daily.iter().map(|x| x["n"].as_i64().unwrap()).sum::<i64>(),
    daily.iter().map(|x| x["k"].as_i64().unwrap()).sum::<i64>(),
  );
  let pct = |k: i64, n: i64| (n > 0).then(|| 100. * k as f64 / n as f64);
  let mut series = Vec::new();
  for i in 0..days {
    let day = (start + Days::new(i as u64)).to_string();
    let n = daily.iter().find(|r| r["day"] == day);
    let nf = counts
      .iter()
      .find(|r| r["day"] == day)
      .and_then(|r| r["n"].as_i64())
      .unwrap_or(0);
    series.push(json!({"day":day,"fatal":nf,"sessions":n.map(|r|&r["n"]),"rate":n.and_then(|r|pct(r["k"].as_i64()?,r["n"].as_i64()?))}));
  }
  for (k, v) in [
    ("sessions", json!(n)),
    ("crashed_sessions", json!(k)),
    ("session_days", json!(daily.len())),
    ("rate", json!(pct(k, n))),
  ] {
    totals[k] = v;
  }
  let recent = rows(
    c,
    &format!(
      "SELECT receipt,rid,app,at,kind,status,title,error,version,backend,{PROC} process_type,{RUNTIME} runtime_version FROM reports WHERE {cond} ORDER BY at DESC,receipt LIMIT 30"
    ),
    params_from_iter(&args),
  )?;
  let alerts = rows(
    c,
    "SELECT * FROM alerts WHERE (closed IS NULL OR closed>=?1) AND (?2='' OR app=?2) ORDER BY (closed IS NULL) DESC,opened DESC LIMIT 50",
    params![lo, f.app],
  )?;
  let g = groups(c, &format!("{cond} AND kind='fatal'"), params_from_iter(&args), 50)?;
  let events = rows(
    c,
    "SELECT app,rid,kind,receipt FROM lintel_text_reports WHERE (?1='' OR app=?1) ORDER BY rowid DESC LIMIT 30",
    [&f.app],
  )?;
  Ok(
    json!({"apps":apps,"days":days,"start":start.to_string(),"end":end.to_string(),"totals":totals,"distributions":dist,"series":series,"groups":g,"recent":recent,"alerts":alerts,"events":events,"rules":{"burst":cfg.burst,"rate":cfg.rate,"min_sessions":cfg.minimum}}),
  )
}
pub fn report(c: &Connection, r: &str) -> Api<V> {
  let mut items = rows(
    c,
    &format!(
      "SELECT receipt,rid,app,at,received,status,error,meta,stack,fp,title,reason,{HAS} has_dump FROM reports WHERE receipt=?"
    ),
    [r],
  )?;
  if let Some(mut v) = items.pop() {
    v["metadata"] = decoded(&v["meta"]);
    v.as_object_mut().unwrap().remove("meta");
    v["stack"] = decoded(&v["stack"]);
    return Ok(v);
  }
  let mut e = first(
    c,
    "SELECT app,rid,kind,receipt,envelope FROM lintel_text_reports WHERE receipt=?",
    [r],
  )?;
  let env = decoded(&e["envelope"]);
  e.as_object_mut().unwrap().remove("envelope");
  e["metadata"] = env["metadata"].clone();
  e["event"] = env["event"].clone();
  e["status"] = json!("done");
  Ok(e)
}
pub fn group(c: &Connection, fp: &str) -> Api<V> {
  let g = groups(c, "fp=?", [fp], 1)?
    .pop()
    .ok_or_else(|| err(404, "问题簇不存在"))?;
  let samples = rows(
    c,
    "SELECT receipt,rid,version,platform,at FROM reports WHERE fp=? AND status='done' ORDER BY at DESC LIMIT 30",
    [fp],
  )?;
  Ok(json!({"group":g,"samples":samples}))
}
pub fn sessions(c: &Connection, v: &V) -> Api<V> {
  let a = text(&v["application_id"], 253)?;
  let day = text(&v["day"], 10)?;
  let d = NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(|_| err(400, "无效 UTC 日期"))?;
  let n = v["sessions"].as_i64().unwrap_or(-1);
  let k = v["crashed_sessions"].as_i64().unwrap_or(-1);
  if day != d.to_string() || d > Utc::now().date_naive() || !(0..=10000000000).contains(&n) || !(0..=n).contains(&k) {
    return Err(err(400, "会话统计无效"));
  }
  c.execute("INSERT INTO sessions VALUES(?,?,?,?) ON CONFLICT(app,day) DO UPDATE SET sessions=excluded.sessions,crashed=excluded.crashed",params![a,day,n,k])?;
  Ok(json!({"saved":true}))
}
pub fn symbols(c: &Connection, app: &str) -> Api<Vec<V>> {
  rows(
    c,
    "SELECT app,debug_id,name,format,arch,size,created FROM symbols WHERE (?1='' OR app=?1) ORDER BY created DESC",
    [app],
  )
}
pub fn evaluate(c: &mut Connection, cfg: &Config) -> Api<()> {
  let at = now();
  let t = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
  let mut active = BTreeMap::new();
  for (sql, rule, args) in [
    (
      "SELECT app,count(*) value FROM reports WHERE kind='fatal' AND at BETWEEN ? AND ? GROUP BY app HAVING count(*)>=?",
      "fatal_1h",
      vec![Sql::Integer(at - 3600000), Sql::Integer(at), Sql::Integer(cfg.burst)],
    ),
    (
      "SELECT app,100.0*crashed/sessions value FROM observe_cohorts WHERE day=? AND sessions>=? AND 100.0*crashed/sessions>=?",
      "session_rate_today",
      vec![
        Sql::Text(Utc::now().date_naive().to_string()),
        Sql::Integer(cfg.minimum),
        Sql::Real(cfg.rate),
      ],
    ),
  ] {
    for r in rows(&t, sql, params_from_iter(args))? {
      active.insert(
        (r["app"].as_str().unwrap().to_owned(), rule.to_string()),
        r["value"].as_f64().unwrap(),
      );
    }
  }
  for r in rows(&t, "SELECT * FROM alerts WHERE closed IS NULL", [])? {
    let key = (
      r["app"].as_str().unwrap().to_string(),
      r["rule"].as_str().unwrap().to_string(),
    );
    if let Some(v) = active.remove(&key) {
      t.execute(
        "UPDATE alerts SET updated=?,value=? WHERE id=?",
        params![at, v, r["id"].as_i64()],
      )?;
    } else {
      t.execute(
        "UPDATE alerts SET closed=?,updated=? WHERE id=?",
        params![at, at, r["id"].as_i64()],
      )?;
    }
  }
  for ((a, rule), v) in active {
    t.execute(
      "INSERT INTO alerts(app,rule,opened,updated,value) VALUES(?,?,?,?,?)",
      params![a, rule, at, at, v],
    )?;
  }
  t.commit()?;
  Ok(())
}
