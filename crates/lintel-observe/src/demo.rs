use crate::state::{Config, hash};
use anyhow::{Result, ensure};
use chrono::{Days, Utc};
use reqwest::{
  Client,
  multipart::{Form, Part},
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::fixture::{SYMBOL, crash_wire, fixture};
pub async fn run(cfg: &Config, url: &str) -> Result<()> {
  let client = Client::builder().no_proxy().build()?;
  let today = Utc::now().date_naive();
  for (app, backend) in [
    ("dev.observe.demo.native", "native"),
    ("dev.observe.demo.electron", "electron"),
    ("dev.observe.demo.crashpad", "crashpad"),
  ] {
    client
      .post(format!("{url}/api/symbols"))
      .bearer_auth(&cfg.admin)
      .multipart(
        Form::new()
          .text("application_id", app)
          .part("file", Part::bytes(SYMBOL.as_bytes()).file_name("orbit.sym")),
      )
      .send()
      .await?
      .error_for_status()?;
    for i in 0..3 {
      let day = today - Days::new(i);
      let ts = day.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp() as u32;
      for j in 0..2 {
        let data = fixture(ts, 0x400000 + j * 0x100000, false);
        let receipt = if backend == "native" {
          let rid = Uuid::new_v5(&Uuid::NAMESPACE_DNS, format!("{app}/{day}/{j}").as_bytes()).to_string();
          let m = json!({"schema_version":1,"application_id":app,"report_id":rid,"source":{"backend":"native"},"source_id":"native-host","kind":"fatal","platform":"windows","architecture":"x86","application_version":"1.4.2","captured_at_unix_ms":ts as u64*1000});
          client
            .post(format!("{url}/v1/crashes"))
            .bearer_auth(&cfg.ingest)
            .header("Idempotency-Key", hash(format!("{app}\0{rid}")))
            .multipart(
              Form::new()
                .text("metadata", m.to_string())
                .part("dump", Part::bytes(data).file_name("report.dmp")),
            )
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?["receipt_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
        } else {
          let route = cfg.keys.get(app).map(String::as_str).unwrap_or(app);
          let electron = backend == "electron";
          let (ct, b) = crash_wire(
            &[
              ("prod", if electron { "Electron" } else { "Demo Native" }),
              ("_version", "1.4.2"),
              ("ver", if electron { "39.2.0" } else { "1.4.2" }),
              ("platform", "win32"),
              ("ptype", if j == 0 { "renderer" } else { "browser" }),
            ],
            &data,
            electron,
          )?;
          let mut req = client
            .post(format!("{url}/v1/minidumps/{route}"))
            .header("Content-Type", ct);
          if electron {
            req = req.header("Content-Encoding", "gzip");
          }
          req.body(b).send().await?.error_for_status()?.text().await?
        };
        ensure!(!receipt.is_empty(), "缺少回执");
      }
      client
        .post(format!("{url}/api/sessions"))
        .bearer_auth(&cfg.admin)
        .json(&json!({"application_id":app,"day":day.to_string(),"sessions":200,"crashed_sessions":2}))
        .send()
        .await?
        .error_for_status()?;
    }
    println!("{app}：已提交报告与会话统计");
  }
  Ok(())
}
