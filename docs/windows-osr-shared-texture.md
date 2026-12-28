# Windows CEF OSR：共享纹理的接入决策

**结论：这一批 Windows 继续使用 CPU `OnPaint`，先受益于脏区上传。下一批建议在同适配器 DX12 机器上验证一条带显式复制和同步的 GPU 路径；不能只把 `shared_texture_enabled` 翻成 `true`。** 当前是源码与接口调研，没有 Windows GPU 实机耗时、画面或上线成功率。Mac 上 `OnPaint` 的结果能证明小区域上传节省字节，不能代替 Windows 跑分。

## 锁定版本中已经能确认的事

| 层 | 已核实的行为 | 对选型的影响 |
|---|---|---|
| Lintel | [Windows 窗口创建](../crates/lintel-iced-widgets/src/webview/instance.rs)固定关闭共享纹理；处理加速回调的实现由 `cfg(macos)` 限定。Iced 选中的后端不一定是 DX12。 | Windows 需要新建回调实现、探测后端、处理失败和重建。只改开关会失去正确的帧消费路径。 |
| CEF 143.0.14，`dd46a37` | [接口](https://github.com/chromiumembedded/cef/blob/dd46a37/include/cef_render_handler.h#L151-L174)只借出池内帧；[捕获实现](https://github.com/chromiumembedded/cef/blob/dd46a37/libcef/browser/osr/video_consumer_osr.cc#L89-L172)导出 DXGI handle 并在本层作用域结束后归还。官方 [cefclient](https://github.com/chromiumembedded/cef/blob/dd46a37/tests/cefclient/browser/osr_d3d11_win.cc#L571-L600)实际调用的是 `ID3D11Device1::OpenSharedResource1`。 | 确认 NT 共享句柄及适配器，回调内每帧重开。`DuplicateHandle` 或 COM 引用只延长对象存在，不冻结其下一帧内容。 |
| cef-rs，`348fef2` | [DX12 importer](https://github.com/tauri-apps/cef-rs/blob/348fef293fd48b053b6157cecc3e05c36d71d0ca/cef/src/osr_texture_import/d3d11.rs#L83-L136)调用 `OpenSharedHandle`，包装进 wgpu 时只声明 `TEXTURE_BINDING`；Vulkan 成功路径也是采样用途。失败可返回 [fallback](https://github.com/tauri-apps/cef-rs/blob/348fef293fd48b053b6157cecc3e05c36d71d0ca/cef/src/osr_texture_import/common.rs#L33-L69)，只创建新纹理，没有复制网页数据。 | `Ok(Texture)` 不是导入成功证明。不能照搬 Mac 的 `COPY_SRC` 检查，不能对只声明采样用途的源发 wgpu raw copy。需要显式返回真实结果。 |
| wgpu 28 / 驱动 | HAL 导入了资源并不等于已处理原生产队列的同步。D3D11 的 [CopyResource](https://learn.microsoft.com/en-us/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-copyresource) 是异步调用；D3D12 普通共享资源和[显式跨适配器共享堆](https://learn.microsoft.com/en-us/windows/win32/direct3d12/shared-heaps)也不是一种能力。 | 把适配器、资源用途、资源状态和读写完成分别验收。首批不做跨卡拷贝。 |

## 两条值得验证的路径

**先做 D3D11.1 参考桥。** 在 CEF 回调内用 [`GetSharedResourceAdapterLuid`](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_2/nf-dxgi1_2-idxgifactory2-getsharedresourceadapterluid)识别源适配器；与 Iced DX12 实际设备的 `GetAdapterLuid()` 对照。同卡建立 D3D11 设备，`OpenSharedResource1 → GetDesc → CopyResource`（或已验证底图上的 `CopySubresourceRegion`）写入宿主拥有、D3D12 可打开的 BGRA/RGBA 纹理。不要把 PCI 厂商/型号当成 LUID。对真实 `MiscFlags`/同步约定作检查，不能自行猜 keyed-mutex 的 key。宿主目标由两个 API 各打开一次、以槽位重用，CEF 源每帧重新打开。

**再比较 DX12 直接打开。** 若同卡、句柄种类和 `GetDesc()` 都匹配，直接将源用作 shader 输入，复用 blitter 写入宿主目标，这仍是一次 GPU 复制。要改成真正的 copy 命令，必须让 native 与 wgpu 的源用途、格式、尺寸、采样数和资源状态一致，并验证从外部生产者交接的初始/最终状态。若源有 D3D11 特有的同步约定而 DX12 路径不能履行，退回参考桥。两条路径共享同一个正确性探针；优先交付能在目标驱动上证明正确的一条，而不是 API 调用更少的一条。

**同步分三段，任一段缺失都可能出现偶发旧帧。**

1. 生产者 → 源读取：依据 CEF 回调的帧就绪语义和实际资源同步协议开始读取；如需 keyed mutex，按双方协议配对 acquire/release。不要把一次 `OpenSharedHandle` 成功视为就绪屏障。
2. 源读取 → 归还 CEF：拷贝提交后，在返回回调前证明 GPU 已读完借来的源，或证明生产者遵守等价的排他协议。参考实现可用 D3D11 fence 的 GPU `Signal` + 完成事件，旧设备仅在验证过的 query 路径上启用。`Flush()` 只促使提交。超时记录设备状态并停止新帧，不能把仍被 GPU 使用的 CEF 源当作已经释放。
3. 宿主写槽 → Iced 读取 → 再写槽：跨 D3D11/12 时使用可共享的 fence，由写队列 signal、读队列 wait；Iced 最后一次使用完成后该槽才可重写。若不能正确接入 wgpu 的队列所有权，先用受控同步的参考实现，别在 HAL 背后偷偷提交未申报的写入。主画面、popup 和设备代次分开；池满保留最后可信帧，无有效底图时全量恢复。

## 开关、回退和实机门槛

**可先复现上游参考线。** 准备匹配 CEF 143 的 Windows 版 `cefclient.exe`（从带测试客户端的匹配分发构建；Lintel 的 minimal 归档不等于自带此 EXE）。将[独立测试页](fixtures/windows-osr-probe.html)放到 `C:\osr\windows-osr-probe.html`。以下两次分别运行、退出后再跑下一次，固定同一机器、窗口尺寸和 60 fps；将 `#sparse` 改为 `#full` 重复：

```powershell
.\cefclient.exe --off-screen-rendering-enabled --off-screen-frame-rate=60 --url="file:///C:/osr/windows-osr-probe.html#sparse"
.\cefclient.exe --off-screen-rendering-enabled --shared-texture-enabled --off-screen-frame-rate=60 --url="file:///C:/osr/windows-osr-probe.html#sparse"
```

[参数定义](https://github.com/chromiumembedded/cef/blob/dd46a37/tests/shared/common/client_switches.cc#L22-L29)和[CEF 示例回调](https://github.com/chromiumembedded/cef/blob/dd46a37/tests/cefclient/browser/osr_render_handler_win_d3d11.cc#L188-L202)均对应锁定版本。色条从左至右为红/绿/蓝和白底 50% 红；画面左上用 16 个比特编码帧号，最低位在左。采集 trace 后核对可见帧号、通道和实际回调类型。上游参考线成功只证明这台机器上的 CEF/D3D11 交付可用，不能证明 Lintel/wgpu DX12 已接通。

**创建前探测。** 在隔离临时页面上渲染红/蓝/半透明测试图和递增帧号；除了打开资源，还要在**宿主合成输出**验证像素和次序。失败原因分别记作 `backend`、`adapter_mismatch`、`open_hresult`、`format`、`sync`、`pixel_mismatch` 或 `device_removed`。真实浏览器按探测结果选择 CPU/GPU。CEF 标志在 `CreateBrowser` 时决定，运行中导入失败不会自动切回 `OnPaint`；保留最后可信帧，在业务允许的时机重建 CPU 实例，避免静默丢表单。禁用表以驱动版本、适配器和后端为维度，不保存借来的句柄或原始像素。

| 实机对照 | 需取得的证据 |
|---|---|
| 同卡 Intel / AMD / NVIDIA，先 x64、1080p 和 4K | 对同页面、同帧率比较 CPU 全量、CPU 脏区、D3D11 桥、DX12 直接导入。记录真实适配器/后端、回调 P50/P95/P99、GPU copy 时间、UI 等待、上传有效字节、首个相关 displayed present、漏刷新、显存。取 GPUView/PresentMon trace，不把 submit 当 displayed。 |
| 双显卡笔电、外接屏换 GPU、RDP/WARP、非 DX12 后端 | 探测能拒绝或退回；不能出现黑帧、颜色错序、回调无限等待。在 RDP 中是否有硬件 GPU 以实机探测为准。 |
| 单色小块、满屏滚动/视频、同尺寸菜单 popup、125/150/200% DPI、隐藏/恢复、设备移除/重建 | 逐像素参照 CPU 完整帧；跳号或尺寸/格式切换全量重建；多窗口显存在固定槽位预算内稳定。 |

3840×2160 BGRA8 在 60 fps 下，一次单向全帧上传的逻辑像素数据约 **1.99 GB/s**；两个宿主槽就占 **63.28 MiB/视图**。小更新可能已经被 CPU 脏区路径解决，GPU 互操作的首要试点应是大面积滚动和视频。当前 Lintel 在 Windows 主显示器达到 4K 时上限为 30，先等帧率比较，再单独测试 60，不把调高上限记为复制收益。

**建议放量条件**：先跑通[官方 bootstrap 实机加载和沙箱验收](windows-cef-provenance.md)，再在各目标驱动上取得：共享路径 CPU 像素上传为零、颜色/帧序正确、无死锁、回退成功；重复采样证明目标业务的 P95 显示延迟或卡顿率优于本版本 CPU 脏区基线。纯小脏区场景如果变慢可继续保留 CPU。此文不改变 Windows 打包门槛、4K 帧率或默认传输。
