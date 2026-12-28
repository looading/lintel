(() => {
  // 文档起始注入与本地 <script src="lintel.js"> 可能各执行一次；幂等保证只安装一套。
  if (window.__lintelBridgeInstalled) return;
  Object.defineProperty(window, '__lintelBridgeInstalled', {
    value: true,
    configurable: true,
    writable: false,
  });

  const nativeInvoke = window.__rsAPI__;
  let sequence = 0;
  const pending = new Map();

  const commandError = value => {
    const message = typeof value === 'string' ? value : 'LINTEL_COMMAND_FAILED';
    const error = new Error(message);
    error.code = /^LINTEL_([A-Z_]+)/.exec(message)?.[1] ?? 'COMMAND_FAILED';
    return error;
  };

  const cancelNative = id => {
    try {
      nativeInvoke('__lintel.cancel', JSON.stringify({ id }), () => {}, () => {});
    } catch {}
  };

  const invoke = (command, input = null, { signal, timeoutMs = 15000 } = {}) => {
    if (!Number.isFinite(timeoutMs) || timeoutMs <= 0 || timeoutMs > 3600000) {
      return Promise.reject(commandError('LINTEL_INVALID_INPUT'));
    }
    if (typeof nativeInvoke !== 'function') {
      return Promise.reject(commandError('LINTEL_UNAVAILABLE'));
    }
    if (signal?.aborted) {
      return Promise.reject(commandError('LINTEL_CANCELLED'));
    }
    if (pending.size >= 64) {
      return Promise.reject(commandError('LINTEL_BUSY'));
    }
    const id = String(++sequence);
    let payload;
    try {
      payload = JSON.stringify({ __lintel: 'request-v1', id, input });
    } catch {
      return Promise.reject(commandError('LINTEL_INVALID_INPUT'));
    }
    return new Promise((resolve, reject) => {
      let settled = false;
      const finish = (succeeded, value) => {
        if (settled) return;
        settled = true;
        clearTimeout(timeout);
        signal?.removeEventListener('abort', abort);
        pending.delete(id);
        if (succeeded) resolve(value);
        else reject(commandError(value));
      };
      const abort = () => {
        cancelNative(id);
        finish(false, 'LINTEL_CANCELLED');
      };
      const timeout = setTimeout(() => {
        cancelNative(id);
        finish(false, 'LINTEL_TIMEOUT');
      }, timeoutMs);
      pending.set(id, abort);
      signal?.addEventListener('abort', abort, { once: true });
      try {
        nativeInvoke(command, payload, reply => {
          try {
            finish(true, JSON.parse(reply));
          } catch {
            finish(false, 'LINTEL_INVALID_RESPONSE');
          }
        }, error => finish(false, error));
      } catch (error) {
        finish(false, String(error));
      }
    });
  };

  // 保留应用自己的 onerror/onunhandledrejection。桥接失败只丢弃本条，不递归上报。
  const installErrorBridge = () => {
    if (typeof window.addEventListener !== 'function') return;
    let budget = 0, since = Date.now();
    const report = (kind, message, line, column) => {
      if (Date.now() - since >= 60000) { budget = 0; since = Date.now(); }
      if (++budget > 30) return;
      const coordinate = n => Number.isInteger(n) && n >= 0 && n <= 0xffffffff ? n : null;
      // 512 个 UTF-16 单元在接收端 2048 字节上限内；不读取 URL、DOM 或任意对象属性。
      const text = typeof message === 'string' ? message.slice(0, 512).replace(/[\uD800-\uDBFF]$/, '') : '(no message)';
      void invoke('__lintel.js_error', {kind, message:text, line:coordinate(line), column:coordinate(column)}).catch(() => {});
    };
    window.addEventListener('error', e => {
      if (typeof e.message === 'string') report('error', e.message, e.lineno, e.colno);
    });
    window.addEventListener('unhandledrejection', e => {
      try { report('unhandled_rejection', e.reason instanceof Error ? e.reason.message : e.reason); } catch {}
    });
  };
  /* lintel:enable-error-bridge */

  // ---- Rust -> JS 事件推送 -------------------------------------------------
  // Rust 通过 execute_javascript 调用 window.__lintelDispatch(event, payload)。
  // 页面侧用 lintel.on(event, cb) 订阅；回调只接收 payload。需要 Electron 风格
  // (event, payload) 或自定义事件入口的应用，可在自己的 document-start 脚本里适配。
  const eventListeners = new Map();

  const on = (event, callback) => {
    if (typeof event !== 'string' || typeof callback !== 'function') {
      return () => {};
    }
    let set = eventListeners.get(event);
    if (!set) {
      set = new Set();
      eventListeners.set(event, set);
    }
    set.add(callback);
    return () => {
      set.delete(callback);
      if (set.size === 0) eventListeners.delete(event);
    };
  };

  // 分发入口。单个监听者抛错不影响其它监听者（与 Electron 行为对齐）。
  window.__lintelDispatch = (event, payload) => {
    const set = eventListeners.get(event);
    if (!set) return;
    for (const callback of Array.from(set)) {
      try {
        callback(payload);
      } catch (error) {
        try {
          if (window.console && typeof window.console.error === 'function') {
            window.console.error('[lintel] event listener error for', event, error);
          }
        } catch {}
      }
    }
  };

  // Generic service proxy: `lintel.service('device').info(input)` calls the
  // registered `device.info` command. The Rust side registers methods with the
  // same `<namespace>.<method>` names, so services ride the normal transport
  // (permissions, timeout, cancellation). A method takes one JSON input.
  const service = namespace =>
    new Proxy(
      {},
      {
        get(_target, method) {
          if (typeof method !== 'string' || method === 'then') return undefined;
          return (input, options) =>
            invoke(`${namespace}.${method}`, input === undefined ? null : input, options);
        },
      },
    );

  if (typeof window.addEventListener === 'function') {
    window.addEventListener('pagehide', () => {
      for (const cancel of Array.from(pending.values())) cancel();
    });
  }
  Object.defineProperty(window, 'lintel', {
    value: Object.freeze({ invoke, on, service }),
    configurable: true,
    writable: true,
  });
})();
