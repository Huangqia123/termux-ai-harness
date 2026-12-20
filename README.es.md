<div align="center">

<img src="build/icons/logo-lockup.png" width="560" alt="Termux AI Harness" />

**Convierte cualquier máquina en una terminal de IA sin conexión**

Inferencia local con llama.cpp · sin claves API · funciona sin conexión

<br />

[![Latest Release](https://img.shields.io/github/v/release/Huangqia123/termux-ai-harness?style=for-the-badge&label=Latest&color=8957e5)](https://github.com/Huangqia123/termux-ai-harness/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Huangqia123/termux-ai-harness/total?style=for-the-badge&label=Downloads&color=3fb950)](https://github.com/Huangqia123/termux-ai-harness/releases)
[![Stars](https://img.shields.io/github/stars/Huangqia123/termux-ai-harness?style=for-the-badge&label=Stars&color=e3b341)](https://github.com/Huangqia123/termux-ai-harness/stargazers)
[![License](https://img.shields.io/badge/License-MIT-58a6ff?style=for-the-badge)](LICENSE)

[![Platforms](https://img.shields.io/badge/platform-Android%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Web-6e7681?style=for-the-badge)](#-descarga-e-instalación)
[![Offline](https://img.shields.io/badge/inference-100%25%20local-3fb950?style=for-the-badge)](#-cómo-funciona-sin-conexión)

[Sitio web](https://huangqia123.github.io/termux-ai-harness/) · [Manual](https://huangqia123.github.io/termux-ai-harness/manual/) · [Descarga](#-descarga-e-instalación) · [Preguntas frecuentes](#-preguntas-frecuentes)

[![简体中文](https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.md)
[![繁體中文](https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.zh-TW.md)
[![English (US)](https://img.shields.io/badge/English%20%28US%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-US.md)
[![English (UK)](https://img.shields.io/badge/English%20%28UK%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-GB.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-%E2%9C%93-58a6ff?style=for-the-badge)](README.fr.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-%E2%9C%93-58a6ff?style=for-the-badge)](README.es.md)
[![العربية](https://img.shields.io/badge/%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-%E2%9C%93-58a6ff?style=for-the-badge)](README.ar.md)

</div>

---

> **v2.0.0 ya está disponible (20/12/2026)**: añade paquetes sin firmar de iOS / iPadOS `.ipa` y HarmonyOS NEXT `.hap` (requieren firma manual), con Android / Linux / Windows / macOS actualizados a 2.0.0. Los paquetes móviles envuelven actualmente la interfaz web integrada; la inferencia `llama.cpp` autónoma en proceso llegará en una versión posterior.<br>Descarga: [Releases v2.0.0](https://github.com/Huangqia123/termux-ai-harness/releases/tag/v2.0.0) · Sumas de verificación: [SHA256SUMS-2.0.0.txt](https://github.com/Huangqia123/termux-ai-harness/releases/download/v2.0.0/SHA256SUMS-2.0.0.txt)

## Descripción general 🧊

**Termux AI Harness** es una terminal de IA que se ejecuta en tu propio dispositivo. Usa el `llama-server` de [llama.cpp](https://github.com/ggml-org/llama.cpp) como motor de inferencia y delante coloca un cliente de chat que ejecuta comandos — todo pasa por `127.0.0.1`, así que funciona sin conexión.

No es un « envoltorio web », sino una terminal que de verdad hace el trabajo: lo que dices y los comandos que quiere ejecutar van separados, `CMD:` se muestra primero y solo se ejecuta cuando pulsas `y`.

<table>
<tr>
<td width="50%" valign="top">

### 🔒 Totalmente sin conexión

Los modelos, la inferencia y el historial de chat se quedan en tu equipo. Sin claves API, sin cuotas, sin « servidor ocupado ».

</td>
<td width="50%" valign="top">

### 🧠 Listo automáticamente

Busca `llama-server` automáticamente, escanea los GGUF locales, descarga modelos con un clic, cambia de puerto si está ocupado y entra al chat en cuanto está listo.

</td>
</tr>
<tr>
<td valign="top">

### 💻 Hace el trabajo

`TEXT:` responde directamente; `CMD:` se muestra antes de ejecutarse; los comandos peligrosos (`rm -rf`, `mkfs`, `dd`) se bloquean de inmediato.

</td>
<td valign="top">

### 🖥️ Cinco plataformas, un mismo código

Android / Linux / Windows / macOS / Web — el mismo renderer y el mismo protocolo.

</td>
</tr>
</table>

## ✨ Funciones

| Capacidad | Descripción |
| :--- | :--- |
| **Razonamiento profundo** | Envía `chat_template_kwargs.enable_thinking`; los modelos compatibles (Qwen3 / destilado de DeepSeek-R1) emiten primero `reasoning_content`, que se recoge en un cuadro gris aparte; los modelos sin soporte vuelven atrás automáticamente |
| **Búsqueda web** | El interruptor «Web» junto al campo de texto usa Bing → DuckDuckGo → Wikipedia en chino como respaldo en tres niveles, gratis y sin clave; los resultados se pasan al modelo pidiéndole que cite las fuentes |
| **Ver imagen** | El botón «Imagen» junto al campo de texto admite `Ctrl+V` y arrastrar y soltar; la imagen se reduce a 1024 px de lado mayor y se convierte a JPEG, y se envía por el protocolo OpenAI `image_url`; requiere un `llama-server` multimodal |
| **Leer páginas web** | Si incluyes una URL en el chat, la app la abre de verdad en una ventana fuera de pantalla, extrae el texto renderizado + una captura de la primera pantalla y se lo pasa al modelo — sin API de terceros |
| **Interfaz multilingüe** | 简体中文 · 繁體中文 · English (US) · English (UK) · Français · Español · العربية; los textos estáticos usan `data-i18n`, los mensajes dinámicos `I18N.tx()` y la lengua se guarda en `localStorage` |
| **Gestión de modelos** | Recomienda un nivel según la RAM, lista los GGUF candidatos, muestra tamaño y cuantización; eliges uno y se descarga solo |

| **Control del teléfono** | Desde v1.7.0: cuando el modelo escribe comandos como `DEV: input tap 500 800`, la app los ejecuta de verdad y devuelve la salida del shell. Orden de permisos: **Shizuku** primero (`ShizukuProvider` integrado; la app aparece directamente en la lista de Shizuku y luego usa `Shizuku.newProcess`), después root (`su -c`) y por último Termux `rish`; la lista blanca y la lista negra se aplican en Java, sin depender de la interfaz |

## 🖼️ Interfaz

<div align="center">

**Escritorio (Linux / Windows / macOS)**

<img src="docs/img/ui-desktop.png" width="880" alt="Interfaz de escritorio" />

**Versión web (abrir en el navegador y conectar al llama-server local)**

<img src="docs/img/ui-web.png" width="880" alt="Interfaz web" />

</div>

## 🎬 Vídeo de presentación de 60 segundos

Una película con subtítulos en dos idiomas, 1920×1080 / 30 fps, renderizada fotograma a fotograma por código con música sintetizada por código.

- 🇨🇳 [Versión en chino `TermuxAIHarness-1.5.0-intro.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro.mp4)
- 🌍 [Versión en inglés `TermuxAIHarness-1.5.0-intro-en.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro-en.mp4)

## 📦 Descarga e instalación

> [!IMPORTANT]
> Todos los paquetes están en [Releases](https://github.com/Huangqia123/termux-ai-harness/releases/latest) con un archivo de verificación `SHA256SUMS`. El APK de Android usa una **clave de firma fija**, así que se puede instalar encima de versiones antiguas.

| Plataforma | Archivo | Notas |
| :--- | :--- | :--- |
| 🤖 **Android** | `TermuxAIHarness-x.y.z-android.apk` | Unos 13 MB, con `llama-server` integrado (un lanzador de 90 KB + 9 bibliotecas de ejecución). Requiere Android 7.0+ (API 24); al abrirlo tras instalar, extrae el motor automáticamente. Los modelos van aparte: ponlos en `files/models` y arranca |
| 🐧 **Linux** | `TermuxAIHarness-x.y.z-linux-x86_64.AppImage` | Unos 100 MB; `chmod +x` y doble clic para ejecutar, sin instalar dependencias |
| 🪟 **Windows** | `TermuxAIHarness-x.y.z-win-x64.zip` | Unos 100 MB; descomprime y usa. `windows/install.ps1` en la raíz del repositorio puede crear un acceso directo en el menú Inicio |
| 🍎 **macOS** | `TermuxAIHarness-x.y.z-mac-arm64.zip` / `-mac-x64.zip` | Paquetes separados para Apple silicon e Intel. Sin firmar; la primera vez hay que clic derecho → Abrir |
| 🌐 **Web** | `docs/web/` | No hay que instalar nada: abre la página estática en el navegador e introduce la dirección local de `llama-server` |

Ejemplo de verificación:

```bash
sha256sum -c SHA256SUMS-1.6.5.txt
```

## 🚀 Inicio rápido

**1. Preparar el motor de inferencia**

```bash
# En cualquier plataforma, pon llama-server en el PATH o en ~/.local/bin
# https://github.com/ggml-org/llama.cpp/releases
llama-server --version
```

**2. Iniciar la aplicación**

Abre el AppImage / zip / APK directamente. La app escanea los modelos y localiza `llama-server` sola; si el puerto 8080 está ocupado, pasa a 8081–8091.

**3. Por línea de comandos (Termux / Linux)**

```bash
git clone https://github.com/Huangqia123/termux-ai-harness.git
cd termux-ai-harness
./install.sh          # instala termuxai / termuxai-harness en ~/.local/bin
termuxai              # arranca el motor y abre el chat
```

## 🧩 Niveles de modelo

| Nivel | Dispositivo | Modelo recomendado | Tamaño | Contexto |
| :--- | :--- | :--- | :--- | :--- |
| Ligero | 4 GB de RAM | Qwen2.5-0.5B-Instruct | ~0.4 GB | 1024 |
| Equilibrado | 6–8 GB de RAM | Qwen2.5-1.5B-Instruct | ~1.1 GB | 1024 |
| Potente | 8 GB+ de RAM | Qwen2.5-3B-Instruct Q4_K_M | ~2.0 GB | 2048 |

Detalles en [MODELS.md](MODELS.md). Frente al 1.5B, lo más valioso del 3B no es la velocidad, sino **el cumplimiento del formato**: el 1.5B olvida a menudo el protocolo de prefijos `CMD:` / `TEXT:`, mientras que el 3B casi siempre lo mantiene y reduce claramente los errores de interpretación.

## 🗂️ Estructura del proyecto

```text
termux-ai-harness/
├── app/                 # App de escritorio Electron (main / preload / renderer / web.js)
├── android/             # Cáscara Android WebView (compilada directamente con aapt2 + d8 + apksigner, sin Gradle)
├── docs/
│   ├── index.html       # Sitio web (chino/inglés, estadísticas de descargas en vivo desde Releases)
│   ├── web/             # Interfaz web
│   ├── manual/          # Manual en chino de 20 páginas
│   └── backup/          # Sitio de respaldo
├── bin/                 # Lanzadores termuxai / termuxai-harness
├── windows/             # Scripts PowerShell de instalación y arranque
├── install.sh           # Instalador para Termux / Linux
├── download-models.sh   # Descarga de modelos
└── build/icons/         # Iconos de la app
```

## 🛠️ Compilar desde el código fuente

```bash
# App de escritorio (plataforma actual)
cd app
npm install
npm run dist

# Android (requiere android-sdk build-tools 34 + JDK)
cd android && cat BUILD.md
```

Los paquetes de escritorio para las tres plataformas los genera `electron-builder` (`app/dist-app/`); Android pasa por `aapt2 → d8 → zipalign → apksigner`. **La firma debe seguir usando `android/signing/termux-ai-harness.keystore`** — cambiar la clave impide que los usuarios antiguos instalen una actualización.

## 🔍 Cómo funciona sin conexión

- Inferencia: `llama-server` local, `/v1/chat/completions` compatible con OpenAI, streaming SSE
- Chat: solo en memoria y en `localStorage` / `userData` local, nunca se sube
- Modelos: los GGUF se quedan en local; la app solo los escanea y recomienda
- Búsqueda web: **solo se activa cuando el interruptor está encendido**; usa las interfaces públicas de Bing / DuckDuckGo / Wikipedia, sin claves
- Lectura de páginas web: una `BrowserWindow` fuera de pantalla carga la página en local; `executeJavaScript` obtiene el texto y `capturePage()` guarda una captura en `userData/shots/`

## ❓ Preguntas frecuentes

<details>
<summary><b>¿Se puede iniciar sin llama-server?</b></summary>

Sí. La interfaz se abre con normalidad y te dice exactamente qué falta; añádelo y reinicia el motor.
</details>

<details>
<summary><b>¿Por qué una respuesta empieza con null / un fragmento vacío?</b></summary>

Corregido en 1.3.0: el primer fragmento SSE `delta.content` de llama.cpp suele ser el JSON `null`; ahora los fragmentos vacíos se descartan.
</details>

<details>
<summary><b>¿Android instala pero el modelo no abre?</b></summary>

Desde la v1.6 el APK incluye `llama-server` (~13 MB, con 9 bibliotecas de ejecución), y al abrirlo se extrae el motor automáticamente. Los modelos siguen aparte: pon un GGUF en `files/models` o elígelo en la página de inicio. Solo las versiones antiguas (la cáscara de interfaz de 44 KB) necesitan instalar `llama-server` por separado.
</details>

## 📄 Licencia y créditos

- Proyecto: [MIT](LICENSE) © Huangqia123
- Motor de inferencia: [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT)
- Modelos: [serie Qwen2.5](https://huggingface.co/Qwen) (Apache-2.0)
- Licencias de fuentes e iconos: consulta [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

<div align="center">
<br />
<sub>Built for people who want their AI to work when the network doesn't.</sub>
</div>
