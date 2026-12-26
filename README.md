<div align="center">

<img src="build/icons/logo-lockup.png" width="560" alt="Termux AI Harness" />

**把任何一台机器变成离线 AI 终端**

本地 llama.cpp 推理 · 零 API Key · 断网照常干活

<br />

[![Latest Release](https://img.shields.io/github/v/release/Huangqia123/termux-ai-harness?style=for-the-badge&label=Latest&color=8957e5)](https://github.com/Huangqia123/termux-ai-harness/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Huangqia123/termux-ai-harness/total?style=for-the-badge&label=Downloads&color=3fb950)](https://github.com/Huangqia123/termux-ai-harness/releases)
[![Stars](https://img.shields.io/github/stars/Huangqia123/termux-ai-harness?style=for-the-badge&label=Stars&color=e3b341)](https://github.com/Huangqia123/termux-ai-harness/stargazers)
[![License](https://img.shields.io/badge/License-MIT-58a6ff?style=for-the-badge)](LICENSE)

[![Platforms](https://img.shields.io/badge/platform-Android%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Web-6e7681?style=for-the-badge)](#-下载安装)
[![Offline](https://img.shields.io/badge/inference-100%25%20local-3fb950?style=for-the-badge)](#-它是怎么做到离线的)

[官网](https://huangqia123.github.io/termux-ai-harness/) · [使用手册](https://huangqia123.github.io/termux-ai-harness/manual/) · [下载](#-下载安装) · [常见问题](#-常见问题)

[![简体中文](https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.md)
[![繁體中文](https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.zh-TW.md)
[![English (US)](https://img.shields.io/badge/English%20%28US%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-US.md)
[![English (UK)](https://img.shields.io/badge/English%20%28UK%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-GB.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-%E2%9C%93-58a6ff?style=for-the-badge)](README.fr.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-%E2%9C%93-58a6ff?style=for-the-badge)](README.es.md)
[![العربية](https://img.shields.io/badge/%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-%E2%9C%93-58a6ff?style=for-the-badge)](README.ar.md)

</div>

---

> **v2.1.5 已发布（2026-12-26）**：核心更新「万物皆插件」——内置插件引擎支持原生插件、DeepSeek Harness (DSH) 插件桥接与官方插件市场；`termuxai plugin` 一条命令浏览 / 安装 / 运行插件，Agent 支持 `TOOL:` 调用。Android / 桌面端 / iOS / HarmonyOS 同步升至 2.1.5。<br>下载：[Releases v2.1.5](https://github.com/Huangqia123/termux-ai-harness/releases/tag/v2.1.5) · 插件市场：[plugins/](https://huangqia123.github.io/termux-ai-harness/plugins/) · 校验：[SHA256SUMS-2.1.5.txt](https://github.com/Huangqia123/termux-ai-harness/releases/download/v2.1.5/SHA256SUMS-2.1.5.txt)

## 项目概述 🧊

**Termux AI Harness** 是一个跑在你自己设备上的 AI 终端。它把 [llama.cpp](https://github.com/ggml-org/llama.cpp) 的 `llama-server` 当推理后端，前面套一个会执行命令的聊天客户端 —— 全程 `127.0.0.1`，不联网也能用。

它不是一个"套壳网页"，而是一个真的能干活的终端：你说的话和你要它执行的命令分开走，`CMD:` 会先摆出来给你看，你按 `y` 才真的执行。

<table>
<tr>
<td width="50%" valign="top">

### 🔒 完全离线

模型、推理、对话记录都在本机。没有 API Key，没有额度，没有"服务器繁忙"。

</td>
<td width="50%" valign="top">

### 🧠 自动就绪

自动找 `llama-server`、自动扫本地 GGUF、一键下模型、端口被占自动顺延，起来就进聊天。

</td>
</tr>
<tr>
<td valign="top">

### 💻 会干活

`TEXT:` 直接回答，`CMD:` 先展示再执行，危险命令（`rm -rf`、`mkfs`、`dd`）直接拦下。

</td>
<td valign="top">

### 🖥️ 五端同源

Android / Linux / Windows / macOS / 网页版，同一套 renderer，同一套协议。

</td>
</tr>
</table>

## ✨ 功能

| 能力 | 说明 |
| :--- | :--- |
| **深度思考** | 请求带 `chat_template_kwargs.enable_thinking`，支持思考的模型（Qwen3 / DeepSeek-R1 蒸馏）先吐 `reasoning_content`，单独收进灰色思考框；不支持的模型自动降级 |
| **联网搜索** | 输入框旁「联网」开关，Bing → DuckDuckGo → 中文维基百科 三级回退，全部免费、不需要 Key，结果喂给模型并要求标注来源 |
| **看图** | 输入框旁「图片」按钮，支持 `Ctrl+V` 粘贴与拖拽，图片压到最长边 1024 转 JPEG，走 OpenAI `image_url` 协议；需要开多模态的 `llama-server` |
| **网页读取** | 聊天里带网址，应用用离屏窗口真实打开它，取渲染后正文 + 首屏截图交给模型，不经过任何第三方 API |
| **多语言界面** | 简体中文 · 繁體中文 · English (US) · English (UK) · Français · Español · العربية；静态文案走 `data-i18n`，动态提示走 `I18N.tx()`，语言状态记在 `localStorage` |
| **模型管理** | 按内存推荐档位、列出候选 GGUF、显示体积与量化方式，选完自己下 |

| **操控手机** | v1.7.0 起：模型输出 `DEV: input tap 500 800` 这类命令，应用真的执行并把 shell 输出回灌。权限首选 **Shizuku**（内置 `ShizukuProvider`，App 直接出现在 Shizuku 授权列表，授权后走 `Shizuku.newProcess`），其次 root（`su -c`），最后 Termux `rish` 兜底；白名单 + 黑名单双闸在 Java 层硬拦，不依赖界面确认 |

## 🖼️ 界面

<div align="center">

**桌面端（Linux / Windows / macOS）**

<img src="docs/img/ui-desktop.png" width="880" alt="桌面端界面" />

**网页版（浏览器打开，连本机 llama-server）**

<img src="docs/img/ui-web.png" width="880" alt="网页版界面" />

</div>

## 📦 下载安装

> [!IMPORTANT]
> 所有安装包都在 [Releases](https://github.com/Huangqia123/termux-ai-harness/releases/latest) 页面，附带 `SHA256SUMS` 校验文件。Android 包**签名固定**，可直接覆盖升级旧版本。

| 平台 | 文件 | 说明 |
| :--- | :--- | :--- |
| 🤖 **Android** | `TermuxAIHarness-x.y.z-android.apk` | 约 13 MB，已内嵌 `llama-server`（90 KB 启动器 + 9 个运行时库）。要求 Android 7.0+（API 24），装完打开自动解压引擎；模型需自备，放进 `files/models` 后启动 |
| 🐧 **Linux** | `TermuxAIHarness-x.y.z-linux-x86_64.AppImage` | 约 100 MB，`chmod +x` 后双击运行，无需安装依赖 |
| 🪟 **Windows** | `TermuxAIHarness-x.y.z-win-x64.zip` | 约 100 MB，解压即用；仓库根目录的 `windows/install.ps1` 可做开始菜单快捷方式 |
| 🍎 **macOS** | `TermuxAIHarness-x.y.z-mac-arm64.zip` / `-mac-x64.zip` | Apple 芯片与 Intel 双包。未签名，首次打开需右键 → 打开 |
| 🌐 **网页版** | `docs/web/` | 不用装任何东西，浏览器打开静态页，填上本机 `llama-server` 地址即可 |

校验示例：

```bash
sha256sum -c SHA256SUMS-1.6.5.txt
```

## 🚀 快速开始

**1. 准备推理后端**

```bash
# 任意平台，把 llama-server 放进 PATH 或 ~/.local/bin
# https://github.com/ggml-org/llama.cpp/releases
llama-server --version
```

**2. 启动应用**

AppImage / zip / APK 直接打开即可。应用会自己扫模型、自己拉 `llama-server`，8080 被占用自动顺延到 8081–8091。

**3. 命令行方式（Termux / Linux）**

```bash
git clone https://github.com/Huangqia123/termux-ai-harness.git
cd termux-ai-harness
./install.sh          # 构建并安装 Rust 版 termuxai / termuxai-harness / taih-gateway
termuxai              # 连接本地 llama-server 进入对话
```

## 🔌 插件（2.1.5 · 万物皆插件）

2.1.5 起内置插件引擎：原生插件可扩展工具、技能与提示词；内置 `dsh` 桥接直接复用 DeepSeek Harness (DSH) 的 Cordis 插件；官方插件市场一条命令安装。详见 [插件市场](https://huangqia123.github.io/termux-ai-harness/plugins/)。

```bash
termuxai plugin list                          # 查看已装插件
termuxai plugin market --refresh              # 刷新官方插件市场
termuxai plugin install hello                 # 安装官方示例插件
termuxai plugin run hello.greet 黄桥           # 运行插件工具
termuxai plugin dsh add dshmarket --profile headless
termuxai plugin dsh run "分析这个仓库" --profile headless
```

Agent 模式（`termuxai-harness`）会自动注入已启用插件，模型可用 `TOOL: <plugin>.<tool> <input>` 调用插件工具。

## 🧩 模型档位

| 档位 | 适用设备 | 推荐模型 | 体积 | 上下文 |
| :--- | :--- | :--- | :--- | :--- |
| 轻量 | 4 GB RAM 级 | Qwen2.5-0.5B-Instruct | ~0.4 GB | 1024 |
| 均衡 | 6–8 GB RAM 级 | Qwen2.5-1.5B-Instruct | ~1.1 GB | 1024 |
| 高配 | 8 GB+ RAM 级 | Qwen2.5-3B-Instruct Q4_K_M | ~2.0 GB | 2048 |

细节见 [MODELS.md](MODELS.md)。3B 相比 1.5B 最值的地方不是速度，而是**守格式** —— `CMD:` / `TEXT:` 前缀协议 1.5B 经常忘，3B 基本能守住，误判率明显下降。

## 🗂️ 目录结构

```text
termux-ai-harness/
├── app/                 # Electron 桌面端（main / preload / renderer / web.js）
├── android/             # Android WebView 壳（aapt2 + d8 + apksigner 直接构建，不需要 Gradle）
├── docs/
│   ├── index.html       # 官网（中英双语，下载数据实时拉 Releases）
│   ├── web/             # 网页版 UI
│   ├── manual/          # 20 页中文手册
│   ├── plugins/         # 插件市场（index.html + market.json + packages/）
│   └── backup/          # 备用站
├── rust/                # Rust core: termuxai / termuxai-harness / taih-gateway (2.1.0+)
├── plugins/hello/       # 官方示例原生插件 (2.1.5+)
├── bin/                 # termuxai / termuxai-harness 启动器
├── windows/             # PowerShell 安装与启动脚本
├── install.sh           # Termux / Linux 安装脚本
├── download-models.sh   # 模型下载
└── build/icons/         # 应用图标
```

## 🛠️ 从源码构建

```bash
# 桌面端（当前平台）
cd app
npm install
npm run dist

# Android（需要 android-sdk build-tools 34 + JDK）
cd android && cat BUILD.md

# Rust CLI 与云端网关（需要 Rust 工具链）
cargo build --release
cargo test --offline
```

桌面端三平台产物由 `electron-builder` 产出（`app/dist-app/`）；Android 走 `aapt2 → d8 → zipalign → apksigner`，**签名必须沿用 `android/signing/termux-ai-harness.keystore`**，换 key 会导致老用户无法覆盖安装。

## 🔍 它是怎么做到离线的

- 推理：本机 `llama-server`，OpenAI 兼容的 `/v1/chat/completions`，SSE 流式
- 对话：只在内存与本地 `localStorage` / `userData` 里，不上传
- 模型：GGUF 文件放本地，应用只负责扫描和推荐
- 联网搜索：**只有开关打开时才触发**，走公开的 Bing / DuckDuckGo / 维基接口，不需要任何 Key
- 网页读取：离屏 `BrowserWindow` 本机加载，`executeJavaScript` 取正文，`capturePage()` 截图落 `userData/shots/`

## ❓ 常见问题

<details>
<summary><b>没有 llama-server 能启动吗？</b></summary>

能。界面会正常打开并明确告诉你缺什么，补上后重启引擎即可。
</details>

<details>
<summary><b>回复开头出现 null / 空片？</b></summary>

1.3.0 已修：llama.cpp 的 SSE 首片 `delta.content` 常是 JSON `null`，现在空片直接丢弃。
</details>

<details>
<summary><b>Android 装完打不开模型？</summary>

从 v1.6 起 APK 已内嵌 `llama-server`（约 13 MB，含 9 个运行时库），装完打开会自动解压引擎；模型仍需自备，放进 `files/models` 或在启动页选 GGUF。老版本（44 KB 界面壳）才需要另外装 `llama-server`。
</details>

## 📄 许可与致谢

- 本项目：[MIT](LICENSE) © Huangqia123
- 推理引擎：[llama.cpp](https://github.com/ggml-org/llama.cpp)（MIT）
- 模型：[Qwen2.5 系列](https://huggingface.co/Qwen)（Apache-2.0）
- 字体与图标许可见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

<div align="center">
<br />
<sub>Built for people who want their AI to work when the network doesn't.</sub>
</div>
