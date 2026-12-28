mod http;
mod ingest;
mod insights;
mod jobs;
mod metrics;
mod stack;
mod state;
mod ui;
use anyhow::{Context, Result, anyhow, bail};
use state::*;
use std::{env, time::Duration};

fn main() -> Result<()> {
  #[cfg(unix)]
  rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o077));
  let args = env::args().skip(1).collect::<Vec<_>>();
  match args.first().map(String::as_str) {
    Some("walk" | "index") => stack::run(),
    Some("--help" | "-h" | "help") => {
      println!("lintel-observe [serve | healthcheck | demo | prune [--keep-days N] [--apply]]");
      Ok(())
    }
    Some("prune") => {
      let mut it = args[1..].iter();
      let (mut days, mut apply) = (30, false);
      while let Some(k) = it.next() {
        match k.as_str() {
          "--keep-days" => days = it.next().context("缺少天数")?.parse()?,
          "--apply" => apply = true,
          _ => bail!("未知选项：{k}"),
        }
      }
      println!(
        "{}",
        jobs::prune(&Config::load()?.data, days, apply).map_err(|e| anyhow!(e.1))?
      );
      Ok(())
    }
    None | Some("serve" | "healthcheck" | "demo") => tokio::runtime::Builder::new_multi_thread()
      // 重型解析在单独的进程中；HTTP 事件循环不必按宿主全部逻辑核数建线程。
      .worker_threads(4)
      .max_blocking_threads(16)
      .enable_all()
      .build()?
      .block_on(async {
        let cfg = Config::load()?;
        if matches!(args.first().map(String::as_str), Some("healthcheck" | "demo")) {
          let addr = match cfg.host.as_str() {
            "::" | "::1" => "[::1]",
            "0.0.0.0" => "127.0.0.1",
            other => other,
          };
          let url = format!("http://{addr}:{}", cfg.port);
          if args[0] == "demo" {
            return demo::run(&cfg, &url).await;
          }
          let v = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()?
            .get(format!("{url}/healthz"))
            .send()
            .await?
            .error_for_status()?
            .json::<serde_json::Value>()
            .await?;
          anyhow::ensure!(v["status"] == "ok", "服务异常");
          return Ok(());
        }
        let _lock = lock(&cfg.data)?;
        init(&cfg.data)?;
        open(&cfg.data)?.execute("UPDATE reports SET status='queued' WHERE status='running'", [])?;
        let listener = tokio::net::TcpListener::bind((cfg.host.as_str(), cfg.port)).await?;
        let s = state(cfg)?;
        let w = tokio::spawn(jobs::worker(s.clone()));
        let mon = s.clone();
        let m = tokio::spawn(async move {
          loop {
            let cfg = mon.clone();
            if let Err(e) = db(&mon, move |c| metrics::evaluate(c, &cfg.cfg)).await {
              eprintln!("告警评估失败：{}", e.1);
            }
            tokio::time::sleep(Duration::from_secs(10)).await;
          }
        });
        println!("Serving on http://{}", listener.local_addr()?);
        axum::serve(listener, http::router(s))
          .with_graceful_shutdown(async {
            #[cfg(unix)]
            {
              let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal");
              tokio::select! {_ = term.recv()=>{},_ = tokio::signal::ctrl_c()=>{}}
            }
            #[cfg(not(unix))]
            {
              let _ = tokio::signal::ctrl_c().await;
            }
          })
          .await?;
        w.abort();
        m.abort();
        let _ = tokio::join!(w, m);
        Ok(())
      }),
    _ => bail!("未知命令；使用 --help"),
  }
}
mod demo;
mod fixture;
