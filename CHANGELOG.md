# Changelog

## v2.1.6 - 2026-12-26

**Termux AI Harness 2.1.6 · 镜屏联动 (MirrorCast integration)。** Android 版新增与自家镜屏 App 的联动能力，并可在设置中配置。

- 设置抽屉新增「镜屏联动 · 自家远程控制」：启用镜屏联动开关、打开镜屏时自动开启远控（Intent extra `auto_remote=true`）开关、镜屏包名输入框（默认 `com.huangqia.screencast`）、打开镜屏与检测安装按钮及状态提示
- 聊天页工具栏新增「镜屏」快捷按钮（开启联动后显示），一键拉起自家镜屏；未安装或包名不对时在状态区与会话系统消息中给出明确提示
- Android Java 桥新增 `mirrorcastStatus(pkg)` / `openMirrorCast(pkg, autoRemote)`；JS 层新增 `window.api.mirrorcastStatus()` / `window.api.openMirrorCast()`
- 设置持久化新增 `jpEnabled`、`jpAutoRemote`、`jpPkg` 三项，切换设置后即时刷新工具栏按钮显隐
- 版本：Android `versionCode` 2100600 / `versionName` 2.1.6；Electron 2.1.6；iOS Build 216 / 2.1.6；HarmonyOS versionCode 2100600 / versionName 2.1.6
- 官网、备用站、使用手册、插件市场与 7 种语言 README 同步升至 2.1.6，新增「自家镜屏联动」特性说明与时间线条目
- 构建并发布全平台 2.1.6 产物与 `SHA256SUMS-2.1.6.txt`

## v2.1.5 - 2026-12-26

**Termux AI Harness 2.1.5 · 万物皆插件 (Everything is a plugin)。** 在 2.1.0 的 Rust 核心之上新增插件引擎、DeepSeek Harness (DSH) 插件桥接与官方插件市场；Android、桌面端、iOS、HarmonyOS 同步升至 2.1.5。

- 新增 Rust 插件模块 `rust/src/plugins.rs`：
  - `native` 原生插件：目录 + `plugin.json`，可声明工具（shell 命令，支持 `TAIH_INPUT` / `{input}` / `TAIH_PLUGIN` / `TAIH_PLUGIN_DIR` / `TAIH_HOME`）、技能文件 `skills` 与附加系统提示词 `prompt`
  - 内置 `dsh` 插件（DSH bridge）：通过 DeepSeek Harness CLI 管理指定 profile 的插件并提供 `dsh.run` / `dsh.list` 工具；支持 `TAIH_DSH_PROFILE` / `DSH_PROFILE`（默认 `headless`）、`DSH_BIN`、`DSH_JS`、`DSH_HOME`
  - 官方插件市场：`termuxai plugin market [--refresh] [关键词]`，读取 `docs/plugins/market.json`，离线自动回退内置目录与本地缓存
  - 安装/卸载/启停：`termuxai plugin install <市场名|本地目录|plugin.json|URL|dsh:npm包>`、`remove`、`enable`、`disable`、`info`、`list`、`run <plugin>.<tool>`、`path`
- Agent 协议新增 `TOOL:`：`termuxai-harness` 系统提示词自动注入已启用插件的工具、技能与提示词；模型可回复 `TOOL: <plugin>.<tool> <input>`，经 `y/N` 确认后执行插件工具（`dsh.run` 默认需确认，`hello.greet` 默认直接运行）
- 新增官方示例插件 `plugins/hello/`（`hello.greet`）与可安装包 `docs/plugins/packages/hello-1.0.0.tar.gz`
- 新增插件市场页面 `docs/plugins/index.html`（与官网同一套暗色视觉，动态读取 `market.json`，带兜底目录）与 `docs/plugins/market.json`（内置 `dsh`、`hello`、`dshmarket`、`dsh-mole`）
- 官网首页、备用站、使用手册与 7 种语言 README 同步更新 2.1.5，并新增「万物皆插件」特性卡与插件入口；备用站时间线新增 v2.1.5 条目
- 版本：Android `versionCode` 2100500 / `versionName` 2.1.5；Electron 2.1.5；iOS Build 215 / 2.1.5；HarmonyOS versionCode 2100500 / versionName 2.1.5
- 新增插件系统单元测试并通过（含原生插件安装运行、DSH 输入解析、市场搜索、禁用隐藏、`TOOL:` 协议解析），共 17 个单测通过
- 实测：`termuxai plugin install ./plugins/hello`、`plugin run hello.greet`、`plugin dsh status`、`plugin dsh add dshmarket --profile headless`、`plugin dsh list`，以及本地 mock 模型下 Agent `TOOL:` 调用 `hello.greet` 全链路通过

## v2.1.0 - 2026-12-26

**Termux AI Harness 2.1.0 · Rust 重构版。** CLI 客户端与云端令牌网关从 Bash + curl + jq / Python 重写为 Rust，发布为单文件二进制；桌面端、Android、iOS、HarmonyOS 同步升至 2.1.0。

- 新增 Rust workspace（根 `Cargo.toml` + `rust/`，包名 `termux-ai-harness`，版本 2.1.0），仅依赖 `serde` 与 `serde_json`，离线可编译
- 新增 `termuxai`（聊天 REPL，支持 `/clear`、`/exit`、`--once`、`--api-url`、`--model`）与 `termuxai-harness`（人机回环 agent，`TEXT:` / `CMD:` 协议解析、多行命令合并、危险命令拦截、`y/N` 确认、失败回灌重试）
- 新增 `taih-gateway`（重写 `cloud/gateway.py`）：令牌鉴权（`X-Exam-Token` / `Bearer` / `?token=`）、CORS、`/health`、`/v1/models`、`/v1/chat/completions`、Ollama 上游 SSE 流式转发、body 128KB 与 `max_tokens` 上限
- 内置 HTTP/1.1 客户端（`http.rs`），支持 Content-Length、chunked 与 EOF 三种响应 framing，不引入 reqwest/tokio 等重型依赖
- `bin/termuxai`、`bin/termuxai-harness` 改为 Rust 二进制的薄启动脚本；`install.sh` 改为用 cargo 构建并安装三个二进制（Termux 缺 Rust 时自动 `pkg install rust`）
- `cloud/启动.sh` 优先启动 `taih-gateway`，未安装 Rust 二进制时回退 `gateway.py`
- 新增 11 个单元测试并通过；端到端验证聊天、agent 确认/拦截、网关鉴权与 SSE 流式转发
- Android `versionCode` 2100000 / `versionName` 2.1.0；Electron 2.1.0；iOS Build 210 / 2.1.0；HarmonyOS versionCode 2100000 / versionName 2.1.0
- 官网、备用站、使用手册与 7 种语言 README 同步更新 2.1.0 与 Rust 说明
- 清理：移除 2.0.0 加入的抖音宣传片生成器与 README 视频引用（上一提交 `e61b95f`）

## v2.0.0 - 2026-12-20

**Termux AI Harness 2.0.0 · 移动端扩展版。** 在 1.8.7 的全平台桌面/Android 版本之上，新增 iOS / iPadOS 与 HarmonyOS NEXT 的未签名安装包。

- 新增 iOS / iPadOS 工程 `ios/`：SwiftUI + WKWebView 原生外壳，内置网页界面，Bundle ID `io.github.huangqia123.termuxaiharness`，版本 2.0.0（Build 200），最低 iOS 15.0
- 新增 HarmonyOS NEXT 工程 `harmony/`：Stage 模型 + ArkUI Web 组件，Bundle ID `io.github.huangqia123.termuxaiharness`，versionName 2.0.0 / versionCode 2000000，支持 phone / tablet
- 发布未签名 `.ipa` 与 `.hap`，需用户自行用 Apple ID / 自签证书或 DevEco Studio 手动签名后安装
- iOS 未签名包由 GitHub Actions `macos-26` Runner 使用 Xcode 实际构建；HarmonyOS 未签名包由 HarmonyOS Command Line Tools 6.1.1（hvigorw + API 23 SDK）实际构建
- Android、Linux、Windows、macOS 版本同步升至 2.0.0，一并提供全平台发行包与 `SHA256SUMS-2.0.0.txt`
- 移动端当前为网页界面外壳，独立 `llama.cpp` 进程内推理将在后续版本接入；iOS / HarmonyOS 暂不能直接运行本地 `llama-server`

## v1.8.7 - 2026-12-20

界面左上角品牌标识也换成新图标（终端 `>_` + AI 星芒），不再使用旧的 CSS 占位 `>_`。

- 桌面端、网页版、Android 内置页面顶栏统一使用新 Logo SVG
- 修复 Electron 窗口未设置 `BrowserWindow.icon` 导致 Linux 标题栏显示默认图标的问题
- Android `versionCode` 1080700，`versionName` 1.8.7；桌面端同步升至 1.8.7

## v1.8.6 - 2026-12-19

全平台换用新品牌图标（终端 `>_` + 本地 AI 星芒），并发布图标 + 字标组合。

- 新增纯 SVG 矢量主图标 `build/icons/logo.svg`，同步替换 Android、Electron 桌面端和文档站点 favicon
- 新增 `TERMUX AI™ HARNESS` 横向字标组合 `build/icons/logo-lockup.svg`，README 顶部统一使用
- Android `versionCode` 1080600，`versionName` 1.8.6；桌面端同步升至 1.8.6
- 重新打包 Android APK，并与 Linux / Windows / macOS 安装包一起发布

## v1.8.5 - 2026-12-19

修截图读取路径没有真正落实超时的 bug。

- `DeviceBridge.rawExecBytes` 改为异步线程读 stdout，主线程按 deadline 轮询进程状态；超时立即 `destroy()` 并返回 null，不再被 `su -c cat` 的阻塞 `read()` 卡死调用线程
- `rawExec` 同步改用 `waitForProcess`，捕获中断并恢复线程中断标记，避免超时/中断失效
- Android `versionCode` 1080500，`versionName` 1.8.5

## v1.8.0 - 2026-12-13

内置 adb 走无线调试，摆脱 Shizuku 依赖；连同 v1.7.7–v1.7.9 的云端引擎一并开源。

### 云端引擎（v1.7.7）

- 新增 `cloud/gateway.py`：纯标准库令牌网关，强制 `X-Exam-Token`，CORS 全开，SSE 流式转发
- `android-api.js` 增加远端分支：配置了 `harness.remote.base` 就走公网 https，未配置仍走 `127.0.0.1:8080`
- `index.html` 的 CSP 放开 `connect-src`，否则跨域请求被 `default-src 'self'` 全部拦掉
- `app.js` 增加 `enterRemoteChat()`，没有 GGUF 模型也能直接进对话
- 抽屉新增「云端引擎」区块：地址 / 令牌 / 测试连接 / 保存并切换
- 实测：云端握手 3022ms、首字 1753ms、流式 5.4 字/秒

### 内置 adb（v1.8.0）

- 新增 `AdbRunner.java`：用 `ProcessBuilder` 执行打包进 APK 的 `libadb-bin.so`，超时销毁，stdout/stderr 双线程读取
- Termux `android-tools 37.0.1` 的 aarch64 adb 连同 57 个依赖库一起打进 APK（`android/tools/` 有完整的依赖收拢与重建脚本）
- `MainActivity` 的 `Bridge` 新增 `adbInfo/adbDiag/adbPair/adbConnect/adbDisconnect/adbDevices/adbKill/adbShell/localIp`
- 修 `Method not found`：`@JavascriptInterface` 按「方法名 + 参数个数」匹配，JS 侧改为 `apply` 展开，严格按签名传 0/1/2 个参数
- 修链接器报错：彻底弃用 `patchelf`，改为只原地改写 `.dynstr` 里的 DT_NEEDED 字符串，ELF 结构不动（`libc++_shared.so` 保持原始 1,423,696 字节）
- 抽屉新增「无线调试 · 内置 adb」面板：配对地址 / 六位配对码 / 配对 / 连接 / 调试端口 / 设备 / 跑 id / 自检
- 新增自检：把 `adb version` 的完整原始输出落进可复制的文本框，排障不用再猜
- 自动填入本机局域网 IP，IP 变化时高亮提醒，只留端口手工填
- 连接成功后自动跑 `adb devices` 校验，取真实序列号并提示「可以跑 id 了」
- 真机验证：`adb version` → `exit 0`、`Running on Linux 5.15.180-android13-8 (aarch64)`，62 个库全部被链接器接受

### 已知限制

- 免费匿名隧道（Cloudflare quick / pinggy / localhost.run）都不稳定：Cloudflare 同 IP 会 429，pinggy 对浏览器 UA 插播 HTML 页，localhost.run 重连即换域名。要稳定需具名隧道 + 自有域名
- 无线调试需先配对再连接，配对端口与连接端口不是同一个

## v1.7.6 - 2026-12-04

- 引擎侧已能正常加载模型（日志 `model loaded` + `listening on http://127.0.0.1:8080`，约 10.9s）
- 新增 `httpRequest` Java 桥：WebView 页面是 `file://` origin，fetch 到 `http://127.0.0.1` 被网络策略/CORS 拦，改由原生 HttpURLConnection 发起、`evaluateJavascript` 异步回灌
- `/health` 探测与 `/v1/chat/completions` 请求均走桥，网页版无桥时回退 fetch
- `GGML_BACKEND_PATH` 改为单一路径（原先拼冒号会被当成一个不存在的目录名，报 `dlopen failed`）

## v1.7.5 - 2026-12-04

修 `no backends are loaded`（模型正常但引擎 12ms 退出）。

- 真因：新版 llama.cpp 的 ggml CPU 后端是运行时 dlopen 的插件（`libggml-cpu.so`），`ggml_backend_load_all()` 默认只扫可执行文件所在目录；v1.7.3 把可执行文件挪到 `nativeLibraryDir` 后，插件留在 `files/engine/lib`，两边对不上 → 后端一个都没加载
- `libggml-cpu.so / libggml-base.so / libggml.so / libc++_shared.so` 打包进 `lib/arm64-v8a/`，与可执行文件同目录
- 名字不合 `lib*.so` 规则的库（`libcrypto.so.3`、`libssl.so.3`）仍从 assets 解压到 `files/engine/lib`
- `LD_LIBRARY_PATH` 与 `GGML_BACKEND_PATH` 同时覆盖两个目录
- 新增 `build_apk.sh` 一键构建（含 native 库注入）

## v1.7.4 - 2026-12-04

- 引擎日志窗口 3 行 → 15 行，缓冲 40 → 80 行，露出被截掉的 `error loading model: ...` 具体原因
- 新增 `modelInfo()`：读 GGUF 头（magic / version / tensors / 字节数），启动失败时一并显示，用于区分「文件坏了」和「引擎不认」
- 启动判定文案去掉误导的「还没找到模型」，改为端口超时 + 文件头 + 日志尾巴三段式

## v1.7.3 - 2026-12-04

修「模型找到了但引擎起不来，报『还没找到模型』」。

- 真因：`llama-server` 放在 `files/engine/` 里 `execve`，Android 10+ 的 `untrusted_app` 域禁止执行应用私有目录二进制，直接 EACCES，进程从没起来过；前端等不到 8080 就猜了个"没找到模型"的错误文案
- 二进制改为打包成 `lib/arm64-v8a/libllama-server-bin.so` + `extractNativeLibs="true"`，从 `nativeLibraryDir` 执行；依赖 `.so` 仍由 assets 解压到 `files/engine/lib`，`LD_LIBRARY_PATH` 同时含两者
- 所有 `.so` 的 LOAD 对齐为 0x4000（16KB），兼容 Android 15/16 的 16KB page size
- `EngineManager` 增加 40 行环形日志 + `engineLog()` JS 接口，启动失败直接回显真实日志尾巴
- 启动等待从 ~10s 放宽到 ~35s；`statusJson` 补真实模型字节数，界面不再显示 `?`
- versionCode 1070300 / versionName 1.7.3

## v1.7.2 - 2026-12-04

修「选完 GGUF 进度条闪一下就关」。

- 病根是**时序**：1.7.1 把选文件和复制塞在一个回调里，前端先画浮层再弹选择器；用户取消或文件管理器返回 OK 但 `getData()` 为空时，Promise 立刻 resolve 成"已取消"，前端马上 `hideImportMask()`，看起来就是"闪一下关掉"
- 拆成两段：`pickGguf()` 只唤起选择器并回传 uri；`importGguf(uri)` 拿到 uri 后才开始复制、才显示进度条
- `uriFrom(Intent)` 兼容 `getData()` 为空时读 `getClipData()`
- 失败原因不再吞掉：明确区分"没拿到文件路径"与"打不开系统文件选择器：xxx"，都用 `addSys` 显示在聊天里
- Android versionCode 1070200 / versionName 1.7.2

## v1.7.1 - 2026-12-04

打开就进对话页，所有设置收进左上角菜单。

- 启动不再停在 setup 页：有模型自动加载，没模型也直接进聊天并提示去菜单导入
- 新增左上角 ☰ 抽屉菜单：添加 GGUF、上下文限制、GPU 层数、推理强度、Shizuku 权限、应用并重启引擎
- **GGUF 导入带进度条**：Java 侧按 `OpenableColumns.SIZE` 算百分比，复制时每 1% 回调一次 `window.__onModelProgress`，前端 0%→100% 实时画；完成后自动拉起引擎
- 引擎启动支持 `-c`（上下文）与 `-ngl`（GPU 层数），`EngineManager.startWithOptions(ctxSize, ngl, threads)`
- 推理强度映射到真实参数：不思考(enable_thinking=false/256/0.5)、低(384/0.6)、中(512/0.7)、高(768/0.7)、最高(1024/0.8)，存 localStorage，每条消息带上
- Android versionCode 1070100 / versionName 1.7.1

## v1.7.0 - 2026-12-04

AI 可以真的动手操作手机了。

- 新增 **DEV: 协议**：模型需要动设备时，单独输出一行 `DEV: input tap 500 800` 这样的命令，应用会执行并把真实输出回灌给它，再让它继续推理；一轮最多 3 条，防止死循环
- 新增 **设备控制面板**（聊天页「设备」按钮）：显示当前权限通道、手机型号与 Android 版本，可手敲命令、可一键截屏
- **权限通道三路**（优先级 Shizuku > root > Termux）：
  - `Shizuku`：内置 `ShizukuProvider` + `moe.shizuku.manager.permission.API_V23` 声明，App **直接出现在 Shizuku 应用授权列表**里；面板点「申请 Shizuku 权限」授权后走 `Shizuku.newProcess`，以 shell 身份执行，不需要 root、不需要 Termux
  - `root`：`su -c` 直接执行
  - `Termux` 兜底：借 `RUN_COMMAND` 跑 `rish -c`
  - 都没有时明确告诉你缺什么，不静默失败
- **安全双闸**：白名单只放 `input / am / cmd / dumpsys / wm / pm list / settings / screencap / getprop / ls / cat /proc / svc / monkey / uiautomator` 这类命令；`rm -rf`、`reboot`、`mkfs`、`dd`、卸载、禁用、清数据、写 `/system`、`setprop persist` 在 Java 层直接拒绝——不依赖界面确认，防止提示词注入把确认流程绕过去
- 每条命令执行前仍会弹系统确认框，显示命令原文和当前权限通道
- 桌面端同步：新增 `app/device.js`，本机走 `bash -lc` / `powershell`，本机装了 adb 且有已授权设备时自动走 `adb shell`；截屏用 `adb shell screencap` + `pull` 回传 base64
- Android versionCode 1070001 / versionName 1.7.0（Shizuku 通道为第二次重打包），静态资源后缀 `?v=1.7.0`
- **v1.7.0 第三次打包（1070002）修闪退**：`api:12.2.0` 的 AAR 不带 AIDL 类（只 5 个文件、无 aidl 目录），`ShizukuProvider` 初始化时 `NoClassDefFoundError` 直接崩，provider 没注册所以 Shizuku 列表也看不到。改 `api:13.1.5` + `aidl:13.1.5` + `provider:13.1.5`，执行改走 `Shizuku.bindUserService` + 自建 `ShellService`（shell 身份跑 `Runtime.exec`）
- 依赖：`dev.rikka.shizuku:api/aidl/provider:13.1.5`，aar 放 `android/libs/`

## v1.6.6 - 2026-11-29

修「点选择本地 GGUF 没反应」这个硬 bug。

- **Android 端根本没有实现导入**：`android-api.js` 里 `addModel` 直接 `return Promise.resolve(null)`，所以按钮点了跟没点一样。现在接上系统文件选择器（`ACTION_OPEN_DOCUMENT`），选完把文件复制进 App 私有目录 `files/models`，返回真实路径/大小，并自动启动引擎进入聊天
- 导入放到后台线程做，几百 MB 的模型复制不会卡住界面
- 选错文件类型（不是 `.gguf`）会明确提示，不再静默吞掉
- 桌面端给 `model:add` 加了异常兜底：`dialog` 打不开时返回 `{error}`，前端弹窗告诉你原因，而不是什么都没发生
- 桌面端返回结果补上 `dir` 字段，导入后模型列表能显示所在目录
- 导入成功后自动拉引擎进聊天，不用再手动点第二次
- 补 `READ_EXTERNAL_STORAGE`（仅 ≤ Android 12 生效）作为老系统兜底；Android 10+ 走 SAF 不需要这个权限
- 版本 1.6.6 / versionCode 1066000

## v1.6.5 - 2026-11-29

修 bug 版本，不动架构。

- 修 Android 端接口和现实对不上：`android-api.js` 还在提示用户去 Termux 里手动起 llama-server，但 1.6.1 起引擎已经内置。现在启动改为调用 Java 侧的 `engineStart()`，然后轮询 `/health` 最多 9 次，失败时按「没有模型」和「引擎没解压」分别给提示
- 修「有账号就再也进不去账号页」：顶栏新增账号按钮，显示当前昵称，点开可切换账号（本地账号要验 PIN）、新建账号、关闭面板
- 修 Android 端 `init()` 把引擎状态写死成「Termux 里的本地模型」，现在读 `engineStatus()` 的真实模型名
- Android versionCode 1065000 / versionName 1.6.5，静态资源后缀 `?v=1.6.5`
- 桌面端版本号同步到 1.6.5

## v1.6.0 - 2026-11-28

账号系统：首次启动不再直接进 setup，先过账号引导。

- 新增「设置账号」引导页，二选一：本地账号（离线创建）或 GitHub 账号（设备码授权）
- 两种方式都必须通过滑块人机验证：看轨迹而不是看点没点到
  - 判为机器人：纵向抖动 < 1.6px 且落点偏差 < 1.2px（轨迹笔直、正好停在中心）
  - 判为人类：手抖 > 1.6px，或速度有明显快慢变化，或落点偏 1.5px 以上
  - 拖动时长不足 140ms 直接拒绝
- 本地账号：昵称 + PIN，PIN 用 PBKDF2-SHA256 迭代 10 万次哈希后存本机，不写明文
- 创建后给一次性恢复码（20 位、带分隔符），PIN 丢失或改 PIN 只能靠它
- GitHub 账号：走 OAuth Device Flow，8 位设备码在浏览器授权，token 只存在本机
- 账号文件 `profiles.json` 落在 userData 目录，权限 0600

Android WebView 版暂未接入账号（`android-api.js` 没有 profile 接口，引导会自动跳过）。

## v1.5.0 - 2026-11-28

里程碑版本：四端统一到 1.5.0 正式版。**无功能变更**，只做版本号统一与全平台重新打包。

- 网页浏览版 / Android / Linux / Windows / macOS 全部统一到 1.5.0
- Android versionCode 1050000（可直接覆盖安装 1.4.x，签名不变）
- 静态资源后缀升到 `?v=1.5.0`，避免浏览器 / WebView 缓存旧 JS
- 官网下载区、手册页、备用站链接统一指向 `v1.5.0` 资产

功能沿用 v1.4.4：四端覆盖、中英双语切换、深度思考、联网搜索、多模态看图、完全离线无需 API Key。

## v1.4.4 - 2026-11-27

语言按钮改为显示当前语言：中文界面写「中」，英文界面写 `EN`。

- 之前按钮显示的是“即将切到的语言”（中文界面显示 EN），容易被读成反的；现在按钮直接标出当前语言
- 三端同步（网页版 / Android WebView / 桌面端 Electron）
- 静态资源版本后缀升到 `?v=1.4.4`，避免旧 JS 缓存
- Android versionCode 1040400

## v1.4.3 - 2026-11-27

全平台界面加中英双语切换（i18n），四端界面文案对齐。

### 双语切换
- 右上角新增语言按钮：中文界面显示 `EN`，英文界面显示 `中`，点击即时切换
- 选择记在 `localStorage['tih-lang']`，下次打开沿用上次的语言
- 静态文案走 `data-i18n` 属性，动态状态/提示/徽标/按钮文案走 `I18N.tx()` 规则表，模型目录带 `tierEn` / `noteEn` 英文字段
- 模型系统提示同步双语：英文界面下让模型用英文回答

### 四端覆盖
- 网页浏览版 `docs/web/`：新增 `i18n.js`，`index.html` 静态文本全部挂 key
- Android WebView（`android/assets/`）
- 桌面端 Electron（`app/renderer/`）
- 静态资源加 `?v=1.4.3` 后缀，避免浏览器/WebView 缓存旧 JS

### 版本
- 桌面端 1.4.3，Android versionCode 1040300 / versionName 1.4.3

## v1.4.0 - 2026-11-26

新增「深度思考」和「联网搜索」，四平台同步。

### 深度思考
- 请求带 `chat_template_kwargs.enable_thinking = true`，支持思考的模型（Qwen3、DeepSeek-R1 蒸馏等）会先吐 `reasoning_content`
- 客户端把 `reasoning_content` 单独收进气杯上方一个灰色思考框，正文照常流式输出；不支持思考的模型（Qwen2.5 等）自动降级成普通回复，不会报错
- Android 走 `window.__onThink` + `sendThink()`，桌面端走 SSE 解析后 `chat:chunk` 事件

### 联网搜索
- 输入框旁新增「联网」开关，开了之后先搜一遍再把结果喂给模型，并要求它在句末标注来源编号
- 搜索源全部免费、不需要 API key：**Bing（cn.bing.com）优先** → DuckDuckGo HTML → 中文维基百科 API，三级回退
- Android 在 Java 侧抓取与解析（`webSearch(query, cbId)`），绕开 WebView 的跨域限制；桌面端在主进程里做
- 搜索失败或没结果时静默降级，照常只靠模型自身知识回答

### 其他
- 版本号统一 1.4.0，Android versionCode 7
- 「SocketTimeoutException 之后还能继续对话」属于本地推理慢导致的软超时，本次不改；深度思考开关打开后等待期间会先有思考文字，观感更好

## v1.3.0 - 2026-11-26

正式版。四平台统一到 1.3.0，修掉回复开头的 `null`。

### 修复
- **流式回复开头多出一个 `null`**：llama.cpp 的 SSE 分片里 `choices[0].delta.content` 首片常是 JSON `null`，Android 的 `optString` 会把它转成字符串 `"null"` 再拼进正文。改成先判 `isNull()`，空片直接丢弃
- 桌面端同样加了一层类型守卫，`message.content` 非字符串时按空处理

### 打包
- Android：`TermuxAIHarness-1.3.0-android.apk`（versionCode 6）
- Linux：`TermuxAIHarness-1.3.0-linux-x86_64.AppImage`
- Windows：`TermuxAIHarness-1.3.0-win-x64.zip`（免安装，内含 exe）
- macOS：`TermuxAIHarness-1.3.0-mac-x64.zip`、`TermuxAIHarness-1.3.0-mac-arm64.zip`（未签名，首次打开需右键 → 打开）
- 校验和：`SHA256SUMS-1.3.0.txt`

## v1.0.2.7 - 2026-11-26

预发布。修「已经显示已连上，但发消息报『连不上』」。

### 根因
Termux 日志里三处 `stop: cancel task` 都发生在请求开始后约 12 秒，`n_tokens` 只到 32/38。
这不是网络断了，是 APK 的 `readTimeout` 只有 12 秒：3B 模型在手机上首个 token 出得慢，客户端先超时断开，服务端记成 cancel。`/v1/models` 探测很快，所以状态灯一直是绿的。

### 修复
- 聊天改为 **SSE 流式**：新增 `chatStream(messagesJson, cbId)`，逐行读 `data:` 增量，每个 token 立刻推给界面（`window.__onChunk`）
- `readTimeout` 提到 180 秒、`connectTimeout` 10 秒；流式下每 token 都有数据，实际不会触发超时
- 出错时不再一律说「连不上」，而是显示 `请求中断：<异常名> <原因>` 或 `HTTP <code>：<服务端原文>`
- 气泡边流边涨，不用干等整段返回

## v1.0.2.6 - 2026-11-26

预发布。修「点保存时斜杠 v1 自动消失」。

### 修复
- **真正的根因找到了**：不是输入法，也不是路径解析。`index.html` 里 `['addr-host', 'addr-port'].forEach(...)` 紧跟在上一行的函数表达式赋值后面，缺少分号，被 JS 解析成 `函数[...]` 下标访问，得到 `undefined` 再调 `.forEach` 直接抛错。脚本从这里中断，后面的「保存 / 打开 Termux / 启动引擎」按钮全部没绑上事件，所以点保存既没反应、也像是 `/v1` 被吞了
- 该行前补分号，脚本跑通；`probe()` 正常执行，状态灯与地址不再停在初始「检测中…」

### 变化
- 设置面板改成「主机」+「端口」两个输入框，中间冒号、右侧 `/v1` 是静态后缀，路径不再参与解析，物理上不可能丢
- 新增 Java 接口 `setHostPort(host, port)`，内部强制路径为 `/v1`
- 地址预览与状态胶囊统一读 Java 返回的 `url`（恒含 `/v1`）

## v1.0.2.5 - 2026-11-26

预发布。补 `/v1` 后缀输不进去这件事。

### 修复
- **地址里的路径被吞了**：v1.0.2 的 `setEndpoint` 里有一行 `indexOf('/')` 截断，把 `/v1` 直接砍掉，所以无论怎么填，保存后都只剩 `host:port`。现在 host、port、path 三段分开存，`/v1` 原样保留
- 输入框 `inputmode` 从 `url` 改成 `text`，部分输入法的 URL 键盘不给斜杠
- 只写 `192.168.1.40:8080` 也行，保存时自动补 `/v1`；填了 `/v1/chat/completions` 这种完整端点会自动削回 `/v1`
- 面板加「补上 /v1」按钮，不用手动打斜杠

### 不变
- 默认 `127.0.0.1:8080/v1`，端口被占用按序试 `8081`–`8091`
- 地址存 `SharedPreferences`，状态灯只在 `/v1/models` 真返回时才绿
- 签名沿用 v1.0.1 / v1.0.2，可直接覆盖安装

## v1.0.2 - 2026-11-26

安卓端补上接口地址设置，不再只会连 `127.0.0.1:8080`。

### 新增
- 右上角状态胶囊可点：弹出底部面板，直接输入 `192.168.1.40:8080`，保存即生效并立即重连
- 默认仍是 `127.0.0.1:8080`；连不上时按序试 `8081`–`8091`
- 地址持久化在 `SharedPreferences`，重启 App 不用重填
- 「恢复 127.0.0.1:8080」一键回到默认

### 修复
- 状态灯不再假绿：只有 `/v1/models` 真返回模型列表才变绿，否则红灯并显示当前地址
- 面板的 `.hidden` 被 `.sheet-mask{display:flex}` 覆盖，导致设置面板一开就挡在首屏；改为 `!important` 失效

### 安装
APK 沿用 v1.0.1 的签名，可直接覆盖安装，不用先卸载。桌面端三个平台没有改动，仍是 v1.0.1 的包。

## v1.0.1 - 2026-11-26

修一条把聊天当命令跑的路径，外加 3B 模型的实测记录。

### 修复
- **回复分流**：模型输出改为 `CMD:` / `TEXT:` 前缀协议。`TEXT:` 直接打印成回答，永不进入 shell；`CMD:` 才展示、确认、执行。之前任何回复都被当命令跑，问一句"你是什么模型"会得到 `command not found`
- **无前缀兜底**：模型忘记加前缀时按形状判断——多行文字当回答，单行且首词是真实可执行命令才当命令。判断出错时宁可打印文字，不会误执行
- **兼容旧标记**：`【CMD】`、`【TEXT】`、`CMD：`（全角冒号）、`[CMD]` 全部能识别，不用改模型习惯
- **字段兜底**：读取回复时同时尝试 `.choices[0].message.content` 与 `.choices[0].text`，兼容不同 llama.cpp 构建的返回格式
- Windows PowerShell 版同步上述逻辑，`ConvertFrom-Reply` 负责分流

### 图形界面（GUI）
- 新增 Electron 桌面应用 `app/`：模型扫描 → 自动下载 → 拉起 `llama-server` → 自动进聊天，全程无感
- 启动即自动：本地有 1 个模型直接用，有 2 个以上让你挑，没有就按内存从官网 6 个里选推荐档自动下载
- `8080` 被占用时自动顺延到 `8081~8091`，不再直接报 `couldn't bind HTTP server socket`
- 交付 5 个二进制：Android APK、Windows x64 zip、macOS x64/arm64 zip、Linux AppImage + deb，全部挂在 v1.0.1 这一版
- Android APK 是界面壳：不内嵌 llama.cpp，通过 `127.0.0.1` 连 Termux 里的引擎，可用 RUN_COMMAND 让 Termux 代启服务

### 模型
- 高配档改用 **Qwen2.5-3B-Instruct Q4_K_M**（约 1.8~2.1GB），比 1.5B 明显更能守格式、少复读
- 荣耀平板 X9 实测（Qwen2.5-3B Q4_K_M，`-c 2048`）：常规 9–15 token/s，短提示命中缓存时可冲到 46–50 token/s
- 注意：3B 常驻内存约 2.2~2.6GB，平板同时开其他应用容易被 Android 杀进程，建议 `-t 4` 限线程并在空闲内存充足时启动

### 文档
- README 增加「聊天和命令走两条路」小节与分流版链路图
- MODELS.md 补充实测速度与线程建议

## v1.0.0 - 2026-11-25

首个公开版本。同日补充 Windows 与 Linux/macOS 适配，版本号不变。

### 新增
- `termuxai`：基于本地 llama.cpp 服务的离线聊天客户端，支持多轮上下文
- `termuxai-harness`：自然语言转 shell 命令的 Agent，命令展示 + 人工确认后才执行
- 失败回灌重试：命令执行失败后把输出交回模型重试，上限可配
- 高危命令黑名单：递归删除、磁盘格式化、关机重启、`chmod 777 /`、fork bomb 等直接拒绝
- 环境变量覆盖接口地址、模型名、温度、超时与重试次数
- `install.sh` 一键安装，自动补 `curl`、`jq` 依赖
- MIT 许可协议

### 跨平台
- `install.sh` 增加平台检测：Termux 装 `$PREFIX/bin`，Linux/macOS 默认装 `~/.local/bin`，支持 `--system` 装 `/usr/local/bin`
- 新增 `windows/termuxai.ps1` 与 `windows/termuxai-harness.ps1`，PowerShell 5.1+ / 7+ 可用，`Invoke-RestMethod` + `ConvertTo-Json` 替代 curl + jq
- 新增 `windows/install.ps1`，装到 `%LOCALAPPDATA%\TermuxAI\bin`、生成 `.cmd` 启动器、写用户级 PATH
- Windows 侧独立的高危黑名单：`Remove-Item -Recurse`、`format`、`diskpart`、`Clear-Disk`、`shutdown`、`reg delete`、`Set-ExecutionPolicy Unrestricted` 等
- 新增 `PLATFORMS.md`，逐平台记录安装差异与排错

### 已知限制
- 黑名单是模式匹配，不是沙箱，不能覆盖所有危险命令
- 上下文仅存在于内存，退出后清空
- 仅适配 OpenAI 兼容的 `/v1/chat/completions` 接口
