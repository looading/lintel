// 只供验收脚本启动：独立用户目录、回环地址、空白测试渲染进程。
const { app, BrowserWindow, crashReporter } = require("electron");
const path = require("node:path");
const os = require("node:os");
const dir = process.env.OBS_PROBE_DIR;
const url = new URL(process.env.OBS_PROBE_URL);
if (
  !dir ||
  !path.resolve(dir).startsWith(path.resolve(os.tmpdir()) + path.sep) ||
  url.hostname !== "127.0.0.1" ||
  url.protocol !== "http:"
)
  throw Error("验收程序仅可使用临时目录和回环接收端");
app.setPath("userData", path.join(dir, "profile"));
app.setPath("crashDumps", path.join(dir, "dumps"));
const replay = process.env.OBS_PROBE_REPLAY === "1";
if (replay)
  require("node:fs").writeFileSync(
    path.join(dir, "fields.json"),
    JSON.stringify({
      prod: "Electron",
      ver: process.versions.electron,
      _version: app.getVersion(),
      _productName: "Observe Electron Probe",
      platform: process.platform,
      process_type: process.env.OBS_PROBE_ROLE,
    }),
  );
crashReporter.start({
  submitURL: url.href,
  productName: "Observe Electron Probe",
  uploadToServer: !replay,
  ignoreSystemCrashHandler: true,
  rateLimit: false,
});
app.disableHardwareAcceleration();
let win;
app.whenReady().then(async () => {
  if (process.env.OBS_PROBE_ROLE === "browser") {
    // 只在这个临时测试应用自身的主进程触发官方诊断接口。
    process.crash();
    return;
  }
  win = new BrowserWindow({ show: false, webPreferences: { sandbox: true } });
  await win.loadURL("about:blank");
  win.webContents.once("render-process-gone", () => app.quit());
  win.webContents.forcefullyCrashRenderer();
});
setTimeout(() => app.quit(), 75000).unref();
