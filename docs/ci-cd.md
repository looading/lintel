# 本地 CI 与 GitHub Actions

Lintel 的 CI 覆盖根包、13 个根 workspace 成员，以及下文列出的独立 crate。为了避免并发 Cargo 进程和错误的目标目录，本地与 CI 都按顺序执行，并在支持时使用 `--locked`。

## 本地入口

```sh
# 快速 PR 门禁：格式、文档链接、指标脚本、依赖边界和根包核心测试
scripts/ci-local.sh quick

# 三平台矩阵使用的完整回归集合
scripts/ci-local.sh ci-matrix

# 全部本地检查（含独立 crate 与平台特性）
scripts/ci-local.sh full
```

也可以按区域运行：

```sh
scripts/ci-local.sh fmt        # 只检查当前改动的 Rust 文件
scripts/ci-local.sh docs       # 检查文档相对链接
scripts/ci-local.sh tools      # 指标分析器、JS bridge、发布脚本自测
scripts/ci-local.sh boundary   # native/WebView 依赖边界
scripts/ci-local.sh root       # workspace 成员、agent、services 测试
scripts/ci-local.sh platform   # 根包桌面特性与 lintel-desktop
scripts/ci-local.sh cef        # macOS bridge 测试；Windows 仅检查 pilot DLL 的 CEF API
scripts/ci-local.sh perf-smoke # 真实窗口 3 秒并分析 manifest（需桌面会话）
scripts/ci-local.sh independent
scripts/ci-local.sh cli
scripts/ci-local.sh build
scripts/ci-local.sh process
```

`fmt` 模式只检查改动文件，不运行 `cargo fmt --all`：根图包含 `vendor/iced`，上游代码有独立格式风格，全量格式化会产生与本次改动无关的巨大 diff。需要全量格式化时，应显式只选择第一方包。

## 依赖与环境

- Rust：`rust-toolchain.toml` 固定的 `nightly-2026-04-01`。
- Python 3.10+：`lintel-process` 的 Mojom 生成器需要；发布资源脚本在 Python 3.11+ 上运行完整自测。
- Node 18+：运行 `scripts/test-bridge.mjs`；未安装时本地脚本会跳过并明确提示。
- Linux：需要 X11/Wayland、xkbcommon、ALSA/udev、D-Bus 等开发库；GitHub `ubuntu-24.04` runner 已在工作流中安装。
- macOS/Windows：`desktop` 特性使用各自原生后端；Linux 使用 `linux-desktop` / `lintel-desktop --features linux`。
- Windows 根包测试包含 `windows_native_child`：用隐藏的真实 HWND 检查父子/线程归属、调整大小和仅关闭子窗口，不依赖 CEF。矩阵另对 `windows_cef_entry` 做 `cef/dox` 类型检查；[真实 bootstrap 的对照步骤](webview-presentation.md#windows-实机对照)需要对应 SDK 和桌面会话。
- CEF、签名、公证和真实 GUI smoke 需要额外 SDK、缓存或密钥，不放入普通 PR 门禁。

## GitHub Actions

`.github/workflows/ci.yml` 包含两类任务：

1. **Fast gate（Ubuntu）**：格式、文档、指标分析器、JS bridge、发布脚本自测、依赖边界，以及第一方 workspace 成员和根包 agent/services 测试。`services` 测试同时编译 `performance_smoke` 示例；真实窗口仍由 `perf-smoke` 单独运行。
2. **Regression matrix（Ubuntu/macOS/Windows）**：顺序运行根包测试、平台特性和独立 workspace 测试。

缓存使用 `Swatinem/rust-cache`，分别覆盖根目录和所有独立 workspace 的 target 目录。缓存 key 包含固定工具链日期。快检失败时可从 `lintel-quick-failure-artifacts` 下载 `ci-quick.log`；矩阵日志见各作业的测试步骤。

## 独立 workspace

以下 crate 有自己的 `Cargo.lock`，修改其 manifest 后必须在对应目录更新 lock，并让 CI 继续使用 `--locked`：

- `crates/lintel-cli`
- `crates/lintel-build`（无独立 `[workspace]` 表，但作为独立包锁定）
- `crates/lintel-crash`
- `crates/lintel-crash-reports`
- `crates/lintel-desktop`
- `crates/lintel-desktop/native-platform`
- `crates/lintel-observe`（在 Linux 和 macOS 上测试）
- `crates/lintel-process`
- `crates/lintel-updater`

根 `Cargo.lock` 不覆盖这些独立 workspace。`lintel-cli` 的构建脚本还会校验 `crates/lintel-build/resources/source-map.json` 中的规范资源；修改 `llms.txt`、`AGENTS.md`、`lintel.project.json` 或模板后，需要运行：

```sh
python3 crates/lintel-cli/resources/prepare-release.py --sync
```

新增被文档或示例引用的文件时，还要把它加入 `crates/lintel-cli/resources/framework-sources.json`，否则 CLI 生成的框架源归档不会包含该文件。

## 性能与 GUI 验收边界

普通单元/模型测试和 Linux 目标检查不能替代真实桌面、CEF 渲染或 Windows 原生执行。需要时在已准备 CEF SDK 和 CMake/Ninja 的 macOS 环境运行：

```sh
scripts/macos.sh native --smoke
scripts/macos.sh webview --smoke
```

CI 的步骤耗时会显示在日志中；失败制品只保存诊断构建输出。性能基线应按 [可观测指标](observability.md) 在固定实机和场景中采集，不应把无头 runner 的测试耗时当作渲染帧指标。
