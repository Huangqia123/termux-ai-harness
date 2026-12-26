'use strict'

const $ = (id) => document.getElementById(id)
const tx = (v) => (window.I18N ? I18N.tx(v) : v)

let state = null
let selected = null
let booting = false
let history = []

const SYSTEM_PROMPT_ZH =
  '你是一个完全本地运行的 AI 助手，跑在 llama.cpp 上。回答简洁、准确，不确定就说不确定，不要编造。' +
  '你还可以操控这台安卓手机：当需要动手机时，单独输出一行 DEV: 加一条 shell 命令（例如 "DEV: input tap 500 800"），' +
  '应用会真正执行并把结果回灌给你。可用命令只有 input（tap/swipe/text/keyevent）、am start、cmd、dumpsys、wm、pm list、' +
  'settings get、screencap、getprop、ls、cat /proc。禁止 rm、reboot、卸载、格式化这类破坏性命令。一次最多 3 条。' +
  '不要编造执行结果，只能依据回灌的真实输出继续。'
const SYSTEM_PROMPT_EN =
  'You are a fully local AI assistant running on llama.cpp. Answer briefly and precisely; say you are unsure instead of inventing things. ' +
  'You can also drive this Android phone: when you need to act, print one line starting with "DEV: " followed by a shell command ' +
  '(e.g. "DEV: input tap 500 800"); the app really runs it and feeds the output back. Allowed: input, am start, cmd, dumpsys, wm, ' +
  'pm list, settings get, screencap, getprop, ls, cat /proc. Never use rm, reboot, uninstall or formatting. At most 3 commands per turn. ' +
  'Never fabricate output; only rely on the real result fed back.'
const systemPrompt = () => (window.I18N && I18N.lang === 'en' ? SYSTEM_PROMPT_EN : SYSTEM_PROMPT_ZH)

/* ----------------------------------------------------------------- boot */

function setStatus(text, kind) {
  $('status-text').textContent = tx(text)
  const dot = $('dot')
  dot.className = 'dot' + (kind ? ' ' + kind : '')
}

function fmtSize(bytes) {
  if (!bytes) return '?'
  if (bytes >= 1024 * 1024 * 1024) return (bytes / 1024 / 1024 / 1024).toFixed(2) + 'GB'
  return Math.round(bytes / 1024 / 1024) + 'MB'
}

async function boot() {
  setStatus('正在检测环境…')
  try {
    state = await window.api.init()
  } catch (e) {
    setStatus('检测失败：' + e.message, 'err')
    return
  }
  renderEngine()
  renderModels()
  updateStart()
  if (state && state.remote) { enterRemoteChat(); return }
  routeOnBoot()
}

/** v1.7.7：配置了云端引擎就直接进对话，不再要求本机有 GGUF */
function enterRemoteChat() {
  const ep = state.endpoint || ''
  const host = ep.replace(/^https?:\/\//, '')
  $('setup').classList.add('hidden')
  $('chat').classList.remove('hidden')
  $('chat-endpoint').textContent = '云端 · ' + host
  $('chat-model').textContent = '远端引擎'
  if (state.alive) {
    setStatus('云端引擎已连接', 'ok')
    addSys('已连到家里的电脑（' + host + '），直接聊。断开就在 ☰ 里清空地址。')
  } else {
    setStatus('云端连不上 · 检查家里电脑是否开着', 'err')
    addSys('云端地址已配置但握手失败：' + host + '。家里电脑关机、隧道换了地址、或令牌不对都会这样。')
  }
  $('input').focus()
}

/** v1.7.1：不再停在设置页。有模型就加载，没模型也先放进对话页，用菜单导入。 */
function routeOnBoot() {
  if (!state.modelReady && state.models.length === 0) {
    enterChatLite()
    return
  }
  autoRoute(location.search.includes('shot=1'))
  if (state.models.length === 0) enterChatLite()
}

function enterChatLite() {
  $('setup').classList.add('hidden')
  $('chat').classList.remove('hidden')
  $('chat-endpoint').textContent = '引擎未启动'
  $('chat-model').textContent = '未加载模型'
  setStatus('还没有模型 · 点左上角 ☰ 添加 GGUF', 'warn')
  addSys('还没有 GGUF 模型。点左上角 ☰ → 添加 GGUF 模型，选中文件后会显示导入进度，完成即自动加载。')
}

/* -------------------------------------------------------------- auto boot */

function pickRecommended() {
  const gb = state.totalMemGB || 8
  if (gb >= 7.5) return state.catalog.find((c) => c.id === 'high-cn')
  if (gb >= 3.5) return state.catalog.find((c) => c.id === 'mid-cn')
  return state.catalog.find((c) => c.id === 'low-cn')
}

function autoRoute(shotMode) {
  if (!state.engine) return

  if (state.models.length >= 2) {
    setStatus('发现 ' + state.models.length + ' 个模型，选一个再开始', 'ok')
    return
  }

  if (state.models.length === 1) {
    setStatus('检测到本地模型，正在自动加载…', 'ok')
    setTimeout(start, 200)
    return
  }

  if (shotMode) return

  const rec = pickRecommended()
  if (!rec) return
  const card = document.querySelector('.model-card[data-id="' + rec.id + '"]')
  setStatus('没找到模型，自动下载 ' + rec.name + '（' + rec.sizeLabel + '）', 'ok')
  if (card) card.scrollIntoView({ block: 'center' })
  startDownload(rec, card || null)
}

/* --------------------------------------------------------------- engine */

function renderEngine() {
  const badge = $('engine-badge')
  const hint = $('engine-hint')
  if (state.engine) {
    badge.textContent = window.I18N ? I18N.t('badge.ok') : '已就绪'
    badge.className = 'badge ok'
    hint.innerHTML = (window.I18N ? I18N.t("hint.engineFound") : '找到推理引擎：') + '<code class="mono">' + state.engine + '</code>'
    setStatus('环境正常，等待选择模型', 'ok')
  } else {
    badge.textContent = window.I18N ? I18N.t('badge.missing') : '未找到'
    badge.className = 'badge warn'
    hint.innerHTML =
      '没找到 <code class="mono">llama-server</code>。装好 llama.cpp 后把它放进 PATH，或点下面手动指定；' +
      '下完模型它会自动调用，不需要你配置端口。'
    setStatus('缺少推理引擎', 'err')
  }
}

/* ---------------------------------------------------------------- models */

function renderModels() {
  const list = $('model-list')
  const badge = $('model-badge')
  const hint = $('model-hint')
  list.innerHTML = ''

  const found = state.models

  if (found.length === 0) {
    badge.textContent = tx('未发现模型')
    badge.className = 'badge warn'
    hint.innerHTML = tx('本地没有 GGUF。下面是官网那 6 个，点一个就会自动下载到应用目录，下完自动选中。')
    renderCatalog()
    return
  }

  if (found.length === 1) {
    badge.textContent = tx('1 个')
    badge.className = 'badge ok'
    hint.textContent = tx('只发现一个模型，直接用它。')
    selected = found[0].path
    renderFoundCards(found, true)
    return
  }

  badge.textContent = tx(found.length + ' 个')
  badge.className = 'badge ok'
  hint.textContent = tx('发现多个模型，挑一个来跑。同时只启动一个，避免内存被打爆。')
  renderFoundCards(found, false)
}

function renderFoundCards(found, auto) {
  const list = $('model-list')
  found.forEach((m) => {
    const card = document.createElement('div')
    card.className = 'model-card' + (auto ? ' selected' : '')
    card.innerHTML =
      '<span class="tier">' + (window.I18N ? I18N.t('tier.local') : '本地') + '</span>' +
      '<h3>' + escapeHtml(m.name) + '</h3>' +
      '<div class="meta">' + fmtSize(m.size) + '</div>' +
      '<div class="note">' + escapeHtml(m.dir) + '</div>'
    card.onclick = () => {
      selected = m.path
      document.querySelectorAll('.model-card').forEach((c) => c.classList.remove('selected'))
      card.classList.add('selected')
      updateStart()
    }
    list.appendChild(card)
  })
}

function renderCatalog() {
  const list = $('model-list')
  state.catalog.forEach((item) => {
    const card = document.createElement('div')
    card.className = 'model-card'
    card.dataset.id = item.id
    card.innerHTML =
      '<span class="tier">' + (window.I18N && I18N.lang === 'en' && item.tierEn ? item.tierEn : item.tier) + '</span>' +
      '<h3>' + escapeHtml(item.name) + '</h3>' +
      '<div class="meta">' + item.sizeLabel + (window.I18N ? I18N.t('meta.ram', { ram: item.ram }) : ' · 约 ' + item.ram + ' 内存') + '</div>' +
      '<div class="note">' + escapeHtml(window.I18N && I18N.lang === 'en' && item.noteEn ? item.noteEn : item.note) + '</div>' +
      '<div class="progress"><span></span></div>'
    card.onclick = () => startDownload(item, card)
    list.appendChild(card)
  })
}

async function startDownload(item, card) {
  if (booting) return
  booting = true
  const bar = card ? card.querySelector('.progress') : null
  const fill = card ? card.querySelector('.progress span') : null
  if (bar) bar.classList.add('show')
  if (card) card.classList.add('selected')
  selected = null
  updateStart()

  try {
    const res = await window.api.downloadModel(item.id)
    selected = res.path
    state.models = [{ path: res.path, name: item.file, size: item.size, dir: '' }]
    setStatus('模型已就绪，正在启动服务…', 'ok')
    renderModels()
    if (state.engine) setTimeout(start, 200)
  } catch (e) {
    setStatus('下载失败：' + e.message, 'err')
    if (bar) bar.classList.remove('show')
    if (card) card.classList.remove('selected')
  } finally {
    booting = false
    updateStart()
  }
}

/* ---------------------------------------------------------------- launch */

function updateStart() {
  const btn = $('btn-start')
  const note = $('launch-note')
  const canStart = !!selected && !!state.engine
  btn.disabled = !canStart
  if (!state.engine) note.textContent = tx('先解决 llama-server')
  else if (!selected) note.textContent = tx('先选一个模型')
  else note.textContent = tx('将监听 127.0.0.1:' + 8080 + ' 并自动进入聊天')

  const chatModel = $('chat-model')
  if (chatModel && selected) chatModel.textContent = selected.split(/[\\/]/).pop()
}

async function start() {
  if (!selected) return
  const btn = $('btn-start')
  btn.disabled = true
  btn.textContent = tx('正在启动…')
  setStatus('正在加载模型，首次可能要十几秒', 'ok')

  try {
    const st0 = loadSettings()
    const res = await window.api.startEngine({ modelPath: selected, threads: state.cpuThreads, ctx: st0.ctx, ngl: st0.ngl })
    showChat(res.endpoint)
  } catch (e) {
    setStatus('启动失败：' + e.message, 'err')
    btn.disabled = false
    btn.textContent = tx('重试启动')
    const log = $('engine-log')
    log.classList.add('show')
    log.textContent += '\n启动失败：' + e.message + '\n'
    return
  }
  btn.textContent = window.I18N ? I18N.t('btn.start') : '启动并进入聊天'
}

/* ------------------------------------------------------------------ chat */

function showChat(endpoint) {
  if (!endpoint) { enterChatLite(); return }
  $('setup').classList.add('hidden')
  $('chat').classList.remove('hidden')
  $('chat-endpoint').textContent = endpoint
  $('chat-model').textContent = selected ? selected.split(/[\\/]/).pop() : '—'
  setStatus('服务已就绪 · ' + endpoint, 'ok')
  addMsg('sys', '模型已加载，端口 ' + endpoint + '。直接聊，或让它帮你写命令。')
  $('input').focus()
}

function addMsg(kind, text) {
  const box = document.createElement('div')
  box.className = 'msg ' + kind
  box.textContent = tx(text)
  $('messages').appendChild(box)
  $('messages').scrollTop = $('messages').scrollHeight
  return box
}

let current = null

window.api.onChunk((d) => {
  if (!current || !d) return
  if (d.type === 'think') {
    current.thinkEl.style.display = 'block'
    current.think += d.text
    current.thinkEl.textContent = current.think
  } else if (d.type === 'text') {
    current.text += d.text
    current.bodyEl.textContent = current.text
  }
  $('messages').scrollTop = $('messages').scrollHeight
})

function aiBubble() {
  const box = document.createElement('div')
  box.className = 'msg ai'
  const thinkEl = document.createElement('div')
  thinkEl.className = 'think'
  thinkEl.style.display = 'none'
  const bodyEl = document.createElement('div')
  bodyEl.className = 'body'
  bodyEl.textContent = '…'
  box.appendChild(thinkEl)
  box.appendChild(bodyEl)
  $('messages').appendChild(box)
  $('messages').scrollTop = $('messages').scrollHeight
  current = { thinkEl, bodyEl, think: '', text: '' }
  return current
}

let pendingImage = null

function fileToDataUrl(file, maxSide) {
  maxSide = maxSide || 1024
  return new Promise(function (resolve, reject) {
    const img = new Image()
    const url = URL.createObjectURL(file)
    img.onload = function () {
      const scale = Math.min(1, maxSide / Math.max(img.width, img.height))
      const w = Math.round(img.width * scale)
      const h = Math.round(img.height * scale)
      const c = document.createElement('canvas')
      c.width = w
      c.height = h
      c.getContext('2d').drawImage(img, 0, 0, w, h)
      URL.revokeObjectURL(url)
      resolve(c.toDataURL('image/jpeg', 0.85))
    }
    img.onerror = function () {
      URL.revokeObjectURL(url)
      reject(new Error('图片读取失败'))
    }
    img.src = url
  })
}

function setPendingImage(dataUrl) {
  pendingImage = dataUrl
  const btn = $('btn-img')
  if (btn) btn.textContent = tx('图片 ✓')
  addSys('已选好一张图片，发送时会一起交给模型')
}

async function takeImageFile(file) {
  if (!file || !/^image\//.test(file.type || '')) return
  try {
    const dataUrl = await fileToDataUrl(file)
    setPendingImage(dataUrl)
  } catch (e) {
    addSys('❌ 图片读取失败：' + e.message)
  }
}

function extractUrl(text) {
  const m = String(text || '').match(/(?:https?:\/\/)?(?:[a-z0-9-]+\.)+[a-z]{2,}(?::\d+)?(?:\/[\w\-./?%&=#+~]*)?/i)
  if (!m) return null
  let u = m[0].replace(/[),.;'"，。；）]+$/, '')
  if (!/^https?:\/\//i.test(u)) {
    if (!/\.[a-z]{2,}(?:[:/]|$)/i.test(u)) return null
    u = 'https://' + u
  }
  return /^https?:\/\//i.test(u) ? u : null
}

function addSys(text) {
  const box = document.createElement('div')
  box.className = 'msg sys'
  box.textContent = tx(text)
  $('messages').appendChild(box)
  $('messages').scrollTop = $('messages').scrollHeight
}

function fileUrl(p) {
  const s = String(p || '').replace(/\\/g, '/')
  const prefix = /^[a-zA-Z]:/.test(s) ? 'file:///' : 'file://'
  return prefix + encodeURI(s)
}

function addShot(src, url) {
  const box = document.createElement('div')
  box.className = 'msg shot'
  const img = document.createElement('img')
  img.src = /^data:/.test(String(src)) ? src : fileUrl(src)
  img.alt = url ? '网页截图' : '发送的图片'
  img.title = '点击打开原图'
  img.onclick = () => { if (url) window.api.openExternal(url) }
  box.appendChild(img)
  const cap = document.createElement('div')
  cap.className = 'shot-cap'
  cap.textContent = url || ''
  box.appendChild(cap)
  $('messages').appendChild(box)
  $('messages').scrollTop = $('messages').scrollHeight
}

async function webContext(query) {
  try {
    const hits = await window.api.search(query)
    if (!hits || !hits.length) return '\n\n（联网搜索没有返回结果。回答时说明没查到最新资料，不要编造。）'
    const lines = hits
      .map((h, i) => `[${i + 1}] ${h.title}\n${h.url}\n${h.snippet}`.trim())
      .join('\n\n')
    return `\n\n以下是通过联网搜索刚取回的资料，回答时优先采用，并在句末标注来源编号：\n${lines}`
  } catch (e) {
    return '\n\n（联网搜索失败：' + (e.message || e) + '。如实告诉用户网络不通，不要编造搜索结果。）'
  }
}

async function send(text, loop) {
  const value = text.trim()
  if (!value && !pendingImage) return
  const img = pendingImage
  pendingImage = null
  const imgBtn = $('btn-img')
  if (imgBtn) imgBtn.textContent = window.I18N ? I18N.t('btn.img') : '图片'

  addMsg('user', value || '（发送了一张图片）')
  if (img) addShot(img, '')
  $('input').value = ''
  const cur = aiBubble()
  const userContent = img
    ? [{ type: 'text', text: value || '看看这张图' }, { type: 'image_url', image_url: { url: img } }]
    : value
  history.push({ role: 'user', content: userContent })

  try {
    let system = systemPrompt()

    // 消息里带网址 -> 真实打开、取正文、截图，再把内容喂给模型
    const target = extractUrl(value)
    if (target) {
      cur.bodyEl.textContent = '正在打开 ' + target + ' …'
      let page = null
      try {
        page = await window.api.readUrl(target)
      } catch (e) {
        page = { url: target, error: e.message || String(e) }
      }
      if (!page || page.error) {
        const msg = (page && page.error) || '打不开这个网址'
        addSys('❌ ' + msg)
        system += '\n\n（用户要求查看网址 ' + target + '，但打开失败：' + msg + '。请如实告诉用户打不开，不要编造任何网页内容。）'
      } else if (page.text) {
        if (page.shot || page.shotDataUrl) addShot(page.shot || page.shotDataUrl, page.url)
        addSys('🌐 已读取 ' + page.url + '（' + (page.chars || 0) + ' 字' + (page.shotDataUrl ? ' + 截图' : '') + '）')
        system +=
          '\n\n以下是网页的真实内容（网址 ' + page.url + '，标题：' + page.title + '）：\n"""\n' +
          page.text +
          '\n"""\n请严格依据上面的网页内容回答，网页里没有的信息不要编造。'
      } else {
        addSys('⚠️ 这个页面没取到正文，只有截图')
        if (page.shot || page.shotDataUrl) addShot(page.shot || page.shotDataUrl, page.url)
      }
    }

    if ($('web-on') && $('web-on').checked) {
      cur.bodyEl.textContent = '联网搜索中…'
      system += await webContext(value)
    }
    const tp = thinkParams(loadSettings().think)
    const res = await window.api.send([
      { role: 'system', content: system },
      ...history.slice(-12)
    ], { think: tp.think, maxTokens: tp.maxTokens, temperature: tp.temp })
    const answer = (res && res.content) || cur.text || '（空回复）'
    cur.bodyEl.textContent = answer
    history.push({ role: 'assistant', content: answer })

    // AI 想动手机：答案里出现 DEV: 开头的行就执行，结果回灌给它看
    const cmds = parseDeviceCmds(answer)
    if (cmds.length) {
      const ran = await runDeviceCmds(cmds)
      if (ran.length && !loop) {
        history.push({
          role: 'user',
          content: '（我按你的要求执行了设备命令，真实结果如下）\n' + ran.join('\n') +
            '\n请根据执行结果回答或继续下一步，不要再假装已经执行过别的命令。'
        })
        addSys('🛠 已执行 ' + ran.length + ' 条设备命令，结果回灌给模型')
        return send('继续', 1)
      }
    }
  } catch (e) {
    cur.bodyEl.textContent = '请求失败：' + e.message
    cur.bodyEl.style.color = '#ff8b8b'
  } finally {
    current = null
  }
}

/* ------------------------------------------------------------------- ui */

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]))
}

window.api.onProgress((d) => {
  const card = document.querySelector('.model-card[data-id="' + d.id + '"]')
  if (!card) return
  const bar = card.querySelector('.progress')
  const fill = card.querySelector('.progress span')
  bar.classList.add('show')
  fill.style.width = Math.min(100, d.percent) + '%'
  if (d.done) setStatus('下载完成，正在准备启动', 'ok')
})

window.api.onEngineLog((line) => {
  const log = $('engine-log')
  log.classList.add('show')
  log.textContent += line + '\n'
  log.scrollTop = log.scrollHeight
})

window.api.onEngineExit((code) => {
  setStatus('服务已退出（code ' + code + '）', 'err')
  $('setup').classList.remove('hidden')
  $('chat').classList.add('hidden')
  $('btn-start').disabled = false
  $('btn-start').textContent = tx('重新启动')
})

$('btn-start').onclick = start

$('btn-pick-engine').onclick = async () => {
  const p = await window.api.pickEngine()
  if (p) {
    state.engine = p
    renderEngine()
    updateStart()
  }
}

$('btn-open-llama').onclick = () => {
  window.api.openExternal('https://github.com/ggml-org/llama.cpp/releases')
}

$('btn-add-model').onclick = async () => {
  let m
  try {
    m = await window.api.addModel()
  } catch (e) {
    alert('导入失败：' + (e && e.message ? e.message : e))
    return
  }
  if (!m) return
  if (m.error) {
    alert(m.error)
    return
  }
  selected = m.path
  state.models = state.models.concat([{ ...m, dir: m.dir || '' }])
  renderModels()
  updateStart()
  // 导入成功直接进聊天
  if (!$('btn-start').disabled) setTimeout(start, 120)
}


/* ------------------------------------------------------------ image input */

if ($('btn-img') && $('img-file')) {
  $('btn-img').onclick = () => $('img-file').click()
  $('img-file').onchange = async (e) => {
    const f = e.target.files && e.target.files[0]
    e.target.value = ''
    await takeImageFile(f)
  }
}

window.addEventListener('paste', async (e) => {
  const items = (e.clipboardData && e.clipboardData.items) || []
  for (const it of items) {
    if (it.type && it.type.indexOf('image/') === 0) {
      await takeImageFile(it.getAsFile())
      break
    }
  }
})

document.addEventListener('dragover', (e) => e.preventDefault())
document.addEventListener('drop', async (e) => {
  e.preventDefault()
  const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0]
  if (f) await takeImageFile(f)
})

/* ------------------------------------------------- v1.7.0 设备控制 */

/**
 * 从 AI 回复里抽出 DEV: 命令。最多 3 条，和 Java 层白名单一起构成两道闸。
 */
function parseDeviceCmds(text) {
  const out = []
  const re = /^\s*DEV[:：]\s*(.+)$/gm
  let m
  while ((m = re.exec(text || ''))) {
    const cmd = m[1].trim().replace(/^`+|\`+$/g, '')
    if (cmd && out.indexOf(cmd) < 0) out.push(cmd)
    if (out.length >= 3) break
  }
  return out
}

/** 逐条确认后执行，返回真实结果行（没执行就返回空数组）。 */
async function runDeviceCmds(cmds) {
  const st = await window.api.deviceStatus().catch(() => ({ backend: 'none' }))
  if (!st || st.backend === 'none') {
    addSys('❌ 设备没有拿到 shell 权限：要么 root，要么装 Termux 并在 Shizuku 里授权')
    return []
  }
  const ran = []
  for (const cmd of cmds) {
    const ok = window.confirm(
      'AI 想在这台手机上执行：\n\n' + cmd + '\n\n权限通道：' + st.backend + '\n执行吗？'
    )
    if (!ok) {
      ran.push('$ ' + cmd + '\n（用户拒绝执行）')
      continue
    }
    addSys('🛠 执行：' + cmd)
    const r = await window.api.deviceExec(cmd)
    const body = r.error ? '❌ ' + r.error : String(r.out || '（无输出）').trim()
    $('dev-out').textContent = '$ ' + cmd + '\n' + body
    addSys('$ ' + cmd + '\n' + body.slice(0, 600))
    ran.push('$ ' + cmd + '\n' + body.slice(0, 1500))
  }
  return ran
}

if ($('btn-dev')) {
  const panel = $('dev-panel')

  const refreshDev = async () => {
    const st = await window.api.deviceStatus().catch((e) => ({ backend: 'none', error: e.message }))
    const bad = !st || st.backend === 'none'
    const szBtn = $('dev-shizuku')
    const szNote = $('dev-sz-note')

    if (st && st.shizuku) {
      szBtn.style.display = 'none'
      szNote.innerHTML = '<span class="ok">Shizuku 已授权</span>'
    } else if (st && st.shizukuBinder) {
      szBtn.style.display = 'inline-flex'
      szNote.innerHTML = 'Shizuku 在运行，但还没给本应用授权——点左边按钮，然后在弹窗里选「允许」'
    } else {
      szBtn.style.display = 'none'
      szNote.innerHTML = '没检测到 Shizuku 服务：先装并启动 Shizuku，再回来刷新'
    }

    $('dev-status').innerHTML = bad
      ? '<span class="bad">未获得权限</span> · ' + (st && st.device ? st.device + ' / ' + st.android : '') +
        '<br>三条路：① Shizuku（推荐，先装 Shizuku 再点上方授权）；② 手机 root；③ 装 Termux 并让 Shizuku 授权 Termux'
      : '<span class="ok">' + st.backend + '</span> · ' + st.device + ' / Android ' + st.android +
        '<br>可执行 input / am / dumpsys / wm / settings / screencap 等，危险命令在 Java 层硬拦'
    return st
  }

  $('btn-dev').onclick = () => {
    const open = !panel.classList.contains('hidden')
    panel.classList.toggle('hidden', open)
    if (!open) refreshDev()
  }
  $('dev-close').onclick = () => panel.classList.add('hidden')

  $('dev-shizuku').onclick = async () => {
    window.api.deviceRequestShizuku(778)
    $('dev-sz-note').textContent = '已发起请求，请在手机弹窗里点「允许」…'
    setTimeout(refreshDev, 1200)
    setTimeout(refreshDev, 4000)
  }

  $('dev-run').onclick = async () => {
    const cmd = $('dev-cmd').value.trim()
    if (!cmd) return
    $('dev-out').textContent = '执行中…'
    const r = await window.api.deviceExec(cmd)
    $('dev-out').textContent = r.error ? '❌ ' + r.error : String(r.out || '（无输出）').trim()
  }

  $('dev-shot').onclick = async () => {
    $('dev-out').textContent = '截屏中…'
    const url = await window.api.deviceShot()
    if (!url) {
      $('dev-out').textContent = '截屏失败：这条路只在 root 下可用（或 Shizuku 下 Termux 写文件后回读）'
      return
    }
    $('dev-out').textContent = ''
    addShot(url, 'device-screen')
  }
}


/* ------------------------------------------------- v1.7.1 抽屉与设置 */

const SETTINGS_KEY = 'tah.settings.v171'
const DEFAULT_SETTINGS = {
  ctx: 4096, ngl: 0, think: 'mid',
  jpEnabled: false, jpAutoRemote: true, jpPkg: 'com.huangqia.screencast'
}

function loadSettings() {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY)
    return Object.assign({}, DEFAULT_SETTINGS, raw ? JSON.parse(raw) : {})
  } catch (e) { return Object.assign({}, DEFAULT_SETTINGS) }
}

function saveSettings(st) {
  try { localStorage.setItem(SETTINGS_KEY, JSON.stringify(st)) } catch (e) { /* 忽略 */ }
}

/** 推理强度 -> 采样参数 */
function thinkParams(level) {
  switch (level) {
    case 'off': return { think: false, maxTokens: 256, temp: 0.5 }
    case 'low': return { think: true, maxTokens: 384, temp: 0.6 }
    case 'high': return { think: true, maxTokens: 768, temp: 0.7 }
    case 'max': return { think: true, maxTokens: 1024, temp: 0.8 }
    default: return { think: true, maxTokens: 512, temp: 0.7 }
  }
}

function openDrawer(open) {
  const d = $('drawer'), m = $('drawer-mask')
  d.classList.toggle('hidden', !open)
  m.classList.toggle('hidden', !open)
  if (open) {
    const st = loadSettings()
    $('set-ctx').value = String(st.ctx)
    $('set-ngl').value = String(st.ngl)
    $('set-think').value = st.think
    if ($('set-jp-enabled')) $('set-jp-enabled').checked = !!st.jpEnabled
    if ($('set-jp-auto-remote')) $('set-jp-auto-remote').checked = st.jpAutoRemote !== false
    if ($('set-jp-pkg')) $('set-jp-pkg').value = st.jpPkg || DEFAULT_SETTINGS.jpPkg
    refreshMirrorCastState()
    const rc = (window.api.getRemote && window.api.getRemote()) || { base: '', token: '' }
    $('set-remote-base').value = rc.base || ''
    $('set-remote-token').value = rc.token || ''
    const s = $('remote-state')
    if (rc.base) {
      s.className = 'rm-state ok'
      s.textContent = '已配置：' + rc.base.replace(/^https?:\/\//, '')
    } else {
      s.className = 'rm-state'
      s.textContent = '未配置 · 正在用本机内嵌引擎'
    }
    refreshShizukuState()
    probeAdb()
  }
}

/* ------------------------------------------------ v2.1.6 镜屏联动 */
function applyMirrorLinkUI() {
  const st = loadSettings()
  const btn = $('btn-open-jp')
  if (btn) btn.classList.toggle('hidden', !st.jpEnabled)
}

async function refreshMirrorCastState() {
  const el = $('jp-state')
  if (!el) return
  const pkg = (($('set-jp-pkg') && $('set-jp-pkg').value.trim()) || loadSettings().jpPkg || DEFAULT_SETTINGS.jpPkg)
  if (!window.api || !window.api.mirrorcastStatus) {
    el.className = 'rm-state'
    el.textContent = '这个版本没有镜屏联动桥'
    return
  }
  el.className = 'rm-state'
  el.textContent = '检测镜屏中…'
  try {
    const st = await window.api.mirrorcastStatus(pkg)
    if (st && st.installed) {
      el.className = 'rm-state ok'
      el.textContent = '已安装镜屏 · ' + st.package + (st.version ? ' v' + st.version : '') + (st.launchable === false ? '（不可启动）' : ' · 可联动')
    } else {
      el.className = 'rm-state err'
      el.textContent = '未检测到镜屏（' + pkg + '），请先安装自家镜屏 APK'
    }
  } catch (e) {
    el.className = 'rm-state err'
    el.textContent = '检测失败：' + e.message
  }
}

async function openMirrorCastNow(useControls) {
  const st = loadSettings()
  const pkg = (useControls && $('set-jp-pkg') && $('set-jp-pkg').value.trim()) || st.jpPkg || DEFAULT_SETTINGS.jpPkg
  const enabled = (useControls && $('set-jp-enabled')) ? $('set-jp-enabled').checked : !!st.jpEnabled
  const autoOpt = (useControls && $('set-jp-auto-remote')) ? $('set-jp-auto-remote').checked : st.jpAutoRemote !== false
  const autoRemote = !!(enabled && autoOpt)
  const el = $('jp-state')
  if (!window.api || !window.api.openMirrorCast) {
    if (el) { el.className = 'rm-state err'; el.textContent = '这个版本没有镜屏联动桥' }
    return
  }
  try {
    const r = await window.api.openMirrorCast(pkg, autoRemote)
    if (!r || !r.ok) {
      const notInstalled = r && r.error === 'not_installed'
      const msg = notInstalled ? '未检测到镜屏（' + pkg + '）' : '打开失败：' + ((r && r.error) || '未知原因')
      if (el) { el.className = 'rm-state err'; el.textContent = msg }
      addSys((notInstalled ? '镜屏未安装：' : '打开镜屏失败：') + (notInstalled ? pkg : ((r && r.error) || '未知原因')))
      return
    }
    const tip = '已打开镜屏' + (autoRemote ? ' · 已附带自动远控 auto_remote' : ' · 自动远控未开启')
    if (el) { el.className = 'rm-state ok'; el.textContent = tip }
    addSys('自家镜屏联动：' + tip)
  } catch (e) {
    if (el) { el.className = 'rm-state err'; el.textContent = '打开失败：' + e.message }
    addSys('打开镜屏失败：' + e.message)
  }
}

if ($('btn-jp-open')) $('btn-jp-open').onclick = () => openMirrorCastNow(true)
if ($('btn-jp-check')) $('btn-jp-check').onclick = refreshMirrorCastState
if ($('set-jp-pkg')) $('set-jp-pkg').addEventListener('change', refreshMirrorCastState)
if ($('btn-open-jp')) $('btn-open-jp').onclick = () => openMirrorCastNow(false)

/* ------------------------------------------------ 无线调试（内置 adb） */
let adbSerial = ''

function fillLocalIp() {
  const ip = (window.api && window.api.localIp) ? window.api.localIp() : ''
  if (!ip) return
  const fix = (id) => {
    const el = $(id)
    if (!el) return
    const v = (el.value || '').trim()
    const port = v.indexOf(':') >= 0 ? v.split(':').pop() : ''
    const curIp = v.indexOf(':') >= 0 ? v.split(':')[0] : ''
    if (curIp && curIp !== '127.0.0.1' && curIp !== ip) {
      el.value = ip + (port ? ':' + port : '')
      el.classList.add('flash')
      setTimeout(() => el.classList.remove('flash'), 1200)
    } else if (!curIp) {
      el.value = ip + (port ? ':' + port : '')
    }
  }
  fix('adb-pair-addr')
  fix('adb-conn-addr')
}

async function probeAdb() {
  const el = $('adb-state')
  if (!el || !window.api.adbInfo) { if (el) el.textContent = '这个版本没有内置 adb'; return }
  try {
    const info = await window.api.adbInfo()
    if (!info.installed) {
      el.className = 'rm-state err'
      el.textContent = 'adb 二进制缺失：' + (info.bin || '未知路径')
      return
    }
    adbSerial = localStorage.getItem('harness.adb.serial') || ''
    if (!$('adb-conn-addr').value.trim()) $('adb-conn-addr').value = adbSerial
    fillLocalIp()
    el.className = 'rm-state ok'
    const v = (info.ver || '').split('\n')[0]
    el.textContent = 'adb 就绪 · ' + v + (adbSerial ? ' · 已连 ' + adbSerial : '')
  } catch (e) {
    el.className = 'rm-state err'
    el.textContent = '探测失败：' + e.message
  }
}

function adbRaw(text) {
  const box = $('adb-log')
  if (!box) return
  box.value = (box.value ? box.value + '\n---\n' : '') + text
  box.scrollTop = box.scrollHeight
}

function adbShow(msg, kind, raw) {
  const el = $('adb-state')
  if (el) {
    el.className = 'rm-state ' + (kind || '')
    el.textContent = msg
  }
  addSys('[adb] ' + msg)
  if (raw) adbRaw(raw)
}

async function adbPairNow() {
  const addr = $('adb-pair-addr').value.trim()
  const code = $('adb-pair-code').value.trim()
  if (!addr) return adbShow('先填配对地址（弹窗里那一行 IP:端口）', 'err')
  if (!/^\d{6}$/.test(code)) return adbShow('配对码是六位数字', 'err')
  adbShow('配对中，别切走…（最多 40 秒）')
  try {
    const r = await window.api.adbPair(addr, code)
    const text = ((r.out || '') + ' ' + (r.err || '')).trim()
    if (/Successfully paired/i.test(text)) {
      adbShow('配对成功，接着点「连接」', 'ok')
    } else if (/failed|Unable|error/i.test(text)) {
      adbShow('配对失败：' + text.slice(0, 140), 'err', text)
    } else {
      adbShow(text ? text.slice(0, 160) : '没有输出，可能码过期了，重开弹窗再试', r.ok ? 'ok' : 'err', text)
    }
  } catch (e) {
    adbShow('配对异常：' + e.message, 'err')
  }
}

async function adbConnectNow() {
  let addr = $('adb-conn-addr').value.trim()
  if (!addr) return adbShow('先填调试端口（无线调试主页面那个 IP:端口）', 'err')
  if (addr.indexOf(':') < 0) addr = '127.0.0.1:' + addr
  adbShow('连接中…')
  try {
    const r = await window.api.adbConnect(addr)
    const text = ((r.out || '') + ' ' + (r.err || '')).trim()
    if (/connected to|already connected/i.test(text)) {
      adbSerial = addr
      localStorage.setItem('harness.adb.serial', addr)
      try {
        const d = await window.api.adbDevices()
        const out = ((d.out || '') + ' ' + (d.err || '')).trim()
        const live = out.split('\n').map(x => x.trim())
          .filter(x => /\sdevice$/.test(x) && !/^List of devices/.test(x))
        if (live.length) {
          adbSerial = live[0].split(/\s+/)[0]
          localStorage.setItem('harness.adb.serial', adbSerial)
          adbShow('已连上 ' + adbSerial + ' · 可以跑 id 了', 'ok', out)
        } else {
          adbShow('已连上 ' + addr + '，但设备列表里还没看到它', 'err', out)
        }
      } catch (e) {
        adbShow('已连上 ' + addr, 'ok')
      }
    } else if (/unauthorized/i.test(text)) {
      adbShow('未授权：解锁平板，点弹窗里的「允许」', 'err')
    } else {
      adbShow(text ? text.slice(0, 160) : '连不上，检查端口和无线调试开关', r.ok ? 'ok' : 'err', text)
    }
  } catch (e) {
    adbShow('连接异常：' + e.message, 'err')
  }
}

async function refreshShizukuState() {
  const el = $('drawer-sz-state')
  if (!el) return
  const st = await window.api.deviceStatus().catch(() => null)
  if (!st) { el.textContent = '读不到状态'; return }
  if (st.shizuku) el.textContent = '已授权 · 通道 ' + st.backend
  else if (st.shizukuBinder) el.textContent = 'Shizuku 在运行，未授权，点一下申请'
  else el.textContent = '没有检测到 Shizuku 服务'
}

if ($('btn-menu')) {
  $('btn-menu').onclick = () => openDrawer(true)
  $('drawer-close').onclick = () => openDrawer(false)
  $('drawer-mask').onclick = () => openDrawer(false)

  $('drawer-import').onclick = async () => {
    openDrawer(false)
    addSys('请在弹出的文件管理器里选一个 .gguf')
    const pick = await window.api.pickGguf()
    if (!pick || pick.error) {
      addSys('没有选文件：' + ((pick && pick.error) || '未知原因'))
      return
    }
    window.__currentImportUri = pick.uri
    showImportMask()
    const m = await window.api.importGguf(pick.uri)
    hideImportMask()
    if (!m) { addSys('导入没有返回结果'); return }
    if (m.error) { addSys('导入失败：' + m.error); return }
    addSys('已导入 ' + m.name + '（' + Math.round((m.size || 0) / 1048576) + 'MB），正在加载…')
    selected = m.path
    $('chat-model').textContent = m.name
    setTimeout(() => {
      const st = loadSettings()
      window.api.engineStartOptions(st.ctx, st.ngl, state.cpuThreads || 0).then((r) => {
        if (r && r.ok) {
          setStatus('模型已加载 · 127.0.0.1:8080', 'ok')
          $('chat-endpoint').textContent = '127.0.0.1:8080'
          addSys('模型已加载，可以开始聊了。')
        } else {
          addSys('引擎没起来，可能内存不够或模型文件损坏')
        }
      })
    }, 300)
  }

  $('drawer-shizuku').onclick = async () => {
    const st = await window.api.deviceStatus().catch(() => null)
    if (!st || !st.shizukuBinder) { addSys('先装并启动 Shizuku'); return }
    if (st.shizuku) { addSys('Shizuku 已授权，通道：' + st.backend); return }
    window.api.deviceRequestShizuku(778)
    $('drawer-sz-state').textContent = '已发起申请，去手机弹窗点允许'
    setTimeout(refreshShizukuState, 1500)
  }

  $('btn-remote-test').onclick = async () => {
    const base = $('set-remote-base').value.trim()
    const token = $('set-remote-token').value.trim()
    const s = $('remote-state')
    if (!base) { s.className = 'rm-state err'; s.textContent = '先填服务地址'; return }
    s.className = 'rm-state'
    s.textContent = '正在握手…'
    try {
      const d = await window.api.testRemote(base, token)
      const ms = (d.models && d.models.length) ? d.models.join(', ') : '模型未知'
      s.className = 'rm-state ok'
      s.textContent = '通了 · ' + ms + '（' + (d.engine || 'ok') + '）'
    } catch (e) {
      s.className = 'rm-state err'
      s.textContent = '连不上：' + e.message
    }
  }

  $('btn-remote-save').onclick = async () => {
    const base = $('set-remote-base').value.trim()
    const token = $('set-remote-token').value.trim()
    const s = $('remote-state')
    s.className = 'rm-state'
    s.textContent = '保存中…'
    const r = await window.api.setRemote(base, token)
    state = r || state
    renderEngine()
    if (!base) {
      s.textContent = '已清空 · 下次启动用本机引擎'
      addSys('云端配置已清空，重启 App 后回到本机引擎。')
      return
    }
    openDrawer(false)
    enterRemoteChat()
  }

  $('adb-diag-btn').onclick = async () => {
    adbShow('自检中…')
    try {
      const d = await window.api.adbDiag()
      const lines = [
        'installed : ' + d.installed,
        'bin       : ' + d.bin,
        'binSize   : ' + d.binSize,
        'libDir    : ' + d.libDir,
        'libCount  : ' + d.libCount,
        'key       : ' + (d.key || '(空，首次运行会生成)'),
        'exit      : ' + d.code,
        '--- raw ---',
        d.raw || '(无输出)'
      ]
      adbRaw(lines.join('\n'))
      if (d.installed && d.ok) adbShow('自检通过，adb 能跑', 'ok')
      else if (d.installed) adbShow('二进制在，但跑不起来，看下面原始输出', 'err')
      else adbShow('二进制缺失', 'err')
    } catch (e) {
      adbShow('自检异常：' + e.message, 'err')
    }
  }

  $('adb-pair-btn').onclick = adbPairNow
  $('adb-connect-btn').onclick = adbConnectNow
  $('adb-devices-btn').onclick = async () => {
    adbShow('查设备…')
    try {
      const r = await window.api.adbDevices()
      adbShow(((r.out || '') + ' ' + (r.err || '')).trim().replace(/\n+/g, ' | ').slice(0, 200) || '空', r.ok ? 'ok' : 'err')
    } catch (e) { adbShow('失败：' + e.message, 'err') }
  }
  $('adb-test-btn').onclick = async () => {
    if (!adbSerial) {
      try {
        const d = await window.api.adbDevices()
        const out = ((d.out || '') + ' ' + (d.err || '')).trim()
        const live = out.split('\n').map(x => x.trim())
          .filter(x => /\sdevice$/.test(x) && !/^List of devices/.test(x))
        if (live.length) {
          adbSerial = live[0].split(/\s+/)[0]
          localStorage.setItem('harness.adb.serial', adbSerial)
        } else {
          return adbShow('还没有在线设备，先配对再连接', 'err', out)
        }
      } catch (e) { return adbShow('抓设备失败：' + e.message, 'err') }
    }
    adbShow('执行 id …')
    try {
      const r = await window.api.adbShell(adbSerial, 'id')
      const text = ((r.out || '') + ' ' + (r.err || '')).trim()
      adbShow(text ? text.slice(0, 200) : '没有输出', r.ok ? 'ok' : 'err')
    } catch (e) { adbShow('失败：' + e.message, 'err') }
  }

  $('drawer-apply').onclick = () => {
    const jpPkg = ($('set-jp-pkg').value || '').trim() || DEFAULT_SETTINGS.jpPkg
    const st = {
      ctx: Number($('set-ctx').value) || 4096,
      ngl: Number($('set-ngl').value) || 0,
      think: $('set-think').value || 'mid',
      jpEnabled: !!$('set-jp-enabled').checked,
      jpAutoRemote: !!$('set-jp-auto-remote').checked,
      jpPkg
    }
    saveSettings(st)
    applyMirrorLinkUI()
    openDrawer(false)
    addSys('设置已保存：上下文 ' + st.ctx + '，GPU 层数 ' + st.ngl + '，推理强度 ' + st.think + '，镜屏联动 ' + (st.jpEnabled ? '已开启' : '已关闭'))
    if (!selected) return
    addSys('正在重启引擎…')
    window.api.engineStartOptions(st.ctx, st.ngl, state.cpuThreads || 0).then((r) => {
      addSys(r && r.ok ? '引擎已按新设置重启' : '引擎重启失败，先试试把上下文调小')
    })
  }
}

function showImportMask() {
  const m = $('import-mask')
  m.classList.remove('hidden')
  $('import-bar').style.width = '0%'
  $('import-pct').textContent = '0%'
  $('import-name').textContent = '正在导入模型…'
}

function hideImportMask() {
  $('import-mask').classList.add('hidden')
}

/** Java 侧每 1% 调一次 */
window.__onModelProgress = function (pct) {
  const p = Math.max(0, Math.min(100, Number(pct) || 0))
  const bar = $('import-bar')
  if (bar) bar.style.width = p + '%'
  const t = $('import-pct')
  if (t) t.textContent = p + '%'
  if (p >= 100) setTimeout(hideImportMask, 400)
}

$('btn-open-site').onclick = () => window.api.openExternal('https://huangqia123.github.io/termux-ai-harness/')

$('btn-restart').onclick = async () => {
  await window.api.stopEngine()
  $('chat').classList.add('hidden')
  $('setup').classList.remove('hidden')
  $('btn-start').textContent = tx('重新启动')
  updateStart()
}

$('composer').onsubmit = (e) => {
  e.preventDefault()
  send($('input').value)
}

$('input').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault()
    send($('input').value)
  }
})

document.addEventListener('langchange', () => {
  try { renderEngine() } catch (e) {}
  try { renderModels() } catch (e) {}
  try { updateStart() } catch (e) {}
})

applyMirrorLinkUI()
boot()
