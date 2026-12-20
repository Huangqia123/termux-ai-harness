<div dir="rtl">

<div align="center">

<img src="build/icons/logo-lockup.png" width="560" alt="Termux AI Harness" />

**حوّل أي جهاز إلى طرفية ذكاء اصطناعي تعمل دون اتصال**

استدلال llama.cpp محلي · بدون مفاتيح API · يعمل دون اتصال بالإنترنت

<br />

[![Latest Release](https://img.shields.io/github/v/release/Huangqia123/termux-ai-harness?style=for-the-badge&label=Latest&color=8957e5)](https://github.com/Huangqia123/termux-ai-harness/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Huangqia123/termux-ai-harness/total?style=for-the-badge&label=Downloads&color=3fb950)](https://github.com/Huangqia123/termux-ai-harness/releases)
[![Stars](https://img.shields.io/github/stars/Huangqia123/termux-ai-harness?style=for-the-badge&label=Stars&color=e3b341)](https://github.com/Huangqia123/termux-ai-harness/stargazers)
[![License](https://img.shields.io/badge/License-MIT-58a6ff?style=for-the-badge)](LICENSE)

[![Platforms](https://img.shields.io/badge/platform-Android%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Web-6e7681?style=for-the-badge)](#-التنزيل-والتثبيت)
[![Offline](https://img.shields.io/badge/inference-100%25%20local-3fb950?style=for-the-badge)](#-كيف-يعمل-دون-اتصال)

[الموقع الرسمي](https://huangqia123.github.io/termux-ai-harness/) · [الدليل](https://huangqia123.github.io/termux-ai-harness/manual/) · [التنزيل](#-التنزيل-والتثبيت) · [الأسئلة الشائعة](#-الأسئلة-الشائعة)

[![简体中文](https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.md)
[![繁體中文](https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.zh-TW.md)
[![English (US)](https://img.shields.io/badge/English%20%28US%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-US.md)
[![English (UK)](https://img.shields.io/badge/English%20%28UK%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-GB.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-%E2%9C%93-58a6ff?style=for-the-badge)](README.fr.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-%E2%9C%93-58a6ff?style=for-the-badge)](README.es.md)
[![العربية](https://img.shields.io/badge/%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-%E2%9C%93-58a6ff?style=for-the-badge)](README.ar.md)

</div>

---

> **صدر الإصدار v2.0.0 (2026-12-20)**: يضيف حزم iOS / iPadOS غير الموقّعة `.ipa` وحزم HarmonyOS NEXT غير الموقّعة `.hap` (يلزم التوقيع اليدوي)، مع ترقية Android / Linux / Windows / macOS إلى 2.0.0. تغلّف حزم الجوال حاليًا واجهة الويب المدمجة؛ وسيأتي استدلال `llama.cpp` المستقل داخل العملية في إصدار لاحق.<br>التنزيل: [Releases v2.0.0](https://github.com/Huangqia123/termux-ai-harness/releases/tag/v2.0.0) · المجاميع الاختبارية: [SHA256SUMS-2.0.0.txt](https://github.com/Huangqia123/termux-ai-harness/releases/download/v2.0.0/SHA256SUMS-2.0.0.txt)

## نظرة عامة على المشروع 🧊

**Termux AI Harness** طرفية ذكاء اصطناعي تعمل على جهازك أنت. تستخدم `llama-server` من [llama.cpp](https://github.com/ggml-org/llama.cpp) خلفيةً للاستدلال، وتضع أمامه عميل محادثة قادرًا على تنفيذ الأوامر — كل شيء يبقى على `127.0.0.1`، لذلك يعمل دون اتصال بالشبكة.

إنها ليست «غلاف ويب»، بل طرفية تنجز العمل فعلًا: كلامك والأوامر التي يريد تشغيلها منفصلان، ويُعرض `CMD:` أولًا، ولا يُنفَّذ إلا بعد أن تضغط `y`.

<table>
<tr>
<td width="50%" valign="top">

### 🔒 دون اتصال بالكامل

تبقى النماذج والاستدلال وسجل المحادثات على جهازك. لا مفاتيح API، ولا حصص، ولا «الخادم مشغول».

</td>
<td width="50%" valign="top">

### 🧠 جاهز تلقائيًا

يعثر على `llama-server` تلقائيًا، ويفحص ملفات GGUF المحلية، وينزّل النماذج بنقرة واحدة، وينتقل إلى المنفذ التالي إذا كان مشغولًا، ويفتح المحادثة فور جهوزيته.

</td>
</tr>
<tr>
<td valign="top">

### 💻 ينجز العمل

`TEXT:` يجيب مباشرة؛ و`CMD:` يُعرض قبل التنفيذ؛ والأوامر الخطرة (`rm -rf` و`mkfs` و`dd`) تُحظر فورًا.

</td>
<td valign="top">

### 🖥️ خمس منصات، قاعدة شيفرة واحدة

Android / Linux / Windows / macOS / Web — نفس العارض ونفس البروتوكول.

</td>
</tr>
</table>

## ✨ الميزات

| القدرة | الوصف |
| :--- | :--- |
| **التفكير العميق** | يرسل `chat_template_kwargs.enable_thinking`؛ النماذج القادرة على التفكير (Qwen3 / تقطير DeepSeek-R1) تُخرج `reasoning_content` أولًا، ويُجمع في صندوق تفكير رمادي منفصل؛ والنماذج غير المدعومة ترجع تلقائيًا إلى الوضع العادي |
| **البحث في الويب** | مفتاح «الويب» بجوار حقل الإدخال يستخدم Bing ← DuckDuckGo ← ويكيبيديا الصينية كاحتياط من ثلاث درجات، مجاني وبلا مفاتيح؛ وتُمرَّر النتائج إلى النموذج مع طلب ذكر المصادر |
| **إدخال الصور** | زر «صورة» بجوار حقل الإدخال يدعم اللصق `Ctrl+V` والسحب والإفلات؛ تُصغَّر الصورة إلى 1024 بكسل لأطول ضلع وتُحوَّل إلى JPEG، ثم تُرسل عبر بروتوكول OpenAI `image_url`؛ يتطلب `llama-server` متعدد الوسائط |
| **قارئ صفحات الويب** | إذا وضعت رابط URL في المحادثة، يفتحه التطبيق فعلًا في نافذة خارج الشاشة، ويستخرج نص الصفحة المعروض مع لقطة للشاشة الأولى، ويمررها إلى النموذج — دون أي API طرف ثالث |
| **واجهة متعددة اللغات** | 简体中文 · 繁體中文 · English (US) · English (UK) · Français · Español · العربية؛ النصوص الثابتة تستخدم `data-i18n`، والرسائل الديناميكية تستخدم `I18N.tx()`، ويُحفظ اختيار اللغة في `localStorage` |
| **إدارة النماذج** | يوصي بفئة حسب الذاكرة، ويسرد ملفات GGUF المرشحة، ويظهر الحجم ومستوى التكميم؛ اختر واحدًا فينزّل نفسه |

| **التحكم بالهاتف** | منذ v1.7.0: عندما يُخرج النموذج أوامر مثل `DEV: input tap 500 800`، يشغّلها التطبيق فعلًا ويعيد مخرجات الصدفة. ترتيب الأذونات: **Shizuku** أولًا (`ShizukuProvider` مدمج، فيظهر التطبيق مباشرة في قائمة تفويض Shizuku ثم يستخدم `Shizuku.newProcess`)، ثم root (`su -c`)، وأخيرًا Termux `rish` كبديل؛ وتُطبَّق القائمة البيضاء والقائمة السوداء معًا في Java دون الاعتماد على تأكيد الواجهة |

## 🖼️ الواجهة

<div align="center">

**سطح المكتب (Linux / Windows / macOS)**

<img src="docs/img/ui-desktop.png" width="880" alt="واجهة سطح المكتب" />

**نسخة الويب (افتحها في المتصفح واتصل بخادم llama-server المحلي)**

<img src="docs/img/ui-web.png" width="880" alt="واجهة الويب" />

</div>

## 🎬 فيديو تعريفي في 60 ثانية

فيلم واحد بترجمات بلغتين، بدقة 1920×1080 / 30 إطارًا في الثانية، مُولَّد إطارًا بإطار بالشيفرة مع موسيقى مُصنَّعة برمجيًا.

- 🇨🇳 [النسخة الصينية `TermuxAIHarness-1.5.0-intro.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro.mp4)
- 🌍 [النسخة الإنجليزية `TermuxAIHarness-1.5.0-intro-en.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro-en.mp4)

## 📦 التنزيل والتثبيت

> [!IMPORTANT]
> جميع الحزم على صفحة [Releases](https://github.com/Huangqia123/termux-ai-harness/releases/latest) مع ملف تحقق `SHA256SUMS`. تستخدم حزمة Android **مفتاح توقيع ثابتًا**، لذلك يمكن تثبيتها فوق الإصدارات القديمة.

| المنصة | الملف | ملاحظات |
| :--- | :--- | :--- |
| 🤖 **Android** | `TermuxAIHarness-x.y.z-android.apk` | نحو 13 ميغابايت، مع `llama-server` مدمج (مشغّل بحجم 90 كيلوبايت + 9 مكتبات تشغيل). يتطلب Android 7.0+ (API 24)؛ وعند فتحه بعد التثبيت يُستخرج المحرك تلقائيًا. النماذج منفصلة: ضعها في `files/models` ثم ابدأ |
| 🐧 **Linux** | `TermuxAIHarness-x.y.z-linux-x86_64.AppImage` | نحو 100 ميغابايت؛ نفّذ `chmod +x` ثم انقر نقرًا مزدوجًا للتشغيل، دون تثبيت تبعيات |
| 🪟 **Windows** | `TermuxAIHarness-x.y.z-win-x64.zip` | نحو 100 ميغابايت؛ فك الضغط وشغّل. يمكن للسكربت `windows/install.ps1` في جذر المستودع إنشاء اختصار في قائمة ابدأ |
| 🍎 **macOS** | `TermuxAIHarness-x.y.z-mac-arm64.zip` / `-mac-x64.zip` | حزم منفصلة لشرائح Apple وIntel. غير موقعة؛ عند أول تشغيل استخدم زر الفأرة الأيمن ← فتح |
| 🌐 **Web** | `docs/web/` | لا شيء للتثبيت: افتح الصفحة الثابتة في المتصفح وأدخل عنوان `llama-server` المحلي |

مثال على التحقق:

```bash
sha256sum -c SHA256SUMS-1.6.5.txt
```

## 🚀 البدء السريع

**1. جهّز محرك الاستدلال**

```bash
# على أي منصة، ضع llama-server في PATH أو في ~/.local/bin
# https://github.com/ggml-org/llama.cpp/releases
llama-server --version
```

**2. شغّل التطبيق**

افتح AppImage / zip / APK مباشرة. يفحص التطبيق النماذج ويعثر على `llama-server` بنفسه؛ وإذا كان المنفذ 8080 مشغولًا ينتقل إلى 8081–8091.

**3. من سطر الأوامر (Termux / Linux)**

```bash
git clone https://github.com/Huangqia123/termux-ai-harness.git
cd termux-ai-harness
./install.sh          # ثبّت termuxai / termuxai-harness في ~/.local/bin
termuxai              # شغّل المحرك وافتح المحادثة
```

## 🧩 فئات النماذج

| الفئة | الجهاز المستهدف | النموذج الموصى به | الحجم | السياق |
| :--- | :--- | :--- | :--- | :--- |
| خفيف | 4 غيغابايت RAM | Qwen2.5-0.5B-Instruct | ~0.4 غيغابايت | 1024 |
| متوازن | 6–8 غيغابايت RAM | Qwen2.5-1.5B-Instruct | ~1.1 غيغابايت | 1024 |
| متقدم | 8 غيغابايت+ RAM | Qwen2.5-3B-Instruct Q4_K_M | ~2.0 غيغابايت | 2048 |

التفاصيل في [MODELS.md](MODELS.md). مقارنةً بـ 1.5B، أهم ما في 3B ليس السرعة بل **الالتزام بالتنسيق** — فـ 1.5B كثيرًا ما ينسى بروتوكول البادئات `CMD:` / `TEXT:`، أما 3B فيلتزم به دائمًا تقريبًا مع نسبة أخطاء أقل بوضوح.

## 🗂️ بنية المشروع

```text
termux-ai-harness/
├── app/                 # تطبيق سطح المكتب Electron (main / preload / renderer / web.js)
├── android/             # غلاف Android WebView (يُبنى مباشرة بـ aapt2 + d8 + apksigner، بلا Gradle)
├── docs/
│   ├── index.html       # الموقع الرسمي (صيني/إنجليزي، إحصاءات تنزيل حية من Releases)
│   ├── web/             # واجهة الويب
│   ├── manual/          # دليل صيني من 20 صفحة
│   └── backup/          # موقع احتياطي
├── bin/                 # مشغّلات termuxai / termuxai-harness
├── windows/             # سكربتات PowerShell للتثبيت والتشغيل
├── install.sh           # مثبّت Termux / Linux
├── download-models.sh   # تنزيل النماذج
└── build/icons/         # أيقونات التطبيق
```

## 🛠️ البناء من المصدر

```bash
# تطبيق سطح المكتب (المنصة الحالية)
cd app
npm install
npm run dist

# Android (يتطلب android-sdk build-tools 34 + JDK)
cd android && cat BUILD.md
```

تُنتج حزم سطح المكتب للمنصات الثلاث عبر `electron-builder` (`app/dist-app/`)؛ أما Android فيمر بـ `aapt2 → d8 → zipalign → apksigner`. **يجب أن يستمر التوقيع باستخدام `android/signing/termux-ai-harness.keystore`** — تغيير المفتاح يمنع المستخدمين الحاليين من تثبيت التحديث.

## 🔍 كيف يعمل دون اتصال

- الاستدلال: `llama-server` محلي، `/v1/chat/completions` متوافق مع OpenAI، وبث SSE
- المحادثة: تبقى في الذاكرة و`localStorage` / `userData` المحلية فقط، ولا تُرفع أبدًا
- النماذج: تبقى ملفات GGUF محلية؛ والتطبيق يفحصها ويوصي بها فقط
- البحث في الويب: **يُفعَّل فقط عند تشغيل المفتاح**؛ يستخدم واجهات Bing / DuckDuckGo / Wikipedia العامة، دون مفاتيح
- قارئ صفحات الويب: تحمّل `BrowserWindow` خارج الشاشة الصفحة محليًا؛ ويستخرج `executeJavaScript` نص الصفحة، وتحفظ `capturePage()` لقطة في `userData/shots/`

## ❓ الأسئلة الشائعة

<details>
<summary><b>هل يمكن تشغيله دون llama-server؟</b></summary>

نعم. تُفتح الواجهة طبيعيًا وتخبرك بدقة بما ينقص؛ أضفه ثم أعد تشغيل المحرك.
</details>

<details>
<summary><b>لماذا تبدأ الإجابة بـ null / جزء فارغ؟</b></summary>

أُصلح في 1.3.0: أول جزء SSE باسم `delta.content` من llama.cpp غالبًا JSON بقيمة `null`؛ والأجزاء الفارغة تُتجاهل الآن.
</details>

<details>
<summary><b>يثبَّت Android لكن النموذج لا يفتح؟</b></summary>

منذ v1.6 تتضمن حزمة APK ملف `llama-server` (~13 ميغابايت، مع 9 مكتبات تشغيل)، وعند فتح التطبيق يُستخرج المحرك تلقائيًا. أما النماذج فمنفصلة: ضع ملف GGUF في `files/models` أو اختره من صفحة البداية. الإصدارات القديمة فقط (غلاف واجهة بحجم 44 كيلوبايت) تحتاج إلى تثبيت `llama-server` منفصلًا.
</details>

## 📄 الترخيص والشكر

- المشروع: [MIT](LICENSE) © Huangqia123
- محرك الاستدلال: [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT)
- النماذج: [سلسلة Qwen2.5](https://huggingface.co/Qwen) (Apache-2.0)
- تراخيص الخطوط والأيقونات: راجع [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

<div align="center">
<br />
<sub>Built for people who want their AI to work when the network doesn't.</sub>
</div>

</div>
