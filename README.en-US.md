<div align="center">

<img src="build/icons/logo-lockup.png" width="560" alt="Termux AI Harness" />

**Turn any machine into an offline AI terminal**

Local llama.cpp inference · zero API keys · works without a network

<br />

[![Latest Release](https://img.shields.io/github/v/release/Huangqia123/termux-ai-harness?style=for-the-badge&label=Latest&color=8957e5)](https://github.com/Huangqia123/termux-ai-harness/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Huangqia123/termux-ai-harness/total?style=for-the-badge&label=Downloads&color=3fb950)](https://github.com/Huangqia123/termux-ai-harness/releases)
[![Stars](https://img.shields.io/github/stars/Huangqia123/termux-ai-harness?style=for-the-badge&label=Stars&color=e3b341)](https://github.com/Huangqia123/termux-ai-harness/stargazers)
[![License](https://img.shields.io/badge/License-MIT-58a6ff?style=for-the-badge)](LICENSE)

[![Platforms](https://img.shields.io/badge/platform-Android%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Web-6e7681?style=for-the-badge)](#-download-and-install)
[![Offline](https://img.shields.io/badge/inference-100%25%20local-3fb950?style=for-the-badge)](#-how-it-stays-offline)

[Website](https://huangqia123.github.io/termux-ai-harness/) · [Manual](https://huangqia123.github.io/termux-ai-harness/manual/) · [Download](#-download-and-install) · [FAQ](#-faq)

[![简体中文](https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.md)
[![繁體中文](https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.zh-TW.md)
[![English (US)](https://img.shields.io/badge/English%20%28US%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-US.md)
[![English (UK)](https://img.shields.io/badge/English%20%28UK%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-GB.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-%E2%9C%93-58a6ff?style=for-the-badge)](README.fr.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-%E2%9C%93-58a6ff?style=for-the-badge)](README.es.md)
[![العربية](https://img.shields.io/badge/%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-%E2%9C%93-58a6ff?style=for-the-badge)](README.ar.md)

</div>

---

> **v2.1.5 is out (26 Dec 2026)**: the headline feature is **"everything is a plugin"** — a built-in plugin engine with native plugins, a DeepSeek Harness (DSH) plugin bridge and an official plugin marketplace. Browse, install and run plugins with `termuxai plugin`, and let the agent call them via `TOOL:`. Android / desktop / iOS / HarmonyOS are bumped to 2.1.5.<br>Download: [Releases v2.1.5](https://github.com/Huangqia123/termux-ai-harness/releases/tag/v2.1.5) · Plugin market: [plugins/](https://huangqia123.github.io/termux-ai-harness/plugins/) · Checksums: [SHA256SUMS-2.1.5.txt](https://github.com/Huangqia123/termux-ai-harness/releases/download/v2.1.5/SHA256SUMS-2.1.5.txt)

## Project Overview 🧊

**Termux AI Harness** is an AI terminal that runs on your own device. It uses the `llama-server` from [llama.cpp](https://github.com/ggml-org/llama.cpp) as the inference backend and puts a command-running chat client in front of it — everything stays on `127.0.0.1`, so it works without a network.

It is not a "web wrapper"; it is a terminal that actually gets work done: your words and the commands it wants to run are kept separate, `CMD:` is shown to you first, and it only runs after you press `y`.

<table>
<tr>
<td width="50%" valign="top">

### 🔒 Fully offline

Models, inference, and chat history stay on your machine. No API keys, no quotas, no "server busy".

</td>
<td width="50%" valign="top">

### 🧠 Ready automatically

Finds `llama-server` automatically, scans local GGUF files, downloads models in one click, moves to the next port if one is taken, and opens the chat as soon as it is ready.

</td>
</tr>
<tr>
<td valign="top">

### 💻 Gets work done

`TEXT:` answers directly; `CMD:` is shown before it runs; dangerous commands (`rm -rf`, `mkfs`, `dd`) are blocked outright.

</td>
<td valign="top">

### 🖥️ Five platforms, one codebase

Android / Linux / Windows / macOS / Web — the same renderer and the same protocol.

</td>
</tr>
</table>

## ✨ Features

| Capability | Description |
| :--- | :--- |
| **Deep thinking** | Sends `chat_template_kwargs.enable_thinking`; thinking-capable models (Qwen3 / DeepSeek-R1 distill) emit `reasoning_content` first, which is collected in a separate grey thinking box; models without support fall back automatically |
| **Web search** | The “Web” toggle next to the input box uses Bing → DuckDuckGo → Chinese Wikipedia as a three-level fallback, all free and keyless; results are fed to the model with a request to cite sources |
| **Image input** | The “Image” button next to the input box supports `Ctrl+V` paste and drag-and-drop; images are scaled to a 1024 px longest side and converted to JPEG, then sent via the OpenAI `image_url` protocol; requires a multimodal `llama-server` |
| **Web page reader** | Include a URL in chat and the app opens it in a real offscreen window, extracts the rendered body text plus a first-screen screenshot, and passes them to the model — no third-party API |
| **Multilingual UI** | 简体中文 · 繁體中文 · English (US) · English (UK) · Français · Español · العربية; static text uses `data-i18n`, dynamic messages use `I18N.tx()`, and the language choice is stored in `localStorage` |
| **Model management** | Recommends tiers by RAM, lists candidate GGUF files, shows size and quantization; pick one and it downloads itself |

| **Phone control** | Since v1.7.0: when the model outputs commands like `DEV: input tap 500 800`, the app actually runs them and feeds the shell output back. Permission order: **Shizuku** first (built-in `ShizukuProvider`, the app appears directly in Shizuku's authorization list, then uses `Shizuku.newProcess`), then root (`su -c`), and finally Termux `rish` as fallback; allowlist + denylist are both enforced in Java, without relying on UI confirmation |

## 🖼️ Interface

<div align="center">

**Desktop (Linux / Windows / macOS)**

<img src="docs/img/ui-desktop.png" width="880" alt="Desktop interface" />

**Web version (open in a browser and connect to local llama-server)**

<img src="docs/img/ui-web.png" width="880" alt="Web interface" />

</div>

## 📦 Download and Install

> [!IMPORTANT]
> All installers are on the [Releases](https://github.com/Huangqia123/termux-ai-harness/releases/latest) page with a `SHA256SUMS` checksum file. Android builds use a **fixed signing key**, so they can be installed over older versions.

| Platform | File | Notes |
| :--- | :--- | :--- |
| 🤖 **Android** | `TermuxAIHarness-x.y.z-android.apk` | About 13 MB, with `llama-server` embedded (a 90 KB launcher + 9 runtime libraries). Requires Android 7.0+ (API 24); opening it after install extracts the engine automatically. Models are separate: put them in `files/models` and start |
| 🐧 **Linux** | `TermuxAIHarness-x.y.z-linux-x86_64.AppImage` | About 100 MB; `chmod +x` then double-click to run, no dependency install needed |
| 🪟 **Windows** | `TermuxAIHarness-x.y.z-win-x64.zip` | About 100 MB; unzip and run. `windows/install.ps1` in the repo root can create Start Menu shortcuts |
| 🍎 **macOS** | `TermuxAIHarness-x.y.z-mac-arm64.zip` / `-mac-x64.zip` | Separate Apple silicon and Intel builds. Unsigned; on first launch use right-click → Open |
| 🌐 **Web** | `docs/web/` | Nothing to install: open the static page in a browser and enter the local `llama-server` address |

Checksum example:

```bash
sha256sum -c SHA256SUMS-1.6.5.txt
```

## 🚀 Quick Start

**1. Prepare the inference backend**

```bash
# On any platform, put llama-server on PATH or in ~/.local/bin
# https://github.com/ggml-org/llama.cpp/releases
llama-server --version
```

**2. Launch the app**

Open the AppImage / zip / APK directly. The app scans for models and locates `llama-server` itself; if port 8080 is taken it moves on to 8081–8091.

**3. Command line (Termux / Linux)**

```bash
git clone https://github.com/Huangqia123/termux-ai-harness.git
cd termux-ai-harness
./install.sh          # build and install Rust termuxai / termuxai-harness / taih-gateway
termuxai              # connect to the local llama-server and chat
```

## 🔌 Plugins (2.1.5 · Everything is a plugin)

Since 2.1.5 the Rust core ships a plugin engine: native plugins add tools, skills and prompt text; the built-in `dsh` bridge reuses DeepSeek Harness (DSH) Cordis plugins; and the official plugin market installs them in one command. See the [plugin market](https://huangqia123.github.io/termux-ai-harness/plugins/).

```bash
termuxai plugin list                          # list installed plugins
termuxai plugin market --refresh              # refresh the official market index
termuxai plugin install hello                 # install the official example plugin
termuxai plugin run hello.greet Huangqiao     # run a plugin tool
termuxai plugin dsh add dshmarket --profile headless
termuxai plugin dsh run "summarize this repo" --profile headless
```

The agent (`termuxai-harness`) injects enabled plugins into its system prompt and can call plugin tools with `TOOL: <plugin>.<tool> <input>`.

## 🧩 Model Tiers

| Tier | Target device | Recommended model | Size | Context |
| :--- | :--- | :--- | :--- | :--- |
| Lightweight | 4 GB RAM class | Qwen2.5-0.5B-Instruct | ~0.4 GB | 1024 |
| Balanced | 6–8 GB RAM class | Qwen2.5-1.5B-Instruct | ~1.1 GB | 1024 |
| High-end | 8 GB+ RAM class | Qwen2.5-3B-Instruct Q4_K_M | ~2.0 GB | 2048 |

See [MODELS.md](MODELS.md) for details. Compared with 1.5B, the most valuable thing about 3B is not speed but **format discipline** — 1.5B often forgets the `CMD:` / `TEXT:` prefix protocol, while 3B almost always keeps it, with a noticeably lower misjudgment rate.

## 🗂️ Project Layout

```text
termux-ai-harness/
├── app/                 # Electron desktop app (main / preload / renderer / web.js)
├── android/             # Android WebView shell (built directly with aapt2 + d8 + apksigner, no Gradle)
├── docs/
│   ├── index.html       # Website (Chinese/English, live download stats from Releases)
│   ├── web/             # Web UI
│   ├── manual/          # 20-page Chinese manual
│   └── backup/          # Backup site
├── rust/                # Rust core: termuxai / termuxai-harness / taih-gateway (2.1.0+)
├── plugins/hello/       # 官方示例原生插件 (2.1.5+)
├── bin/                 # termuxai / termuxai-harness launchers
├── windows/             # PowerShell install and launch scripts
├── install.sh           # Termux / Linux installer
├── download-models.sh   # Model downloader
└── build/icons/         # App icons
```

## 🛠️ Build from Source

```bash
# Desktop app (current platform)
cd app
npm install
npm run dist

# Android (requires android-sdk build-tools 34 + JDK)
cd android && cat BUILD.md

# Rust CLI and cloud gateway (requires Rust toolchain)
cargo build --release
cargo test --offline
```

Desktop builds for all three platforms are produced by `electron-builder` (`app/dist-app/`); Android goes through `aapt2 → d8 → zipalign → apksigner`. **Signing must keep using `android/signing/termux-ai-harness.keystore`** — changing the key prevents existing users from installing an upgrade.

## 🔍 How It Stays Offline

- Inference: local `llama-server`, OpenAI-compatible `/v1/chat/completions`, SSE streaming
- Chat: lives only in memory and local `localStorage` / `userData`, never uploaded
- Models: GGUF files stay local; the app only scans and recommends them
- Web search: **only triggered when the toggle is on**; uses public Bing / DuckDuckGo / Wikipedia endpoints, no keys needed
- Web page reader: an offscreen `BrowserWindow` loads the page locally; `executeJavaScript` extracts the body text and `capturePage()` saves a screenshot to `userData/shots/`

## ❓ FAQ

<details>
<summary><b>Can it start without llama-server?</b></summary>

Yes. The UI opens normally and tells you exactly what is missing; add it and restart the engine.
</details>

<details>
<summary><b>Why does a reply start with null / an empty chunk?</b></summary>

Fixed in 1.3.0: llama.cpp's first SSE `delta.content` chunk is often JSON `null`; empty chunks are now dropped.
</details>

<details>
<summary><b>Android installs but the model will not open?</b></summary>

Since v1.6 the APK embeds `llama-server` (~13 MB, with 9 runtime libraries), and opening the app automatically extracts the engine. Models are still separate: put a GGUF in `files/models` or choose one on the start page. Only old versions (the 44 KB UI shell) need a separately installed `llama-server`.
</details>

## 📄 License and Credits

- Project: [MIT](LICENSE) © Huangqia123
- Inference engine: [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT)
- Models: [Qwen2.5 series](https://huggingface.co/Qwen) (Apache-2.0)
- Font and icon licenses: see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

<div align="center">
<br />
<sub>Built for people who want their AI to work when the network doesn't.</sub>
</div>
