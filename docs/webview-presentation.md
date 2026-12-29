# WebView 呈现和回退

原生呈现适用于独占窗口客户区的 CEF 页面。macOS 使用子 NSView；使用官方 bootstrap 的 Windows 项目可试用子 HWND：

```rust
lintel::webview_app()
    .local_page(include_str!("index.html"))
    .native_full_page("main")
    .run(env!("CARGO_PKG_VERSION"))
```

也可给 `.window("detail", …)` 指定 `.native_full_page("detail")`。每个标签独立选择，可用于本地页或已批准的远程 `main` 页；重开保留呈现策略、生成新的浏览器和桥会话。未知标签或不支持的平台会显式报错。移除这一个配置即可恢复 OSR，无需更换浏览器、页面或桥命令。

| 需求 | 选择 |
|---|---|
| 普通表单、文档或视频占满一个窗口 | 原生子窗口。不创建 OSR render handler，输入、滚动和 IME 交给 CEF。 |
| 在网页前后交错绘制 Iced 控件、透明合成、或用 Iced 截取网页像素 | OSR（默认）。原生模式的 `WebviewWindows::screenshot` 明确返回错误，不会拿一张只有宿主背景的图当成结果。 |
| 远程页面与桥能力 | 两种模式使用同一个 request context / navigation policy / bridge。呈现方式不会增加页面权限。 |

macOS OSR 每次重新打开 CEF IOSurface，复制到相同格式的宿主纹理，等待读取源的 GPU 提交完成才返回。目标、目标 view 和全幅绑定组可复用，设备或格式切换时重建。CPU OSR 的 `OnPaint` 仍接收完整 BGRA；只在有可信底图时按矩形上传。首帧、丢弃/拒绝后的帧、resize、DPI 变化或新目标会全量重建。主画面和 popup 不共享目标。超过 8 个矩形、总覆盖大于半幅或元数据不合法时做一次全量上传。纯软件渲染保留完整不可变快照，但移除了额外的整图 clone。

在启动应用前设置以下开关，所有 OSR 窗口在本进程中遵循同一选择：

| 开关 | 用途 |
|---|---|
| `LINTEL_CEF_OSR_COMPAT=1` | Metal 改用缓存的 BGRA blitter；CPU 改为完整上传。可用于灰度回退或 A/B，不会关闭同步保护。 |
| `LINTEL_CEF_OSR_CPU=1` | macOS 上创建非共享纹理 OSR 浏览器；Iced 自身仍可用 GPU。Windows 本就走 CPU 交帧。原生子视图不受影响。 |
| `LINTEL_UI_PERF=1` | `cef_metal_copy`、`cef_metal_blit`、`cef_cpu_full_upload`、`cef_cpu_dirty_upload` 是完成路径的进程级计数；按浏览器耗时见 `webview_paint` / `webview_gpu_poll`。计数器并发争用时可能漏采，不是显示 FPS。 |

原生启动失败通过 `WebviewWindowEvent::OpenFailed` 报告。直接穷举低层 `CefMessage` / `CefAction` 的调用方需处理新的 `CreationFailed`；普通 facade 应用无需修改。Windows 的共享 GPU 传输没有在此版本启用，见[单独的互操作研究](windows-osr-shared-texture.md)。

**macOS 实机对照。** 用真实同版 SDK 构建 `cargo build --release --features public-cef --example native_full_page`，再 `lintel bundle --executable target/release/examples/native_full_page --name "Lintel WebView Pilot" --id dev.lintel.fullpage --cef-path "$CEF_PATH"`。普通启动可输入并与 Rust 交互；`--osr` 运行同一页面的 OSR 对照。测试时向包内主程序传 `--smoke`，会检查子视图层级、两次视口尺寸、Unicode 桥、关闭和重开；OSR 模式另外回读独立红/蓝标记，更新左标记后校验右侧未被覆盖。

## Windows 实机对照

普通 `windows-webview` starter 默认使用 CPU OSR；准备好[官方 bootstrap 与 SDK 布局](../templates/windows-webview/WINDOWS-CEF.md)后，传 `--native-full-page` 可在同一页面试用原生模式。父 HWND 由 Iced 持有，子 HWND 属于 CEF UI 线程。创建等页面请求上下文就绪后进行；resize、DPI 变化都会重新读取父窗口客户区大小。原生模式不需要打开 Windows OSR 的共享纹理。

框架仓库另有[可自动核对的示例 DLL](../examples/windows_cef_entry.rs)，与 macOS 使用[同一测试页面](../examples/native_full_page/index.html)。在 Windows 用对应架构的真实 SDK 和 MSVC 构建：

```powershell
$env:CEF_PATH = 'C:\verified-sdk\cef'
cargo build --locked --release --features public-cef --example windows_cef_entry --target x86_64-pc-windows-msvc
```

把 `target\x86_64-pc-windows-msvc\release\examples\windows_cef_entry.dll` 作为测试布局中的 `App.dll`，`App.exe` 必须是配套官方 bootstrap。此对照示例默认选择原生模式，`--osr` 选择 CPU OSR。在有桌面会话的机器分别执行：

```powershell
foreach ($mode in @('--smoke', '--smoke --osr')) {
  $p = Start-Process 'C:\verified-pilot\App.exe' -ArgumentList $mode -PassThru
  if (-not $p.WaitForExit(60000)) { throw "Pilot timed out: $mode (PID $($p.Id))" }
  if ($p.ExitCode -ne 0) { throw "Pilot failed: $mode, exit $($p.ExitCode)" }
}
```

原生对照检查 `CefBrowserWindow` 是本进程宿主的直接子窗口、页面尺寸随客户区变化、Unicode 命令有回复、Iced 截图返回明确错误，以及关闭后以新实例重开。OSR 对照要求没有该子 HWND，并验证左右色块的实际截图。还需手工验收跨不同 DPI 显示器移动、中文 IME 候选窗、最小化恢复和原生关闭按钮。API-only 编译和独立 HWND 测试均不验证 CEF 加载或子进程沙箱；Windows CEF 打包仍未开放。

目前 `x86_64-pc-windows-msvc` 和 `aarch64-pc-windows-msvc` 已通过示例 DLL 的 API-only 交叉检查。32 位 `i686-pc-windows-msvc` 卡在锁定的 `cef-rs`：生成绑定缺少包装宏，且若干回调的 `stdcall` 与 `C` ABI 不匹配。该限制针对 CEF 应用，与 windows32 SDK 归档校验和普通原生应用的 PE 打包能力分别记录。
