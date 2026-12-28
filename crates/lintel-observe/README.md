# Lintel Observe

Lintel 大仓内的 Rust 崩溃观测服务。与同仓上传器保持协议兼容，也接收 Electron、Crashpad 和 Breakpad 的原生 minidump。这个 crate 与 `lintel-cli`、`lintel-crash-reports` 一样使用独立 Cargo.lock，不把桌面 SDK、CEF 或窗口系统引入服务器。服务、看板渲染、AI、符号处理、演示数据和维护命令均用 Rust；浏览器不运行应用 JavaScript。

## 运行

在大仓根目录执行：

```sh
cargo run --locked --manifest-path crates/lintel-observe/Cargo.toml -- serve
```

打开 <http://127.0.0.1:8787/>。默认绑定回环地址、数据保存在启动目录的 `var/`。真实转储请设 `OBS_DATA` 指向仓库以外的私有持久目录。另开终端从同一目录运行同一命令，把 `serve` 换为 `demo`，即可通过 HTTP 写入三组可重复演示数据、匹配符号和会话分母。看板支持按应用、时间窗口查看崩溃率、每日趋势、版本、平台、架构、机型和进程分布，查看告警、堆栈、登记或撤下符号、重试解析以及分诊。

## 客户端

| 接口 | 载荷与回执 |
|---|---|
| `POST /v1/crashes` | lintel HTTPS multipart：文本字段 metadata，文件字段 dump；或客户端显式协商的 JSON 结构化事件。Idempotency-Key 是 hex(SHA256(application_id + NUL + report_id))；首次 201，同内容重传 200，内容冲突 409。JSON 回执含 schema_version=1、原 report_id、稳定 receipt_id。 |
| `POST /v1/minidumps/<路由>` | Electron crashReporter 和通用 Crashpad/Breakpad HTTP sender：文件字段 upload_file_minidump，支持整个 multipart 的 gzip 和明文。成功一律 200，正文恰好 16 个十六进制字符，可用它查询报告。 |
| `POST /api/sessions` | 管理侧按应用、UTC 日覆盖完整计数：`{"application_id":"com.example.studio","day":"2026-12-28","sessions":100,"crashed_sessions":2}`。不按事件数量估算会话分母。 |

详见[大仓客户端配置](../../docs/crash-observability.md)。对于 rust_panic、javascript_error、session JSON 事件，复用同一鉴权、幂等与回执，文本不伪装成 dump。宿主 native-host 致命报告可先于含 started_at_unix_ms 的 session 事件到达：按 (app,session_id) 去重、按启动日归属。已有外部会话汇总时，该应用该天以完整汇总为准，不与宿主计数重复相加。手动快照、renderer 退出及 JS 异常不推算成宿主会话崩溃。

Electron 主进程示例（本机未启用令牌时）：

```js
const { crashReporter } = require('electron');
crashReporter.start({ submitURL: 'http://127.0.0.1:8787/v1/minidumps/com.example.studio' });
```

线上改为 `https://<域名>/v1/minidumps/<该应用的写入路由>`。设置 `OBS_MINIDUMP_KEYS='{"com.example.studio":"<独立随机路由密钥>"}'`，密钥限 24–128 个 URL 安全字符；每应用独立，不得使用管理或 lintel 上传令牌。未登记路由返回 404。提交 URL 随应用分发，仅赋予写入能力，代理日志应隐藏路径。相同应用、相同 dump 内容只收一次，首次元数据保留；安装 guid 不作为报告 ID。Electron 的 _version 是应用版本、ver 是运行时版本，browser、renderer、GPU 和 utility 等分开分诊。普通 Electron JS 异常不会自动生成原生 dump。

## 符号、AI 和告警

在发布 CI 中归档同次构建的符号，通过控制台或管理 API 登记。接受 Breakpad .sym、Mach-O/dSYM 的 DWARF 文件、含一个 DWARF 对象的 dSYM ZIP、PDB、ELF .debug。按模块 Debug ID（PDB 含 age）匹配，不按文件名或产品版本猜测。单 dump ≤64 MiB、单符号文件 ≤256 MiB。新符号触发该应用保有原件的报告重算；同 ID 不同符号返回 409。后台以限时、清空环境的子进程运行 minidump-processor 和 symbolic，输出最多 32 个线程、各 100 帧。没有符号时保留模块及相对偏移；栈不完整时不会补造帧。

```sh
curl --fail-with-body -H "Authorization: Bearer $OBS_ADMIN_TOKEN" \
  -F application_id=com.example.studio -F 'file=@Desktop.app.dSYM/Contents/Resources/DWARF/Desktop' \
  "https://$OBS_DOMAIN/api/symbols"
```

分析助手先用参数化查询检索证据。支持天数、平台、后端、进程、应用版本、Electron 运行时版本和加引号的函数名。选择问题簇可生成带代表报告、源码帧、原因假设及建议负责人的摘要。配置 `OPENAI_BASE_URL`（含 /v1）、`OPENAI_MODEL`、`OPENAI_API_KEY` 后，按需调用兼容 chat/completions 的接口。仅传问题和有限的索引证据，不传原始转储或寄存器；无 key、超时或坏响应均回退本地规则。远端模型须 HTTPS，回环测试模型允许 HTTP。

每 10 秒按应用评估一小时致命报告数（`OBS_BURST_COUNT`，默认 5）及当日会话崩溃率（`OBS_MIN_SESSIONS` 默认 100、`OBS_SESSION_RATE_PCT` 默认 2%）。持续超阈值只开一条告警，恢复后关闭。可轮询 GET /api/alerts?state=open 接入通知系统。机型缺失显示“未知”，无分母不显示 0%。

## 部署与 API

将以下 Compose 配置保存在源码目录外的私有文件中，例如 `~/.config/lintel-observe/production.env`（权限 `0600`）。设置域名，并给管理和上传各填一个不同的至少 24 字符随机令牌；其余可选项按需填写。

```dotenv
OBS_DOMAIN=crash.example.com
OBS_ADMIN_TOKEN=
OBS_INGEST_TOKEN=
OBS_MINIDUMP_KEYS=
OPENAI_API_KEY=
OPENAI_BASE_URL=https://api.openai.com/v1
OPENAI_MODEL=gpt-4o-mini
OBS_BURST_COUNT=5
OBS_SESSION_RATE_PCT=2
OBS_MIN_SESSIONS=100
```

准备好 DNS 与 80/443 入站后，在本目录运行 `docker compose --env-file ~/.config/lintel-observe/production.env up --build -d`。Caddy 提供 HTTPS；运行镜像只含服务二进制、系统库和证书，无 Python、Node 或 Rust 编译器。以非 root 运行，数据卷挂载 /data。已有部署要沿用原 Compose project 名（或显式挂载原卷），避免创建空卷。不要执行 down -v。原生服务环境变量 `OBS_HOST`、`OBS_PORT` 控制监听，默认 127.0.0.1:8787；本地执行 Cargo 不自动读取 .env。

线上**看板**的 HTTP Basic 用户名 `observe`、密码为管理令牌；只经 HTTPS 使用。所有 `/api/` 路由用 `Authorization: Bearer <管理令牌>`，lintel 摄取使用独立的上传令牌，桌面端不应持有管理令牌。网页表单写入要求同源 Origin。此单节点版本面向同一组织，不提供租户间管理权限隔离。

| 管理 API | 用途 |
|---|---|
| GET /healthz（免鉴权） | 服务与数据库健康 |
| GET /api/overview?app=…&days=7 | 看板（1–90 天），队列、处理失败、问题簇与每日指标 |
| GET /api/reports/{receipt}；POST /api/reports/{receipt}/retry | 报告详情与重试 |
| GET /api/groups/{fp}；POST /api/ai/groups/{fp} | 该簇全历史样本、分诊证据 |
| POST /api/ai/query | JSON：question、可选 app、days |
| GET/POST /api/symbols；DELETE /api/symbols/{debug_id}?app=… | 列举、登记、撤下符号 |
| GET /api/alerts?state=open 或 all | 触发中或历史告警 |

## 从旧服务切换

1. 停止旧服务，整体备份原数据目录（observe.db、存在时的 WAL/SHM、symbols/）。不要把一份活库分开拷贝，也不要让两个服务同时写同一目录。
2. 指向同一个 `OBS_DATA` 启动 Rust 服务，沿用原令牌和 `OBS_MINIDUMP_KEYS`。兼容原 SQLite 表、符号目录、gzip 报告 UUID 与堆栈指纹，不需导出重导。已有 Flask 适配器的两张结构化事件表也能直接读取。新服务与旧服务使用同一 service.lock。
3. 用原回执查询，并重传一份已送达样本。回执和计数应保持不变。需要回退时，停 Rust 服务、恢复备份和旧部署。历史 dump 与密钥不要放入 Git。

停服务后用 `lintel-observe prune --keep-days 30` 预览，添加 `--apply` 才回收过期原始 BLOB 和未引用符号包、执行 VACUUM。保留历史回执、摘要和已解析的栈，跳过队列中及其他新报告仍引用的原件。原件回收后不能重算，重传仍得到旧回执。保护数据卷和备份。

## 开发与验证

在本目录 `cargo fmt --all --check`、`cargo test --locked --all-targets`。大仓 independent/ci-matrix 对支持的服务端 OS 执行同一套测试。macOS / Linux 是部署目标，Docker 支持 Linux。测试使用临时目录、回环 HTTP 和本地模型替身，不需要外部模型凭据。HTTPS 证书签发、真实模型可用性由部署环境验收。

默认集成测试覆盖上传、幂等、重启、补符号重算、分诊、鉴权、回收、会话和告警开关。在 macOS 还用 clang、dsymutil 和工具链附带的 rust-lld 实际编译 dSYM、PDB、ELF 文件，走 HTTP 登记后校验源码行。

以下为按需运行的独立验收；测试驱动均为 Rust，`fixtures/electron/main.cjs` 仅用于调用 Electron 官方客户端 API，不随服务部署：

- `OBS_V1_FIXTURE=/path/to/old-demo-data cargo test --locked --test http replay_previous_deployment -- --ignored --nocapture`。使用旧版本默认演示数据；只读打开原库，复制数据库与符号至临时目录，检查重传回执及重算指纹。
- `OBS_ELECTRON_BIN=/path/to/Electron OBS_PROBE_ROLE=renderer cargo test --locked --test http real_electron -- --ignored --nocapture`。只启动临时演示应用；直接模式依赖宿主 Crashpad 能够送达。添加 `OBS_ELECTRON_REPLAY=1` 可关闭原生自动上传，经 HTTP 回放该进程实际生成的转储。主进程选择 `OBS_PROBE_ROLE=browser`。
- macOS：先 `cargo build --locked --manifest-path fixtures/macos-snapshot/Cargo.toml`，将 `OBS_MACOS_PROBE` 指向生成的可执行文件，`OBS_MACOS_DWARF` 指向匹配 UUID 的 dSYM 内 DWARF 文件，再执行 `cargo test --locked --test http real_macos_snapshot -- --ignored --nocapture`。测试只采集该样本自身，断言恢复到 capture_own_snapshot 的源码行。
