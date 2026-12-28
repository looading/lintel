# 桌面崩溃可观测接入

启用 `lintel-framework` 的 `crash-reports` feature，在应用最外层 builder 调一次 `.crash_reports(config)`。单窗口、多窗口、WebView 和底层 AppBuilder 共用该配置。仅启用 Cargo feature 不会自动安装 panic hook、收集网页错误、记录会话或联网。

```rust
use lintel::crash::{CrashConfig, PanicAction};
use lintel::crash_reports::{CrashReportsConfig, FatalCapture, UploadMode, UploadTarget};

let mut config = CrashReportsConfig::new(app_id, version, app_data.join("queue"));
config.fatal_capture = FatalCapture::Native(CrashConfig::new(app_data.join("dumps"), crash_helper));
config.panic_action = Some(PanicAction::Continue);
config.track_sessions = true;
config.capture_javascript = true; // 仅对 WebView builder 有效
config.uploader = Some(uploader); // 与宿主版本匹配、包内实际运行时绝对路径
config.reports.upload = Some(UploadTarget::new(https_receiver)
    .with_bearer_token(ingest_token, 1)
    .with_structured_events());
// 只在应用获得相应授权时开启；默认是 ManualOnly。
config.reports.policy.mode = UploadMode::Automatic;
config.reports.policy.include_structured_events = true;
```

原生包使用 `--crash-reporter --crash-uploader PATH`。在已支持的 macOS CEF 包中，用 `FatalCapture::Cef(private_dir)` 和 `--cef-crash-reports` 替代宿主原生捕获；两种致命处理器互斥。Mojo worker 仍须自行安装 reporter。新的会话统计以宿主为单位，不为 helper、worker 或转发后退出的第二实例增加分母。独立运行示例见 [crash_reports.rs](../examples/crash_reports.rs)，`--observability` 选择文本故障和会话。相同接收端已保存的策略优先，运行中更改授权应调用 `set_upload_policy`。

**Panic 和 JS。** `Continue` 同步落一份私有、有界的 panic JSON；即使调用方随后 `catch_unwind` 或 Tokio 将 panic 转为任务错误，也能在下次收集时进入报告队列。原有 hook（含 diagnostics）仍被调用。Rust 的 hook 在正常的 abort/unwind panic runtime 之前运行；直接调用 `abort()` 不触发 Rust hook。只有明确接受“任一线程 panic 就结束整个宿主”的应用才选择 `PanicAction::Abort`，同时配置原生或 CEF 致命捕获。不能依赖 Rust hook 在栈溢出、OOM 或强杀时执行。保留应用原来的 panic profile 即可。

WebView 在文档开始时注册 `error`、`unhandledrejection` 监听，不覆盖网页现有回调。已有命令权限表的窗口需给相应主体授予 `__lintel.js_error`。来源、主 frame、页面代次、命令额度及取消均沿用原桥。只发送有界的消息、类别和行列；不遍历 rejection 对象、不发送 URL/DOM。宿主每分钟最多接收 30 条；页面报错不会生成假 dump，也不等于 renderer 进程退出。Panic 的消息、源码位置和栈以及 JS 消息可能包含业务数据；启用之前审查错误消息来源。诊断日志的脱敏配置不自动作用于该独立队列。

**会话率。** `CrashReports::session_counts(from_ms, until_ms, version)` 按 UTC 毫秒的半开区间和启动时的版本汇总。每次受监控的宿主启动持久化一个随机 ID。区分 `clean`、`returned_error`、`unwound`、`unfinished`、`confirmed_crashes`。只有与该会话的原生宿主报告目录精确匹配、且已完成并通过校验的致命 dump，才确认一次宿主崩溃。重复导入、JS 错误、手工快照、worker 或 renderer 故障均不增加分子。未完成可能是正在运行、强杀或断电；不将其全部推定为崩溃。CEF Crashpad 暂无等价的宿主会话关联，不用 renderer dump 推算宿主崩溃率。

`confirmed_crash_rate()` 返回 `confirmed_crashes / starts`（0–1）；没有启动时返回 `None`。这是可确认的下界，漏采、会话窗口外或未上传的报告会使远端数值偏低。会话明细按队列保留期的两倍保留；正文受已有字节配额约束，满额时本地会话计数优先。平台应按 `(application_id, session_id)` 去重，按启动日归属，允许致命报告先于启动事件到达。

**与自建接收端对接。**

| 请求 | 载荷 |
|---|---|
| 原有 fatal / manual_snapshot | HTTPS multipart/form-data，`metadata` JSON 文本和 `dump` 二进制文件；关联成功的宿主报告可在 metadata 中带 `session_id`。 |
| 显式协商的 rust_panic / javascript_error / session | 同一 HTTPS 地址，Content-Type: application/json，形如 `{"schema_version":1,"metadata":{...},"event":{...}}`。无 dump。 |

两条路径共用 `Idempotency-Key = hex(SHA256(UTF8(application_id) + NUL + UTF8(report_id)))`、凭据、独立 uploader、持久队列、撤销授权及重试。接收端持久化后返回 2xx 和 `{"schema_version":1,"report_id":"原UUID","receipt_id":"稳定回执"}`；同 ID 内容变化返回 409。原接收端可以继续只收 minidump：不调用 `with_structured_events()` 即可。旧版 Automatic 策略不会自动上传新增的文本事件。支持受限的 `with_header("X-Tenant-Id", value, generation)?`、`X-Api-Key`、`X-Lintel-*`；凭据轮换时递增 generation，不允许覆盖 Content-Type、Authorization、Host 或幂等键。

如果接收端是 Flask 版 lintel-observe，在现有 `create_app(cfg)` **之后、开始服务之前**注册[适配器](../examples/lintel_observe_receiver.py)：

```python
from observatory.store import db
from lintel_observe_receiver import install
install(app, lambda: db(cfg, True))
```

它沿用原路由的鉴权；minidump 继续进入原平台处理器，文本进入 `lintel_text_reports`，会话进入 `lintel_host_sessions`。部署方应给这两张表设置对应的访问权限和留存期。可在平台的 Python 环境执行 `python examples/check_observe_receiver.py /path/to/lintel-observe` 验证。需要写入已有仪表盘时，由**服务端**按日汇总后提交其管理接口；不要把管理令牌放入桌面应用，也不要用单台设备的计数覆盖全量。聚合示例：

```sql
SELECT app, date(started / 1000, 'unixepoch') AS day,
       count(*) AS sessions, sum(crashed) AS crashed_sessions
FROM lintel_host_sessions WHERE started IS NOT NULL GROUP BY app, day;
```

自建 Sentry 可以在接收端将原生报告转发到 minidump 接口，将文本映射为 event，再把持久回执返给客户端。Sentry DSN 或 GlitchTip event URL 不能直接当成 Lintel 回执接收端；不需要在宿主同时安装第二个 native crash handler。

**发布符号。** 框架工作区、独立 crash 工具、CLI 以及新生成应用的 release profile 使用 `debug=2`、`split-debuginfo="packed"`、`strip="none"`。已有消费方须在自己的 **workspace 根**设置这三个字段；依赖库的 profile 不会继承。CI 保存同一次构建的应用、动态库和各个进程的符号；第三方 CEF/系统模块需要对应供应方符号。版本号仅用于索引，匹配以模块 debug ID 为准。

- macOS：在 strip、签名及打包前归档每个 Mach-O 的 `.dSYM`；用 `xcrun dwarfdump --uuid App App.dSYM` 逐架构核对 UUID。只有对象文件的构建须在仍有对象时运行 `dsymutil`。`unpacked` 不保证有可独立归档的 dSYM。
- Windows MSVC：归档同一次链接产生的 EXE/DLL 和 PDB，用 `llvm-readobj --coff-debug-directory App.exe` 与 `llvm-pdbutil dump -summary App.pdb` 核对 GUID 和 age。不可用同名 PDB 替代。
- Linux：归档 ELF 和生成的独立 DWARF 文件，核对 ELF build ID；如采用单文件 DWARF，可在发布流程分离 debug 文件后再 strip 客户端副本。

符号放在私有制品库，不随客户端上传。可用 `sentry-cli debug-files upload --org ORG --project PROJECT <符号目录>` 上传到自建 Sentry；自建处理器则使用它支持的符号格式。上线门槛是用同一份 release 成品产生的报告还原到预期函数和源码行，并在每个目标 OS/架构分别验收。
