// Android 版 API 适配层：引擎（llama-server）由 App 自己内嵌并用 Java 拉起，
// 前端连 127.0.0.1:8080。全部同步定义，保证 app.js 注册回调时 window.api 已存在。
(function () {
  var EP = 'http://127.0.0.1:8080'
  var ALIVE = false

  function engineStatus() {
    try {
      return JSON.parse((window.AndroidApi && window.AndroidApi.engineStatus && window.AndroidApi.engineStatus()) || '{}')
    } catch (e) {
      return {}
    }
  }

  // ---- WebView 里 fetch 到 127.0.0.1 会被网络策略拦，走 Java 桥 ----
  window.__httpPending = {};
  window.__onHttpResult = function (id, res) {
    var cb = window.__httpPending[id];
    if (cb) { delete window.__httpPending[id]; cb(res || { error: 'empty' }) }
  };
  function hasBridge() {
    return !!(window.AndroidApi && window.AndroidApi.httpRequest)
  }
  function nativeHttp(path, bodyObj) {
    return new Promise(function (resolve, reject) {
      var id = 'q' + Date.now().toString(36) + Math.random().toString(36).slice(2, 7)
      var timer = setTimeout(function () {
        if (window.__httpPending[id]) { delete window.__httpPending[id]; reject(new Error('请求超时')) }
      }, 185000)
      window.__httpPending[id] = function (res) { clearTimeout(timer); resolve(res) }
      try {
        window.AndroidApi.httpRequest(id, path, bodyObj == null ? null : JSON.stringify(bodyObj))
      } catch (e) {
        clearTimeout(timer); delete window.__httpPending[id]; reject(e)
      }
    })
  }

  function probe() {
    if (hasBridge()) {
      return nativeHttp('/health', null).then(function (r) {
        ALIVE = !!(r && r.status && r.status < 500)
        return ALIVE
      }).catch(function () { ALIVE = false; return false })
    }
    return fetch(EP + '/health', { cache: 'no-store' })
      .then(function (r) { ALIVE = r.ok; return ALIVE })
      .catch(function () { ALIVE = false; return false })
  }

  function waitAlive(tries) {
    return probe().then(function (ok) {
      if (ok || tries <= 0) return ok
      return new Promise(function (r) { setTimeout(r, 1200) }).then(function () {
        return waitAlive(tries - 1)
      })
    })
  }

  window.api = {
    init: function () {
      var st = engineStatus()
      return probe().then(function (alive) {
        return {
          engine: st.installed ? '内嵌 llama.cpp @ 127.0.0.1:8080' : null,
          models: st.model
            ? [{ name: st.model, size: (st.size || 0), dir: 'files/models', path: 'local' }]
            : [],
          catalog: [],
          totalMemGB: 0,
          cpuThreads: 0,
          endpoint: EP
        }
      })
    },

    startEngine: function (opts) {
      opts = opts || {}
      if (window.AndroidApi && window.AndroidApi.engineStartOptions) {
        window.AndroidApi.engineStartOptions(Number(opts.ctx) || 4096, Number(opts.ngl) || 0, Number(opts.threads) || 0)
      } else if (window.AndroidApi && window.AndroidApi.engineStart) {
        window.AndroidApi.engineStart()
      }
      return waitAlive(28).then(function (alive) {
        if (!alive) {
          var st = engineStatus()
          var lg = ''
          try { lg = (window.AndroidApi && window.AndroidApi.engineLog) ? window.AndroidApi.engineLog() : '' } catch (e) { }
          var mi = null
          try { mi = (window.AndroidApi && window.AndroidApi.modelInfo) ? JSON.parse(window.AndroidApi.modelInfo()) : null } catch (e) { }
          var head = mi && !mi.none
            ? ('文件头：' + mi.magic + ' / v' + mi.version + ' / ' + mi.tensors + ' tensors / ' + (mi.size / 1048576).toFixed(0) + 'MB')
            : '没有模型文件'
          var tail = lg ? lg.trim().split('\n').slice(-15).join(' | ') : ''
          throw new Error(
            (st.installed
              ? '引擎起不来：等了约 35 秒，8080 端口还是没响应。'
              : '引擎没解压成功，重装一次 APK 试试。') +
            ' ' + head + '.' +
            (tail ? ' 日志：' + tail : ' 没有日志输出，进程可能压根没启动。')
          )
        }
        return { endpoint: EP }
      })
    },

    stopEngine: function () { return Promise.resolve() },
    downloadModel: function () { return Promise.reject(new Error('Android 版请在 Termux 里下载模型（仓库里的 download-models.sh）')) },
    pickGguf: function () {
      return new Promise(function (resolve) {
        if (!window.AndroidApi || !window.AndroidApi.pickGguf) return resolve({ error: '这个版本不支持选择文件' })
        window.__onModelUri = function (r) { resolve(typeof r === 'string' ? JSON.parse(r) : (r || {})) }
        try { window.AndroidApi.pickGguf() } catch (e) { resolve({ error: String(e) }) }
      })
    },

    importGguf: function (uri) {
      return new Promise(function (resolve) {
        if (!window.AndroidApi || !window.AndroidApi.importGguf) return resolve({ error: '这个版本不支持导入' })
        window.__onModelImported = function (m) { resolve(typeof m === 'string' ? JSON.parse(m) : (m || {})) }
        try { window.AndroidApi.importGguf(String(uri)) } catch (e) { resolve({ error: String(e) }) }
      })
    },

    importModelWithProgress: function () {
      return new Promise(function (resolve) {
        if (!window.AndroidApi || !window.AndroidApi.importModelWithProgress) {
          return resolve(null)
        }
        window.__onModelPicked = function (m) { resolve(m || null) }
        try {
          window.AndroidApi.importModelWithProgress()
        } catch (e) { resolve(null) }
      })
    },

    engineStartOptions: function (ctxSize, ngl, threads) {
      try {
        if (window.AndroidApi && window.AndroidApi.engineStartOptions) {
          window.AndroidApi.engineStartOptions(Number(ctxSize) || 4096, Number(ngl) || 0, Number(threads) || 0)
        }
      } catch (e) { /* 忽略 */ }
      return waitAlive(28).then(function (alive) { return { ok: alive, log: alive ? '' : (window.AndroidApi && window.AndroidApi.engineLog) ? window.AndroidApi.engineLog() : '' } })
    },

    addModel: function () {
      return new Promise(function (resolve) {
        if (!window.AndroidApi || !window.AndroidApi.pickModel) return resolve(null)
        window.__onModelPicked = function (m) { resolve(m || null) }
        try {
          window.AndroidApi.pickModel()
        } catch (e) {
          resolve(null)
        }
      })
    },
    pickEngine: function () { return Promise.resolve(null) },

    openExternal: function (url) {
      if (window.AndroidApi && window.AndroidApi.openExternal) window.AndroidApi.openExternal(String(url))
      else window.open(url, '_blank')
    },

    search: function (query) {
      if (window.AndroidApi && window.AndroidApi.webSearch) {
        try {
          var raw = window.AndroidApi.webSearch(String(query))
          var hits = JSON.parse(raw || '[]')
          return Promise.resolve(Array.isArray(hits) ? hits : [])
        } catch (e) {
          return Promise.reject(e)
        }
      }
      return Promise.resolve([])
    },

    readUrl: function (url) {
      if (window.AndroidApi && window.AndroidApi.readUrl) {
        try {
          var raw = window.AndroidApi.readUrl(String(url))
          return Promise.resolve(JSON.parse(raw || '{}'))
        } catch (e) {
          return Promise.reject(e)
        }
      }
      return Promise.reject(new Error('这个版本不支持读取网页'))
    },

    send: function (messages, opts) {
      opts = opts || {}
      var payload = {
        messages: messages,
        max_tokens: opts.maxTokens || 512,
        temperature: typeof opts.temperature === 'number' ? opts.temperature : 0.7,
        chat_template_kwargs: { enable_thinking: opts.think !== false }
      }
      if (hasBridge()) {
        return nativeHttp('/v1/chat/completions', payload).then(function (r) {
          if (r.error) throw new Error(r.error)
          var j = null
          try { j = JSON.parse(r.body || '') } catch (e) { }
          if (!j) throw new Error('服务器返回了非 JSON 内容：' + String(r.body || '').slice(0, 120))
          if (j.error) throw new Error(j.error.message || String(j.error))
          var c = j.choices && j.choices[0] && j.choices[0].message ? j.choices[0].message.content : ''
          return { content: c || '' }
        })
      }
      return fetch(EP + '/v1/chat/completions', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          messages: messages,
          max_tokens: opts.maxTokens || 512,
          temperature: typeof opts.temperature === 'number' ? opts.temperature : 0.7,
          chat_template_kwargs: { enable_thinking: opts.think !== false }
        })
      })
        .then(function (r) { return r.json() })
        .then(function (j) {
          var c = j && j.choices && j.choices[0] && j.choices[0].message ? j.choices[0].message.content : ''
          return { content: c || '' }
        })
    },

    onChunk: function () {},
    onProgress: function () {},
    onEngineLog: function () {},
    onEngineExit: function () {},

    /* ---------------------------------------------- v1.7.0 设备控制 */
    // 这三个接口调用的是 Java 同步方法，会阻塞 WebView 的 JS 线程，
    // 所以先让出一帧（setTimeout 0）再调，界面上的“执行中”才能画出来。

    deviceStatus: function () {
      var self = this
      return new Promise(function (resolve) {
        setTimeout(function () {
          try {
            var raw = window.AndroidApi && window.AndroidApi.deviceStatus
              ? window.AndroidApi.deviceStatus()
              : '{"backend":"none"}'
            resolve(JSON.parse(raw || '{}'))
          } catch (e) {
            resolve({ backend: 'none', error: String(e) })
          }
        }, 0)
      })
    },

    deviceExec: function (cmd) {
      return new Promise(function (resolve) {
        setTimeout(function () {
          try {
            var raw = window.AndroidApi && window.AndroidApi.deviceExec
              ? window.AndroidApi.deviceExec(String(cmd))
              : '{"error":"这个版本不支持设备控制","code":-1}'
            resolve(JSON.parse(raw || '{}'))
          } catch (e) {
            resolve({ error: String(e), code: -1 })
          }
        }, 0)
      })
    },

    deviceRequestShizuku: function (code) {
      try {
        if (window.AndroidApi && window.AndroidApi.deviceRequestShizuku) {
          window.AndroidApi.deviceRequestShizuku(code || 778)
        }
      } catch (e) { /* 前端只负责触发，结果靠状态刷新 */ }
    },

    deviceShot: function () {
      return new Promise(function (resolve) {
        setTimeout(function () {
          try {
            var b64 = window.AndroidApi && window.AndroidApi.deviceShot
              ? window.AndroidApi.deviceShot()
              : ''
            resolve(b64 ? 'data:image/png;base64,' + b64 : '')
          } catch (e) {
            resolve('')
          }
        }, 0)
      })
    }
  }
})()
