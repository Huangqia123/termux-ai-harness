<div align="center">

<img src="build/icons/logo-lockup.png" width="560" alt="Termux AI Harness" />

**把任何一臺機器變成離線 AI 終端**

本地 llama.cpp 推理 · 零 API Key · 斷網照常幹活

<br />

[![Latest Release](https://img.shields.io/github/v/release/Huangqia123/termux-ai-harness?style=for-the-badge&label=Latest&color=8957e5)](https://github.com/Huangqia123/termux-ai-harness/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Huangqia123/termux-ai-harness/total?style=for-the-badge&label=Downloads&color=3fb950)](https://github.com/Huangqia123/termux-ai-harness/releases)
[![Stars](https://img.shields.io/github/stars/Huangqia123/termux-ai-harness?style=for-the-badge&label=Stars&color=e3b341)](https://github.com/Huangqia123/termux-ai-harness/stargazers)
[![License](https://img.shields.io/badge/License-MIT-58a6ff?style=for-the-badge)](LICENSE)

[![Platforms](https://img.shields.io/badge/platform-Android%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Web-6e7681?style=for-the-badge)](#-下載安裝)
[![Offline](https://img.shields.io/badge/inference-100%25%20local-3fb950?style=for-the-badge)](#-它是怎麼做到離線的)

[官網](https://huangqia123.github.io/termux-ai-harness/) · [使用手冊](https://huangqia123.github.io/termux-ai-harness/manual/) · [下載](#-下載安裝) · [常見問題](#-常見問題)

[![簡體中文](https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.md)
[![繁體中文](https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.zh-TW.md)
[![English (US)](https://img.shields.io/badge/English%20%28US%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-US.md)
[![English (UK)](https://img.shields.io/badge/English%20%28UK%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-GB.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-%E2%9C%93-58a6ff?style=for-the-badge)](README.fr.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-%E2%9C%93-58a6ff?style=for-the-badge)](README.es.md)
[![العربية](https://img.shields.io/badge/%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-%E2%9C%93-58a6ff?style=for-the-badge)](README.ar.md)

</div>

---

> **v2.0.0 已發佈（2026-12-20）**：新增 iOS / iPadOS 未簽名 `.ipa` 與 HarmonyOS NEXT 未簽名 `.hap`，均需手動簽名後安裝；Android / Linux / Windows / macOS 同步升級。目前行動端為內建網頁外殼，獨立 `llama.cpp` 行程內推理將在後續版本接入。<br>下載：[Releases v2.0.0](https://github.com/Huangqia123/termux-ai-harness/releases/tag/v2.0.0) · 校驗：[SHA256SUMS-2.0.0.txt](https://github.com/Huangqia123/termux-ai-harness/releases/download/v2.0.0/SHA256SUMS-2.0.0.txt)

## 專案概述 🧊

**Termux AI Harness** 是一個跑在你自己裝置上的 AI 終端。它把 [llama.cpp](https://github.com/ggml-org/llama.cpp) 的 `llama-server` 當推理後端，前面套一個會執行命令的聊天客戶端 —— 全程 `127.0.0.1`，不聯網也能用。

它不是一個"套殼網頁"，而是一個真的能幹活的終端：你說的話和你要它執行的命令分開走，`CMD:` 會先擺出來給你看，你按 `y` 才真的執行。

<table>
<tr>
<td width="50%" valign="top">

### 🔒 完全離線

模型、推理、對話記錄都在本機。沒有 API Key，沒有額度，沒有"伺服器繁忙"。

</td>
<td width="50%" valign="top">

### 🧠 自動就緒

自動找 `llama-server`、自動掃本地 GGUF、一鍵下模型、埠被佔自動順延，起來就進聊天。

</td>
</tr>
<tr>
<td valign="top">

### 💻 會幹活

`TEXT:` 直接回答，`CMD:` 先展示再執行，危險命令（`rm -rf`、`mkfs`、`dd`）直接攔下。

</td>
<td valign="top">

### 🖥️ 五端同源

Android / Linux / Windows / macOS / 網頁版，同一套 renderer，同一套協議。

</td>
</tr>
</table>

## ✨ 功能

| 能力 | 說明 |
| :--- | :--- |
| **深度思考** | 請求帶 `chat_template_kwargs.enable_thinking`，支援思考的模型（Qwen3 / DeepSeek-R1 蒸餾）先吐 `reasoning_content`，單獨收進灰色思考框；不支援的模型自動降級 |
| **聯網搜尋** | 輸入框旁「聯網」開關，Bing → DuckDuckGo → 中文維基百科 三級回退，全部免費、不需要 Key，結果餵給模型並要求標註來源 |
| **看圖** | 輸入框旁「圖片」按鈕，支援 `Ctrl+V` 貼上與拖拽，圖片壓到最長邊 1024 轉 JPEG，走 OpenAI `image_url` 協議；需要開多模態的 `llama-server` |
| **網頁讀取** | 聊天裡帶網址，應用用離屏視窗真實開啟它，取渲染後正文 + 首屏截圖交給模型，不經過任何第三方 API |
| **多語言介面** | 簡體中文 · 繁體中文 · English (US) · English (UK) · Français · Español · العربية；靜態文案走 `data-i18n`，動態提示走 `I18N.tx()`，語言狀態記在 `localStorage` |
| **模型管理** | 按記憶體推薦檔位、列出候選 GGUF、顯示體積與量化方式，選完自己下 |

| **操控手機** | v1.7.0 起：模型輸出 `DEV: input tap 500 800` 這類命令，應用真的執行並把 shell 輸出回灌。許可權首選 **Shizuku**（內建 `ShizukuProvider`，App 直接出現在 Shizuku 授權列表，授權後走 `Shizuku.newProcess`），其次 root（`su -c`），最後 Termux `rish` 兜底；白名單 + 黑名單雙閘在 Java 層硬攔，不依賴介面確認 |

## 🖼️ 介面

<div align="center">

**桌面端（Linux / Windows / macOS）**

<img src="docs/img/ui-desktop.png" width="880" alt="桌面端介面" />

**網頁版（瀏覽器開啟，連本機 llama-server）**

<img src="docs/img/ui-web.png" width="880" alt="網頁版介面" />

</div>

## 🎬 60 秒介紹片

一部片子兩版字幕語言，都是 1920×1080 / 30fps，程式碼逐幀渲染 + 程式碼合成配樂。

- 🇨🇳 [中文版 `TermuxAIHarness-1.5.0-intro.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro.mp4)
- 🌍 [English version `TermuxAIHarness-1.5.0-intro-en.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro-en.mp4)

## 📦 下載安裝

> [!IMPORTANT]
> 所有安裝包都在 [Releases](https://github.com/Huangqia123/termux-ai-harness/releases/latest) 頁面，附帶 `SHA256SUMS` 校驗檔案。Android 包**簽名固定**，可直接覆蓋升級舊版本。

| 平臺 | 檔案 | 說明 |
| :--- | :--- | :--- |
| 🤖 **Android** | `TermuxAIHarness-x.y.z-android.apk` | 約 13 MB，已內嵌 `llama-server`（90 KB 啟動器 + 9 個執行時庫）。要求 Android 7.0+（API 24），裝完開啟自動解壓引擎；模型需自備，放進 `files/models` 後啟動 |
| 🐧 **Linux** | `TermuxAIHarness-x.y.z-linux-x86_64.AppImage` | 約 100 MB，`chmod +x` 後雙擊執行，無需安裝依賴 |
| 🪟 **Windows** | `TermuxAIHarness-x.y.z-win-x64.zip` | 約 100 MB，解壓即用；倉庫根目錄的 `windows/install.ps1` 可做開始選單快捷方式 |
| 🍎 **macOS** | `TermuxAIHarness-x.y.z-mac-arm64.zip` / `-mac-x64.zip` | Apple 晶片與 Intel 雙包。未簽名，首次開啟需右鍵 → 開啟 |
| 🌐 **網頁版** | `docs/web/` | 不用裝任何東西，瀏覽器開啟靜態頁，填上本機 `llama-server` 地址即可 |

校驗示例：

```bash
sha256sum -c SHA256SUMS-1.6.5.txt
```

## 🚀 快速開始

**1. 準備推理後端**

```bash
# 任意平臺，把 llama-server 放進 PATH 或 ~/.local/bin
# https://github.com/ggml-org/llama.cpp/releases
llama-server --version
```

**2. 啟動應用**

AppImage / zip / APK 直接開啟即可。應用會自己掃模型、自己拉 `llama-server`，8080 被佔用自動順延到 8081–8091。

**3. 命令列方式（Termux / Linux）**

```bash
git clone https://github.com/Huangqia123/termux-ai-harness.git
cd termux-ai-harness
./install.sh          # 裝 termuxai / termuxai-harness 到 ~/.local/bin
termuxai              # 起引擎 + 進對話
```

## 🧩 模型檔位

| 檔位 | 適用裝置 | 推薦模型 | 體積 | 上下文 |
| :--- | :--- | :--- | :--- | :--- |
| 輕量 | 4 GB RAM 級 | Qwen2.5-0.5B-Instruct | ~0.4 GB | 1024 |
| 均衡 | 6–8 GB RAM 級 | Qwen2.5-1.5B-Instruct | ~1.1 GB | 1024 |
| 高配 | 8 GB+ RAM 級 | Qwen2.5-3B-Instruct Q4_K_M | ~2.0 GB | 2048 |

細節見 [MODELS.md](MODELS.md)。3B 相比 1.5B 最值的地方不是速度，而是**守格式** —— `CMD:` / `TEXT:` 字首協議 1.5B 經常忘，3B 基本能守住，誤判率明顯下降。

## 🗂️ 目錄結構

```text
termux-ai-harness/
├── app/                 # Electron 桌面端（main / preload / renderer / web.js）
├── android/             # Android WebView 殼（aapt2 + d8 + apksigner 直接構建，不需要 Gradle）
├── docs/
│   ├── index.html       # 官網（中英雙語，下載資料實時拉 Releases）
│   ├── web/             # 網頁版 UI
│   ├── manual/          # 20 頁中文手冊
│   └── backup/          # 備用站
├── bin/                 # termuxai / termuxai-harness 啟動器
├── windows/             # PowerShell 安裝與啟動指令碼
├── install.sh           # Termux / Linux 安裝指令碼
├── download-models.sh   # 模型下載
└── build/icons/         # 應用圖示
```

## 🛠️ 從原始碼構建

```bash
# 桌面端（當前平臺）
cd app
npm install
npm run dist

# Android（需要 android-sdk build-tools 34 + JDK）
cd android && cat BUILD.md
```

桌面端三平臺產物由 `electron-builder` 產出（`app/dist-app/`）；Android 走 `aapt2 → d8 → zipalign → apksigner`，**簽名必須沿用 `android/signing/termux-ai-harness.keystore`**，換 key 會導致老使用者無法覆蓋安裝。

## 🔍 它是怎麼做到離線的

- 推理：本機 `llama-server`，OpenAI 相容的 `/v1/chat/completions`，SSE 流式
- 對話：只在記憶體與本地 `localStorage` / `userData` 裡，不上傳
- 模型：GGUF 檔案放本地，應用只負責掃描和推薦
- 聯網搜尋：**只有開關開啟時才觸發**，走公開的 Bing / DuckDuckGo / 維基介面，不需要任何 Key
- 網頁讀取：離屏 `BrowserWindow` 本機載入，`executeJavaScript` 取正文，`capturePage()` 截圖落 `userData/shots/`

## ❓ 常見問題

<details>
<summary><b>沒有 llama-server 能啟動嗎？</b></summary>

能。介面會正常開啟並明確告訴你缺什麼，補上後重啟引擎即可。
</details>

<details>
<summary><b>回覆開頭出現 null / 空片？</b></summary>

1.3.0 已修：llama.cpp 的 SSE 首片 `delta.content` 常是 JSON `null`，現在空片直接丟棄。
</details>

<details>
<summary><b>Android 裝完打不開模型？</summary>

從 v1.6 起 APK 已內嵌 `llama-server`（約 13 MB，含 9 個執行時庫），裝完開啟會自動解壓引擎；模型仍需自備，放進 `files/models` 或在啟動頁選 GGUF。老版本（44 KB 介面殼）才需要另外裝 `llama-server`。
</details>

## 📄 許可與致謝

- 本專案：[MIT](LICENSE) © Huangqia123
- 推理引擎：[llama.cpp](https://github.com/ggml-org/llama.cpp)（MIT）
- 模型：[Qwen2.5 系列](https://huggingface.co/Qwen)（Apache-2.0）
- 字型與圖示許可見 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

<div align="center">
<br />
<sub>Built for people who want their AI to work when the network doesn't.</sub>
</div>
