# 可观测指标体系

Lintel 的可观测性以“本地、有界、隐私优先”为默认原则：指标用于发现卡顿、背压、任务泄漏和生命周期回归，默认只写入本机诊断目录；不连接模型服务、不发送网络遥测、不记录请求内容。应用若需要远端收集，应通过自有服务和显式授权的导出层实现。

## 1. 指标分层

| 层级 | 关键指标 | 当前状态 |
|---|---|---|
| 启动与退出 | 启动时间、插件启动失败/回滚、退出码、重启、shutdown 等待 | 日志与诊断事件已有；结构化耗时指标为后续阶段 |
| UI 渲染与交互 | update/view/event loop/CEF pump/帧到达/消费/上屏耗时、p50/p95/p99、慢样本数、丢弃样本数 | 已采集，`lintel::iced::ui_perf` |
| 队列与背压 | 程序命令队列、主线程任务队列、桌面事件溢出、激活队列、WebView 桥接槽位 | 程序命令、主线程任务、桌面事件溢出已采集；其余后续接入 |
| 任务生命周期 | 按 Application/Window/Page 统计 active、spawned、completed、cancelled、spawn_failed、cancel_requested | 已采集 |
| WebView/桥接 | 命令耗时、超时、拒绝、重复请求、在途请求槽位 | 静态计数器与 `bridge_command` 耗时已接入；槽位利用率后续可由 permit 包装补充 |
| 原生服务与多进程 | 桌面命令耗时、SQLite 串行队列、网络请求结果、进程重启/就绪耗时/退出码 | 进程监管聚合与 readiness 耗时已接入；桌面/SQLite/网络仍以日志为主 |
| 可靠性 | panic、UI 心跳超时、日志轮转、导出大小、崩溃报告导入/上传状态 | 已有本地日志/报告，部分计数待统一 |
| 构建与 CI | 各 workspace 测试耗时、测试数量、缓存命中、lint/格式、依赖边界、产物大小 | 本地 CI 与 GitHub Actions 已记录 |

指标标签只允许静态组件名、静态阶段、整数浏览器 ID、平台/架构/特性等低基数维度。`TaskScope::Page.page`、URL、JS 命令名、文件路径、token、请求体和剪贴板内容不得进入指标标签。

## 2. UI 性能指标

`lintel::iced::ui_perf` 在启用后记录以下指标：

| `kind` | 含义 | 慢样本阈值 |
|---|---|---:|
| `update` | 业务 `update` 执行 | 48 ms |
| `view` | 业务 `view` 构建 | 32 ms |
| `event_loop_gap` | 事件循环活动间隔 | 100 ms |
| `event_loop_task` | 单个事件循环任务/iced 事件处理 | 48 ms |
| `cef_pump` | macOS CEF `do_message_loop_work` | 50 ms |
| `cef_frame_arrival` | CEF 帧到达间隔 | 32 ms |
| `cef_foreground_frame_arrival` | 前台 WebView 帧到达间隔 | 32 ms |
| `cef_frame_consume` | 帧消费耗时 | 32 ms |
| `webview_interaction_frame_to_present` | 交互后帧到上屏端到端耗时 | 32 ms |
| `webview_paint` | WebView 绘制阶段 | 16 ms |
| `webview_gpu_poll` | GPU 轮询阶段 | 16 ms |
| `business_stage` | 应用显式标记的业务阶段 | 48 ms |

每条聚合记录包含：

```json
{
  "kind": "update",
  "name": "app",
  "browser_id": null,
  "count": 120,
  "last_ms": 12.4,
  "min_ms": 0.8,
  "average_ms": 3.1,
  "p50_ms": 2.048,
  "p95_ms": 8.192,
  "p99_ms": 16.384,
  "max_ms": 47.0,
  "slow_count": 2
}
```

分位数使用固定指数桶估算（1 µs 到 16.7 s），不保存无限增长的样本集合。热路径只做非阻塞 `try_lock`：锁竞争或缓冲满时丢弃样本并增加 `dropped_samples`，绝不阻塞 UI。慢事件另存最近 30 条，快照只展示最近 10 条。

启用方式：

- 安装 `lintel::services::diagnostics(...)` 后，诊断插件会启用采集并写入诊断清单。
- 可通过 `LINTEL_UI_PERF=1` 启动，或使用 `ui_perf::set_enabled` / 外部控制开关。
- `lintel-runtime.yml` 中 `ui_perf_config.reporting` 目前仅保留配置解析；远端上报未启用，也不会默认产生网络连接。

## 3. 队列、任务与诊断清单

`Diagnostics::export(destination)` 写出私有诊断目录中的 `manifest.json`。当前 `observability_schema_version` 为 `1`，顶层包含：

- `entries`：UI 延迟聚合；
- `queues`：有界队列深度、容量和拒绝数；
- `queue_overflows`：按队列名累计的溢出事件数；
- `counters`：静态组件错误/生命周期计数；
- `tasks`：任务生命周期计数；
- `dropped_samples`、`performance_enabled`、版本、平台、架构和 uptime。

当前内置队列：

| 队列 | 容量 | 指标 |
|---|---:|---|
| `program_command_pending` | 256 | 回退 FIFO 深度、满队列拒绝数 |
| `main_task_queue` | 1024 | 主线程任务许可深度、满队列拒绝数 |
| `activation_inbox` | 64 | 启动完成前激活事件深度、满队列拒绝数 |
| `desktop_events` | 128（桌面运行时内部） | 已丢弃事件数，进入 `queue_overflows` |

WebView 桥接使用静态计数器和 `bridge_command` 业务阶段耗时，不记录 JS 命令名或请求 ID：

| 计数器 | 含义 |
|---|---|
| `bridge_admitted` | 已取得槽位并创建受管任务 |
| `bridge_completed` | 处理器返回成功 |
| `bridge_handler_error` | 处理器返回错误 |
| `bridge_timeout` | 超过宿主命令期限 |
| `bridge_cancelled` | 会话代次、关闭或等待注册期间取消 |
| `bridge_busy` | 64 个请求槽位耗尽或锁不可用 |
| `bridge_denied` | 来源主体未获得该命令授权 |
| `bridge_unknown_command` | 命令未注册 |
| `bridge_duplicate_request` | 同一请求 ID 重复 |
| `bridge_invalid_input` | 请求信封或载荷无效 |
| `bridge_spawn_failed` | 任务作用域拒绝启动 |
| `bridge_cancel_request` | 页面主动发送取消控制命令 |

`bridge_command` 记录从处理器开始执行到返回/超时的耗时；排队等待时间由槽位耗尽和任务队列指标间接反映。

多进程宿主通过 `ProcessHost::metrics()` 输出当前状态聚合和累计计数，包括 `ready/starting/backoff/failed/stopped` 数量、重启/尝试/健康失败总数、增删进程失败、监管轮询错误、事件广播数，以及 readiness 等待次数、超时和 p50/最大等待时间（平均/最大值）。进程身份和错误文本不进入指标。

任务指标按作用域类别计数，不记录页面字符串：

```json
"tasks": {
  "active_total": 2,
  "active_application": 1,
  "active_window": 1,
  "active_page": 0,
  "spawned": 12,
  "completed": 10,
  "cancelled": 1,
  "spawn_failed": 0,
  "cancel_requested": 1
}
```

诊断日志本身继续使用 JSONL 轮转（默认 2 MB × 3）、Unix `0700/0600` 权限和字段脱敏。指标只包含数值、静态名称和版本信息；不要把用户数据加入指标标签。

## 4. SLO 与告警建议

这些是优化目标，不是对所有平台的已验收结论；macOS 实机、Windows/Linux 目标检查和 CI 模型测试的边界见 [能力与验收](capabilities.md)。

| 信号 | 目标 | 异常/回归 |
|---|---|---|
| 60 Hz 帧预算 | 常规 update/view 不长期超过 16.7 ms | `view` p95 持续超过 32 ms 或 `update` p99 超过 48 ms |
| 交互响应 | 交互到上屏 p95 ≤ 32 ms | 连续慢事件或 p99 超过 32 ms |
| 事件循环 | gap p95 ≤ 50 ms | gap 超过 100 ms，或心跳超时 |
| CEF | pump p95 ≤ 16 ms | 单次 pump 超过 50 ms |
| 队列 | 深度低于容量 50% | 利用率 ≥ 80%、任何 rejection/overflow |
| 任务 | 窗口/页面关闭后 active 归零 | `spawn_failed > 0`、scope 关闭后 active 不下降 |
| 诊断采集 | 无样本丢弃 | `dropped_samples > 0` 表示采集器或消费侧需要扩容/降采样 |

队列拒绝和溢出是背压信号，应优先定位生产端高频回调、阻塞的主线程任务或窗口/页面未关闭；不要简单扩大容量来掩盖问题。

## 5. 本地分析

显式导出诊断包后，可用标准库脚本汇总：

```sh
python3 -I scripts/analyze-metrics.py /path/to/export/manifest.json
python3 -I scripts/analyze-metrics.py /path/to/export/manifest.json \
  --baseline /path/to/baseline/manifest.json
python3 -I scripts/analyze-metrics.py /path/to/export/manifest.json --strict
```

`--baseline` 按 `(kind, name, browser_id)` 比较 p95；当绝对增量至少 1 ms 且退化超过 20% 时报告回归。`--strict` 在阈值、背压或基线回归存在时返回非零，适合本地提交前检查或 CI 制品分析。脚本不联网、不读取日志正文，也不输出敏感字段。

可运行随附示例生成一份真实 manifest：

```sh
cargo run --features services --example metrics_export -- /tmp/lintel-metrics
python3 -I scripts/analyze-metrics.py /tmp/lintel-metrics/manifest.json
```

## 6. 持续优化闭环

1. **采集基线**：在固定场景下导出 `manifest.json`，保存为性能基线；基线必须记录应用版本、平台、特性开关和硬件/显示器刷新率。
2. **分析热点**：优先查看 `p99`、`max`、`slow_count`、队列拒绝/溢出和任务 active 泄漏，而不是只看平均值。
3. **定位阶段**：将慢样本关联到 `event_loop_task`、`business_stage`、WebView 帧阶段或主线程任务；热路径避免锁竞争和分配。
4. **小步修改**：每次只改变一个热点或背压策略，补充成功/边界/失败测试。
5. **回归对比**：用同一脚本比较修改前后 manifest；CI 保存测试耗时和失败制品，但不把无头 CI 的数值当作原生渲染验收。
6. **扩展指标**：新增指标必须使用静态、有界标签；热路径使用非阻塞更新；快照与导出保持有界。

## 7. 性能实验与真实帧 smoke

指标自身也需要避免成为热点。2026-12-28 在 macOS arm64、release profile 下，先在 `ui_perf` 中加入受控热路径基准：

```sh
cargo test --release -p lintel-lib-iced bench_record -- --ignored --nocapture
```

优化前，每个快样本也会调用一次 `Instant::now()`，但时间戳只在慢事件保留时使用。改为 `Option<Instant>`，仅在样本达到慢阈值时读取时钟。2,000,000 次 `record_update` 的三次中位数从 **19.93 ns/op**（23.49/19.93/19.87）降至 **6.38 ns/op**（12.77/6.28/6.38）。真实窗口 smoke 中慢事件仍正常保留，且 `dropped_samples = 0`。

另一个聚合锁实验（将 drain 与 Store 聚合合并到同一临界区）在微基准上略有收益，但真实 smoke 出现采样丢弃，因此已回退；UI 生产者只应竞争短的缓冲 drain 临界区。

真实原生窗口 smoke 使用 [`examples/performance_smoke.rs`](../examples/performance_smoke.rs)（3 秒、约 60Hz tick、自动导出并退出）：

```sh
cargo run --features services --example performance_smoke -- /tmp/lintel-perf-smoke
python3 -I scripts/analyze-metrics.py /tmp/lintel-perf-smoke/manifest.json
```

多次运行结果均为 `dropped_samples = 0`；稳态 `event_loop_gap` p95 为 16.384 ms，update/view 耗时低于 0.03 ms。启动阶段最大 gap 约 283–1095 ms（窗口/渲染器冷启动，不计入稳态帧结论）。该 smoke 是人工/桌面会话验证，不是无头 CI 断言；它证明当前简单原生窗口的稳态调度和业务 update/view 不在卡顿阈值内，但不能外推到复杂控件、WebView 或 Windows/Linux。

## 8. CI/CD 指标

本地入口为 `scripts/ci-local.sh`，GitHub Actions 工作流为 `.github/workflows/ci.yml`。CI 记录每个独立 workspace 的测试数量、耗时、缓存和失败日志制品；跨平台结果按“目标检查/模型测试”和“原生执行验收”分别表述。CEF、签名、公证和真实 GUI smoke 不进入普通 PR 必过门禁，除非配置了对应 SDK、缓存和平台 runner。
