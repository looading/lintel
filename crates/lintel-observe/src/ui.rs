use crate::{
  http, insights, jobs,
  metrics::{self, Filter},
  state::*,
};
use axum::{
  Router,
  extract::{Form, Path, Query, Request, State},
  response::{Html, Redirect},
  routing::{get, post},
};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use serde::Deserialize;
use serde_json::{Value as V, json};

#[derive(Default, Deserialize)]
struct Page {
  #[serde(default)]
  app: String,
  days: Option<i64>,
  view: Option<String>,
  id: Option<String>,
}
const SECTIONS: [(&str, &str); 6] = [
  ("overview", "稳定性总览"),
  ("groups", "崩溃问题"),
  ("reports", "上报流水"),
  ("alerts", "告警中心"),
  ("symbols", "符号文件"),
  ("assist", "分析助手"),
];
fn arr(v: &V) -> &[V] {
  v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn val(v: &V) -> String {
  match v {
    V::Null => "—".into(),
    V::String(x) => x.clone(),
    _ => v.to_string(),
  }
}
fn utc(v: &V) -> String {
  v.as_i64()
    .and_then(chrono::DateTime::from_timestamp_millis)
    .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
    .unwrap_or_else(|| "—".into())
}
fn href(page: &str, id: &str, app: &str, days: i64) -> String {
  let mut u = reqwest::Url::parse("http://localhost/").unwrap();
  u.query_pairs_mut()
    .append_pair("view", page)
    .append_pair("id", id)
    .append_pair("app", app)
    .append_pair("days", &days.to_string());
  format!("/?{}", u.query().unwrap())
}
fn link(page: &str, id: &V, label: &V) -> Markup {
  html! {a.link href=(href(page,id.as_str().unwrap_or(""),"",7)){(val(label))}}
}
fn layout(title: &str, body: Markup, app: &str, days: i64) -> Html<String> {
  Html(html!{
 (DOCTYPE) html lang="zh-CN"{head{meta charset="utf-8";meta name="viewport" content="width=device-width, initial-scale=1"; title{(title)" · Lintel Observe"} style{(PreEscaped(include_str!("style.css"))) (PreEscaped("a{color:var(--accent);text-decoration:none}.rail nav a{color:#d1e5da;display:block;padding:9px;margin:3px;border-radius:6px}.rail nav a:hover{background:#29504c} main header{min-height:42px} pre{white-space:pre-wrap;overflow-wrap:anywhere}.chartbars{display:flex;align-items:flex-end;gap:4px;height:110px}.chartbars div{flex:1;background:#67b397;min-height:2px}.barlabel{font:11px monospace} form{margin:8px 0} button{margin:2px} .pill{margin:3px} @media(max-width:720px){.rail nav a{white-space:nowrap}}"))}}
 body{aside.rail{div.brand{span.mark{"▥"} div{"Lintel " b{"Observe"}small{"STABILITY WORKSPACE"}}}p.navlabel{"工作台"}nav{@for (p,t) in SECTIONS{a href=(href(p,"",app,days)){(t)}}}div.railfoot{"桌面客户端稳定性"}}main{header{span.crumb{"Observe / " b{(title)}} a href=(href("overview","",app,days)){"返回总览"}}section.heading{div{p.kicker{"LINTEL / OBSERVE"}h1{(title)}}} (body) footer{"Lintel Observe" span{"UTC · 原生崩溃可观测平台"}}}}}}.into_string())
}
fn issues(rows: &V) -> Markup {
  html! {div.tablewrap{table{thead{tr{th{"问题 / 来源"}th{"版本数"}th{"次数"}th{"最近发生 · UTC"}}}tbody{@for g in arr(rows){tr{td{(link("group",&g["fp"],&g["title"]))small{(val(&g["app"]))" · "(val(&g["backend"]))" "(g["process_type"].as_str().unwrap_or(""))" · "(val(&g["reason"]))}}td{(val(&g["versions"]))}td{(val(&g["count"]))}td{(utc(&g["last"]))}}}}} @if arr(rows).is_empty(){p.empty{"暂无已解析的问题簇。"}}}}
}
fn overview(d: &V) -> Markup {
  let t = &d["totals"];
  let series = arr(&d["series"]);
  let max = series
    .iter()
    .filter_map(|r| r["fatal"].as_i64())
    .max()
    .unwrap_or(1)
    .max(1);
  html! {div.tiles{@for(label,value,sub)in [("致命报告",val(&t["fatal"]),format!("另有 {} 份手动快照",t["snapshots"])),("崩溃问题",val(&t["issues"]),"按堆栈与进程归并".into()),("会话崩溃率",t["rate"].as_f64().map(|n|format!("{n:.2}%")).unwrap_or_else(||"—".into()),format!("{} / {} 个已统计会话",t["crashed_sessions"],t["sessions"])),("待处理 / 失败",format!("{} / {}",t["pending"],t["failed"]),"详见上报流水".into())]{article.tile{span{(label)} strong{(value)}small{(sub)}}}}
   section.panel{p.kicker{"TIMELINE"}h2{"每日致命报告"}div.chartbars{@for r in series{div style=(format!("height:{}%",r["fatal"].as_i64().unwrap_or(0)*100/max)) title=(format!("{} · {} 份",r["day"],r["fatal"])){}}}div.axis{span{(val(&d["start"]))}span{(val(&d["end"]))}}details{summary{"每日会话和事件明细"}table{@for row in series{tr{td{(val(&row["day"]))}td{(row["fatal"])" 份"}td{(val(&row["sessions"]))" 个会话"}td{(row["rate"].as_f64().map(|n|format!("{n:.2}%")).unwrap_or_else(||"—".into()))}}}}}}
   section.panel{h2{"高频崩溃"}(issues(&d["groups"]))}
   div.split{@for(k,t)in [("version","版本分布"),("platform","平台分布"),("model","机型分布"),("backend","上报来源"),("process_type","进程类型"),("arch","架构")]{section.panel{h2{(t)}@for r in arr(&d["distributions"][k]){div.row{span{(val(&r["label"]))} b{(r["n"])}}}@if arr(&d["distributions"][k]).is_empty(){p.empty{"暂无数据"}}}}}
  }
}
fn detail(v: &V) -> Markup {
  html! {section.panel{p.kicker{"REPORT"}h2{(val(v.get("title").filter(|v|!v.is_null()).unwrap_or(&v["rid"])))}p{(val(&v["app"]))" · "(val(&v["status"]))" · "(v["error"].as_str().unwrap_or(""))}p.tiny{"回执 "(val(&v["receipt"]))}p{(val(&v["reason"]))}
   @for x in [&v["metadata"]["source"]["backend"],&v["metadata"]["source"]["process_type"],&v["metadata"]["source"]["runtime_version"],&v["metadata"]["application_version"]]{@if !x.is_null(){span.pill{(val(x))}}}
   @if let Some(e)=v.get("event"){pre{(serde_json::to_string_pretty(e).unwrap())}}
   @for(i,t) in arr(&v["stack"]["threads"]).iter().enumerate(){details open[i==0]{summary{"线程 "(t["id"])" · "(t["total_frames"])" 帧"}@for (j,f)in arr(&t["frames"]).iter().enumerate(){div.frame{"#"(j)"　"(val(&f["module"]))"!"(f["function"].as_str().or(f["offset"].as_str()).unwrap_or("未解析"))"　"(val(&f["file"]))":"(val(&f["line"]))" · "(val(&f["trust"]))}}}}
   details{summary{"模块与 Debug ID"}@for m in arr(&v["stack"]["modules"]){p.mono{(val(&m["module"]))"　"(val(&m["debug_id"]))}}}
   @if v["has_dump"].as_i64()==Some(1){form method="post" action=(format!("/console/retry/{}",v["receipt"].as_str().unwrap())){button{"重新解析"}}}
  }}
}
fn ai_view(v: &V) -> Markup {
  html! {section.panel{span.chip{(if v["mode"]=="llm"{"模型分析"}else{"本地规则"})}p.sub{(v["notice"].as_str().unwrap_or(""))}p.answer{(val(&v["text"]))}
  @if !v["evidence"]["groups"].is_null(){(issues(&v["evidence"]["groups"]))}
  @if !v["evidence"]["representative"].is_null(){(link("report",&v["evidence"]["representative"],&json!("查看代表报告")))}
  details{summary{"检索与分诊证据"}pre{(serde_json::to_string_pretty(&v["evidence"]).unwrap())}}}}
}
async fn home(State(s): State<App>, Query(p): Query<Page>) -> Api<Html<String>> {
  let page = p.view.as_deref().unwrap_or("overview");
  let days = p.days.unwrap_or(7);
  let id = p.id.unwrap_or_default();
  if page == "report" {
    let v = db(&s, move |c| metrics::report(c, &id)).await?;
    return Ok(layout("报告详情", detail(&v), &p.app, days));
  }
  if page == "group" {
    let v = db(&s, move |c| metrics::group(c, &id)).await?;
    let g = &v["group"];
    return Ok(layout(
      "崩溃问题详情",
      html! {section.panel{h2{(val(&g["title"]))}p{(val(&g["reason"]))" · "(g["count"])" 份（全历史）"}form method="post" action=(format!("/console/triage/{}",g["fp"].as_str().unwrap())){button.action{"生成分诊建议"}}@for r in arr(&v["samples"]){p{(link("report",&r["receipt"],&r["rid"]))" · "(val(&r["version"]))" · "(utc(&r["at"]))}}}},
      &p.app,
      days,
    ));
  }
  let title = SECTIONS
    .iter()
    .find(|(k, _)| *k == page)
    .ok_or_else(|| err(404, "页面不存在"))?
    .1;
  let d = http::overview(
    &s,
    Filter {
      app: p.app.clone(),
      days: Some(days),
      ..Default::default()
    },
  )
  .await?;
  let content = match page {
    "overview" => overview(&d),
    "groups" => html! {section.panel{(issues(&d["groups"]))}},
    "reports" => {
      html! {section.panel{h2{"最近上报"} table{@for r in arr(&d["recent"]){tr{td{(link("report",&r["receipt"],&r["rid"]))}td{(val(&r["backend"]))" "(r["process_type"].as_str().unwrap_or(""))}td{(val(&r["version"]))}td{(val(&r["status"]))}td{(utc(&r["at"]))}}}}}section.panel{h2{"最近结构化事件（全历史）"}@for e in arr(&d["events"]){p{(link("report",&e["receipt"],&e["rid"]))" · "(val(&e["kind"]))}}}}
    }
    "alerts" => {
      html! {section.panel{h2{"告警事件"}p.sub{"一小时致命报告阈值 "(d["rules"]["burst"])"；当日会话率阈值 "(d["rules"]["rate"])"%，最少 "(d["rules"]["min_sessions"])" 个会话。"}@for a in arr(&d["alerts"]){p{(val(&a["app"]))" · "(val(&a["rule"]))" · "(val(&a["value"]))" · "(if a["closed"].is_null(){"触发中"}else{"已恢复"})}}@if arr(&d["alerts"]).is_empty(){p.empty{"当前无告警"}}}}
    }
    "symbols" => {
      let app = p.app.clone();
      let symbols = db(&s, move |c| metrics::symbols(c, &app)).await?;
      html! {section.panel{h2{"登记构建符号"}form.fieldrow method="post" action="/console/symbols" enctype="multipart/form-data"{input name="application_id" value=(p.app) placeholder="应用 ID" required;input type="file" name="file" required;button.action{"上传并重算"}}p.sub{"dSYM、PDB、ELF .debug、Breakpad .sym；每份 ≤256 MiB。"}}section.panel{h2{"符号文件"}@for sym in symbols{details{summary{(val(&sym["name"]))" · "(val(&sym["app"]))" · "(val(&sym["arch"]))}code{(val(&sym["debug_id"]))}form method="post" action="/console/retire"{input type="hidden" name="id" value=(val(&sym["debug_id"]));input type="hidden" name="app" value=(val(&sym["app"]));button{"撤下此索引并重新解析"}}}}}}
    }
    _ => {
      html! {section.panel{h2{"检索崩溃与趋势"}p.sub{"可以指定天数、平台、应用版本、Electron 运行时、进程类型或带引号的函数名。"}form.fieldrow action="/console/query" method="post"{input type="hidden" name="app" value=(p.app);input type="hidden" name="days" value=(days);input name="question" placeholder="近 7 天 Electron 渲染进程哪些问题最多？" required;button.action{"查询"}}}}
    }
  };
  let filters = html! {form.fieldrow method="get" action="/"{input type="hidden" name="view" value=(page);select name="app" aria-label="应用"{option value=""{"全部应用"}@for a in arr(&d["apps"]){option value=(val(a)) selected[a.as_str()==Some(&p.app)]{(val(a))}}}select name="days" aria-label="时间范围"{@for n in [1,7,30,90]{option value=(n) selected[n==days]{"近 "(n)" 天"}}}button{"刷新"}}(content)};
  Ok(layout(title, filters, &p.app, days))
}
#[derive(Deserialize)]
struct Ask {
  app: String,
  days: i64,
  question: String,
}
#[derive(Deserialize)]
struct Retire {
  app: String,
  id: String,
}
pub fn routes() -> Router<App> {
  Router::new()
    .route("/", get(home))
    .route(
      "/console/query",
      post(|State(s): State<App>, Form(q): Form<Ask>| async move {
        let r = insights::query(&s, json!({"app":q.app,"days":q.days,"question":q.question})).await?;
        Ok::<_, Error>(layout("检索结果", ai_view(&r), &q.app, q.days))
      }),
    )
    .route(
      "/console/triage/{fp}",
      post(|State(s): State<App>, Path(fp): Path<String>| async move {
        let r = insights::triage(&s, fp).await?;
        Ok::<_, Error>(layout("分诊建议", ai_view(&r), "", 7))
      }),
    )
    .route(
      "/console/retry/{id}",
      post(|State(s): State<App>, Path(id): Path<String>| async move {
        http::retry(&s, id.clone()).await?;
        Ok::<_, Error>(Redirect::to(&href("report", &id, "", 7)))
      }),
    )
    .route(
      "/console/symbols",
      post(|State(s): State<App>, req: Request| async move {
        let _ = jobs::import(&s, req).await?;
        Ok::<_, Error>(Redirect::to("/?view=symbols"))
      }),
    )
    .route(
      "/console/retire",
      post(|State(s): State<App>, Form(f): Form<Retire>| async move {
        http::retire(&s, f.id, f.app).await?;
        Ok::<_, Error>(Redirect::to("/?view=symbols"))
      }),
    )
}
