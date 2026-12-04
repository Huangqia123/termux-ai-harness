'use strict'

/**
 * 桌面端设备控制（v1.7.0）。
 *
 * Android 版真的在自己手机上执行，权限走 root / Shizuku；
 * 桌面版分两条路：
 *   1) 本机：直接 shell 执行（Windows 用 powershell，其他用 bash）
 *   2) 手机：本机装了 adb 且有一台已授权设备时，走 adb shell
 *
 * 白名单和黑名单与 Android 端保持一致，双端行为可预期。
 */

const { spawn } = require('node:child_process')
const os = require('node:os')

const ALLOW = [
  'input', 'am ', 'cmd ', 'dumpsys', 'wm ', 'pm list', 'settings', 'screencap',
  'getprop', 'ls ', 'cat /proc', 'cat /sys', 'echo', 'id', 'whoami', 'date',
  'df ', 'free', 'ps ', 'pidof', 'uptime', 'uname', 'svc ', 'monkey',
  'uiautomator', 'md5sum', 'stat ', 'du ', 'adb devices', 'adb shell',
  'pwd', 'whoami', 'top'
]

const DENY = [
  /rm\s+-[rR]/, /rm\s+-f/, /mkfs/, /\bdd\s+/, /reboot/, /shutdown/,
  /(pm|cmd)\s+(uninstall|disable|clear)/, /factory/, /chmod\s+-R\s+777/,
  />\s*\/system/, /setprop\s+persist/, /:\(\)\{.*\}/
]

function guard(cmd) {
  if (!cmd) return '命令为空'
  for (const re of DENY) if (re.test(cmd)) return '命中危险命令规则 ' + re
  const ok = ALLOW.some((a) => cmd === a.trim() || cmd.startsWith(a))
  if (!ok) return '不在白名单里（input / am / dumpsys / wm / settings / screencap / getprop / ls / adb shell …）'
  return null
}

function run(argv, timeoutMs = 15000) {
  return new Promise((resolve) => {
    let child
    try {
      child = spawn(argv[0], argv.slice(1), { windowsHide: true })
    } catch (e) {
      resolve({ code: -1, out: '', err: String(e) })
      return
    }
    let out = ''
    let err = ''
    const timer = setTimeout(() => {
      try { child.kill('SIGKILL') } catch { /* ignore */ }
    }, timeoutMs)
    child.stdout.on('data', (c) => (out += c))
    child.stderr.on('data', (c) => (err += c))
    child.on('error', (e) => {
      clearTimeout(timer)
      resolve({ code: -1, out: '', err: String(e) })
    })
    child.on('close', (code) => {
      clearTimeout(timer)
      resolve({ code, out, err })
    })
  })
}

async function adbDevices() {
  const r = await run(['adb', 'devices'], 5000)
  if (r.code !== 0) return []
  return r.out
    .split('\n')
    .slice(1)
    .map((l) => l.trim().split(/\s+/))
    .filter((p) => p.length >= 2 && p[1] === 'device')
    .map((p) => p[0])
}

async function status() {
  const phones = await adbDevices()
  return {
    backend: phones.length ? 'adb' : 'local-shell',
    platform: process.platform,
    device: phones.length ? phones[0] : os.hostname(),
    android: phones.length ? 'adb device' : '—',
    phones
  }
}

async function exec(cmd) {
  const bad = guard(cmd)
  if (bad) return { error: '拒绝执行：' + bad, code: -1 }
  const t0 = Date.now()
  const phones = await adbDevices()
  let r
  if (/^adb\s/.test(cmd)) {
    // 用户/AI 已经自己带了 adb 前缀，原样交给本机 shell，不要再套一层
    r = process.platform === 'win32'
      ? await run(['powershell', '-NoProfile', '-Command', cmd])
      : await run(['bash', '-lc', cmd])
  } else if (phones.length) {
    r = await run(['adb', '-s', phones[0], 'shell', cmd])
  } else if (process.platform === 'win32') {
    r = await run(['powershell', '-NoProfile', '-Command', cmd])
  } else {
    r = await run(['bash', '-lc', cmd])
  }
  return {
    backend: phones.length ? 'adb' : 'local-shell',
    code: r.code,
    out: (r.out + (r.err ? (r.out ? '\n' : '') + r.err : '')).slice(0, 8000),
    ms: Date.now() - t0
  }
}

async function shot() {
  const phones = await adbDevices()
  if (!phones.length) return ''
  const tmp = '/sdcard/.tah_shot.png'
  await run(['adb', '-s', phones[0], 'shell', 'screencap -p ' + tmp], 10000)
  const local = require('node:path').join(os.tmpdir(), 'tah-shot.png')
  const pull = await run(['adb', '-s', phones[0], 'pull', tmp, local], 15000)
  if (pull.code !== 0) return ''
  try {
    const bytes = require('node:fs').readFileSync(local)
    require('node:fs').unlinkSync(local)
    return 'data:image/png;base64,' + bytes.toString('base64')
  } catch {
    return ''
  }
}

module.exports = { status, exec, shot, guard }
