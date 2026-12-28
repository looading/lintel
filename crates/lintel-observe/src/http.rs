use crate::{
  ingest, insights, jobs,
  metrics::{self, Filter},
  state::*,
  ui,
};
use axum::{
  Json, Router,
  extract::{DefaultBodyLimit, Path, Query, Request, State},
  http::{HeaderValue, StatusCode},
  middleware::{self, Next},
  response::{IntoResponse, Response},
  routing::{delete, get, post},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use rusqlite::params;
use serde_json::{Value as V, json};
fn authorize(s: &App, req: &Request) -> Api<()> {
  let path = req.uri().path();
  let h = req.headers();
  let host = ingest::header(h, "host");
  let origin = ingest::header(h, "origin");
  if path == "/healthz" {
    return Ok(());
  }
  if s.cfg.admin.is_empty() {
    let local = host
      .parse::<axum::http::uri::Authority>()
      .ok()
      .is_some_and(|a| matches!(a.host(), "127.0.0.1" | "[::1]" | "localhost"));
    if !local {
      return Err(err(403, "无令牌模式仅限本机"));
    }
  }
  let console = path == "/" || path.starts_with("/console/");
  if !origin.is_empty() || console && req.method() != axum::http::Method::GET {
    let u = origin.parse::<axum::http::Uri>().ok();
    if !u.as_ref().is_some_and(|u| {
      matches!(u.scheme_str(), Some("http" | "https"))
        && u.authority().is_some_and(|a| a.as_str().eq_ignore_ascii_case(host))
    }) {
      return Err(err(403, "需要同源请求"));
    }
  }
  if !s.cfg.admin.is_empty() && !path.starts_with("/v1/minidumps/") {
    let auth = ingest::header(h, "authorization");
    let secret = if path == "/v1/crashes" {
      &s.cfg.ingest
    } else {
      &s.cfg.admin
    };
    let basic = console
      && auth
        .strip_prefix("Basic ")
        .and_then(|v| STANDARD.decode(v).ok())
        .and_then(|v| String::from_utf8(v).ok())
        .is_some_and(|v| same(&v, &format!("observe:{secret}")));
    if !basic && !auth.strip_prefix("Bearer ").is_some_and(|v| same(v, secret)) {
      return Err(err(401, "需要有效的访问凭据"));
    }
  }
  Ok(())
}
async fn gate(State(s): State<App>, req: Request, next: Next) -> Response {
  let console = req.uri().path() == "/" || req.uri().path().starts_with("/console/");
  let mut resp = match authorize(&s, &req) {
    Ok(()) => next.run(req).await,
    Err(e) => e.into_response(),
  };
  let status = resp.status();
  let h = resp.headers_mut();
  for (k, v) in [
    ("cache-control", "no-store"),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    (
      "content-security-policy",
      "default-src 'none'; style-src 'self' 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
    ),
  ] {
    h.insert(k, HeaderValue::from_static(v));
  }
  if status == StatusCode::UNAUTHORIZED && console {
    h.insert(
      "www-authenticate",
      HeaderValue::from_static("Basic realm=\"Lintel Observe\", charset=\"UTF-8\""),
    );
  }
  resp
}
pub async fn overview(s: &App, f: Filter) -> Api<V> {
  let cfg = s.clone();
  db(s, move |c| {
    let t = c.transaction()?;
    metrics::dashboard(&t, &cfg.cfg, &f)
  })
  .await
}
pub async fn retry(s: &App, id: String) -> Api<V> {
  db(s, move |c| {
    if requeue(c, "receipt", &id)? == 0 {
      return Err(if c.exists("SELECT 1 FROM reports WHERE receipt=?", [id])? {
        err(410, "原始 dump 已回收")
      } else {
        err(404, "报告不存在")
      });
    }
    Ok(json!({"queued":true}))
  })
  .await
}
pub async fn retire(s: &App, id: String, app: String) -> Api<V> {
  db(s, move |c| {
    let t = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    if t.execute("DELETE FROM symbols WHERE app=? AND debug_id=?", params![app, id])? == 0 {
      return Err(err(404, "符号不存在"));
    }
    let n = requeue(&t, "app", &app)?;
    t.commit()?;
    Ok(json!({"retired":true,"requeued":n}))
  })
  .await
}
pub fn router(s: App) -> Router {
  Router::new()
    .route(
      "/healthz",
      get(|State(s): State<App>| async move {
        db(&s, |c| {
          c.query_row("SELECT 1", [], |_| Ok(()))?;
          Ok(Json(json!({"status":"ok"})))
        })
        .await
      }),
    )
    .route("/v1/crashes", post(ingest::lintel))
    .route("/v1/minidumps/{route}", post(ingest::crashpad))
    .route(
      "/api/overview",
      get(|State(s): State<App>, Query(f): Query<Filter>| async move { overview(&s, f).await.map(Json) }),
    )
    .route(
      "/api/reports/{id}",
      get(|State(s): State<App>, Path(id): Path<String>| async move {
        db(&s, move |c| metrics::report(c, &id).map(Json)).await
      }),
    )
    .route(
      "/api/reports/{id}/retry",
      post(|State(s): State<App>, Path(id): Path<String>| async move { retry(&s, id).await.map(Json) }),
    )
    .route(
      "/api/groups/{id}",
      get(|State(s): State<App>, Path(id): Path<String>| async move {
        db(&s, move |c| metrics::group(c, &id).map(Json)).await
      }),
    )
    .route(
      "/api/sessions",
      post(|State(s): State<App>, Json(v): Json<V>| async move {
        db(&s, move |c| metrics::sessions(c, &v).map(Json)).await
      }),
    )
    .route(
      "/api/alerts",
      get(|State(s): State<App>, Query(f): Query<Filter>| async move {
        db(&s, move |c| metrics::list_alerts(c, &f).map(Json)).await
      }),
    )
    .route(
      "/api/symbols",
      get(|State(s): State<App>, Query(f): Query<Filter>| async move {
        db(&s, move |c| metrics::symbols(c, &f.app).map(Json)).await
      })
      .post(|State(s): State<App>, req: Request| async move { jobs::import(&s, req).await }),
    )
    .route(
      "/api/symbols/{id}",
      delete(
        |State(s): State<App>, Path(id): Path<String>, Query(f): Query<Filter>| async move {
          retire(&s, id, f.app).await.map(Json)
        },
      ),
    )
    .route(
      "/api/ai/query",
      post(|State(s): State<App>, Json(v): Json<V>| async move { insights::query(&s, v).await.map(Json) }),
    )
    .route(
      "/api/ai/groups/{id}",
      post(|State(s): State<App>, Path(id): Path<String>| async move { insights::triage(&s, id).await.map(Json) }),
    )
    .merge(ui::routes())
    .layer(DefaultBodyLimit::max(128 * 1024))
    .layer(middleware::from_fn_with_state(s.clone(), gate))
    .with_state(s)
}
