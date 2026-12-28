# WebView 呈现和回退

原生试点适用于 macOS 上独占客户区的 CEF 页面。例如：

```rust
lintel::webview_app()
    .local_page(include_str!("index.html"))
    .native_full_page("main")
    .run(env!("CARGO_PKG_VERSION"))
```

也可给 `.window("detail", …)` 指定 `.native_full_page("detail")`。每个标签独立选择，可用于本地页或已批准的远程 `main` 页；重开保留呈现策略、生成新的浏览器和桥会话。未知标签或不支持的平台会显式报错。移除这一个配置即可恢复 OSR，无需更换浏览器、页面或桥命令。

| 需求 | 选择 |
|---|---|
| 普通表单、文档或视频占满一个窗口 | 原生子 NSView。CEF 处理输入、滚动、IME 和子视图缩放，不创建 OSR render handler。 |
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

**运行试点。** 用真实同版 SDK 构建 `cargo build --release --features public-cef --example native_full_page`，再 `lintel bundle --executable target/release/examples/native_full_page --name "Lintel WebView Pilot" --id dev.lintel.fullpage --cef-path "$CEF_PATH"`。普通启动可输入并与 Rust 交互；`--osr` 运行同一页面的 OSR 对照。测试时向包内主程序传 `--smoke`，会检查子视图层级、两次视口尺寸、Unicode 桥、关闭和重开；OSR 模式另外回读独立红/蓝标记，更新左标记后校验右侧未被覆盖。日常启动不用测试参数。
