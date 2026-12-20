<div align="center">

<img src="build/icons/logo-lockup.png" width="560" alt="Termux AI Harness" />

**Transformez n’importe quelle machine en terminal d’IA hors ligne**

Inférence llama.cpp locale · aucune clé API · fonctionne sans réseau

<br />

[![Latest Release](https://img.shields.io/github/v/release/Huangqia123/termux-ai-harness?style=for-the-badge&label=Latest&color=8957e5)](https://github.com/Huangqia123/termux-ai-harness/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Huangqia123/termux-ai-harness/total?style=for-the-badge&label=Downloads&color=3fb950)](https://github.com/Huangqia123/termux-ai-harness/releases)
[![Stars](https://img.shields.io/github/stars/Huangqia123/termux-ai-harness?style=for-the-badge&label=Stars&color=e3b341)](https://github.com/Huangqia123/termux-ai-harness/stargazers)
[![License](https://img.shields.io/badge/License-MIT-58a6ff?style=for-the-badge)](LICENSE)

[![Platforms](https://img.shields.io/badge/platform-Android%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS%20%7C%20Web-6e7681?style=for-the-badge)](#-téléchargement-et-installation)
[![Offline](https://img.shields.io/badge/inference-100%25%20local-3fb950?style=for-the-badge)](#-comment-ça-fonctionne-hors-ligne)

[Site officiel](https://huangqia123.github.io/termux-ai-harness/) · [Manuel](https://huangqia123.github.io/termux-ai-harness/manual/) · [Téléchargement](#-téléchargement-et-installation) · [FAQ](#-faq)

[![简体中文](https://img.shields.io/badge/%E7%AE%80%E4%BD%93%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.md)
[![繁體中文](https://img.shields.io/badge/%E7%B9%81%E9%AB%94%E4%B8%AD%E6%96%87-%E2%9C%93-58a6ff?style=for-the-badge)](README.zh-TW.md)
[![English (US)](https://img.shields.io/badge/English%20%28US%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-US.md)
[![English (UK)](https://img.shields.io/badge/English%20%28UK%29-%E2%9C%93-58a6ff?style=for-the-badge)](README.en-GB.md)
[![Français](https://img.shields.io/badge/Fran%C3%A7ais-%E2%9C%93-58a6ff?style=for-the-badge)](README.fr.md)
[![Español](https://img.shields.io/badge/Espa%C3%B1ol-%E2%9C%93-58a6ff?style=for-the-badge)](README.es.md)
[![العربية](https://img.shields.io/badge/%D8%A7%D9%84%D8%B9%D8%B1%D8%A8%D9%8A%D8%A9-%E2%9C%93-58a6ff?style=for-the-badge)](README.ar.md)

</div>

---

> **v2.0.0 est disponible (20/12/2026)** : ajout des paquets non signés iOS / iPadOS `.ipa` et HarmonyOS NEXT `.hap` (signature manuelle requise), avec Android / Linux / Windows / macOS mis à jour en 2.0.0. Les paquets mobiles enveloppent actuellement l’interface web intégrée ; l’inférence `llama.cpp` autonome en processus arrivera dans une version ultérieure.<br>Téléchargement : [Releases v2.0.0](https://github.com/Huangqia123/termux-ai-harness/releases/tag/v2.0.0) · Sommes de contrôle : [SHA256SUMS-2.0.0.txt](https://github.com/Huangqia123/termux-ai-harness/releases/download/v2.0.0/SHA256SUMS-2.0.0.txt)

## Vue d’ensemble 🧊

**Termux AI Harness** est un terminal d’IA qui tourne sur votre propre appareil. Il utilise le `llama-server` de [llama.cpp](https://github.com/ggml-org/llama.cpp) comme moteur d’inférence et ajoute devant un client de chat capable d’exécuter des commandes — tout reste sur `127.0.0.1`, donc il fonctionne sans réseau.

Ce n’est pas une « coquille web » : c’est un terminal qui fait vraiment le travail. Vos phrases et les commandes qu’il veut exécuter sont séparées, `CMD:` s’affiche d’abord, et la commande ne part que lorsque vous appuyez sur `y`.

<table>
<tr>
<td width="50%" valign="top">

### 🔒 100 % hors ligne

Les modèles, l’inférence et l’historique des discussions restent sur votre machine. Aucune clé API, aucun quota, aucun « serveur surchargé ».

</td>
<td width="50%" valign="top">

### 🧠 Prêt automatiquement

Trouve `llama-server` tout seul, scanne les fichiers GGUF locaux, télécharge un modèle en un clic, passe au port suivant s’il est occupé et ouvre le chat dès que tout est prêt.

</td>
</tr>
<tr>
<td valign="top">

### 💻 Il fait le travail

`TEXT:` répond directement ; `CMD:` est affiché avant exécution ; les commandes dangereuses (`rm -rf`, `mkfs`, `dd`) sont bloquées net.

</td>
<td valign="top">

### 🖥️ Cinq plateformes, un seul code

Android / Linux / Windows / macOS / Web — même moteur de rendu, même protocole.

</td>
</tr>
</table>

## ✨ Fonctionnalités

| Capacité | Description |
| :--- | :--- |
| **Réflexion approfondie** | Envoie `chat_template_kwargs.enable_thinking` ; les modèles compatibles (Qwen3 / distillation DeepSeek-R1) émettent d’abord `reasoning_content`, recueilli dans une boîte de réflexion grise séparée ; les modèles non compatibles reviennent automatiquement au mode normal |
| **Recherche web** | L’interrupteur « Web » près du champ de saisie utilise Bing → DuckDuckGo → Wikipédia en chinois comme repli à trois niveaux, gratuit et sans clé ; les résultats sont fournis au modèle avec une demande de citer les sources |
| **Image** | Le bouton « Image » près du champ de saisie accepte le collage `Ctrl+V` et le glisser-déposer ; l’image est redimensionnée à 1024 px sur le côté le plus long et convertie en JPEG, puis envoyée via le protocole OpenAI `image_url` ; nécessite un `llama-server` multimodal |
| **Lecture de pages web** | Collez une URL dans le chat : l’application l’ouvre réellement dans une fenêtre hors écran, récupère le texte rendu + une capture du premier écran et les transmet au modèle — sans API tierce |
| **Interface multilingue** | 简体中文 · 繁體中文 · English (US) · English (UK) · Français · Español · العربية ; les textes statiques utilisent `data-i18n`, les messages dynamiques `I18N.tx()`, et le choix de langue est enregistré dans `localStorage` |
| **Gestion des modèles** | Recommande un palier selon la RAM, liste les GGUF candidats, affiche la taille et la quantification ; une fois choisi, il se télécharge tout seul |

| **Contrôle du téléphone** | Depuis v1.7.0 : quand le modèle produit des commandes comme `DEV: input tap 500 800`, l’application les exécute vraiment et renvoie la sortie shell. Ordre des permissions : **Shizuku** d’abord (`ShizukuProvider` intégré, l’application apparaît directement dans la liste d’autorisation Shizuku, puis utilise `Shizuku.newProcess`), puis root (`su -c`), enfin Termux `rish` en secours ; liste blanche + liste noire sont toutes deux appliquées côté Java, sans confirmation dans l’interface |

## 🖼️ Interface

<div align="center">

**Bureau (Linux / Windows / macOS)**

<img src="docs/img/ui-desktop.png" width="880" alt="Interface de bureau" />

**Version web (ouvrir dans un navigateur et se connecter au llama-server local)**

<img src="docs/img/ui-web.png" width="880" alt="Interface web" />

</div>

## 🎬 Vidéo de présentation en 60 secondes

Un film avec sous-titres en deux langues, en 1920×1080 / 30 fps, rendu image par image en code avec une musique synthétisée par code.

- 🇨🇳 [Version chinoise `TermuxAIHarness-1.5.0-intro.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro.mp4)
- 🌍 [Version anglaise `TermuxAIHarness-1.5.0-intro-en.mp4`](https://github.com/Huangqia123/termux-ai-harness/releases/download/v1.5.0/TermuxAIHarness-1.5.0-intro-en.mp4)

## 📦 Téléchargement et installation

> [!IMPORTANT]
> Tous les paquets sont sur la page [Releases](https://github.com/Huangqia123/termux-ai-harness/releases/latest) avec un fichier de vérification `SHA256SUMS`. Le paquet Android utilise une **clé de signature fixe** : il peut être installé par-dessus une ancienne version.

| Plateforme | Fichier | Remarques |
| :--- | :--- | :--- |
| 🤖 **Android** | `TermuxAIHarness-x.y.z-android.apk` | Environ 13 Mo, avec `llama-server` intégré (un lanceur de 90 Ko + 9 bibliothèques d’exécution). Requiert Android 7.0+ (API 24) ; à la première ouverture, le moteur est extrait automatiquement. Les modèles restent à part : placez-les dans `files/models` puis démarrez |
| 🐧 **Linux** | `TermuxAIHarness-x.y.z-linux-x86_64.AppImage` | Environ 100 Mo ; après `chmod +x`, double-cliquez pour lancer, aucune dépendance à installer |
| 🪟 **Windows** | `TermuxAIHarness-x.y.z-win-x64.zip` | Environ 100 Mo ; décompressez et lancez. Le script `windows/install.ps1` à la racine du dépôt crée un raccourci dans le menu Démarrer |
| 🍎 **macOS** | `TermuxAIHarness-x.y.z-mac-arm64.zip` / `-mac-x64.zip` | Paquets séparés pour puce Apple et Intel. Non signés ; au premier lancement, faites clic droit → Ouvrir |
| 🌐 **Web** | `docs/web/` | Rien à installer : ouvrez la page statique dans un navigateur et saisissez l’adresse locale de `llama-server` |

Exemple de vérification :

```bash
sha256sum -c SHA256SUMS-1.6.5.txt
```

## 🚀 Démarrage rapide

**1. Préparer le moteur d’inférence**

```bash
# Sur toute plateforme, placez llama-server dans le PATH ou dans ~/.local/bin
# https://github.com/ggml-org/llama.cpp/releases
llama-server --version
```

**2. Lancer l’application**

Ouvrez directement l’AppImage / le zip / l’APK. L’application scanne les modèles et trouve `llama-server` elle-même ; si le port 8080 est occupé, elle passe à 8081–8091.

**3. En ligne de commande (Termux / Linux)**

```bash
git clone https://github.com/Huangqia123/termux-ai-harness.git
cd termux-ai-harness
./install.sh          # installe termuxai / termuxai-harness dans ~/.local/bin
termuxai              # démarre le moteur et ouvre le chat
```

## 🧩 Paliers de modèles

| Palier | Appareil cible | Modèle recommandé | Taille | Contexte |
| :--- | :--- | :--- | :--- | :--- |
| Léger | 4 Go de RAM | Qwen2.5-0.5B-Instruct | ~0,4 Go | 1024 |
| Équilibré | 6–8 Go de RAM | Qwen2.5-1.5B-Instruct | ~1,1 Go | 1024 |
| Haut de gamme | 8 Go+ de RAM | Qwen2.5-3B-Instruct Q4_K_M | ~2,0 Go | 2048 |

Détails dans [MODELS.md](MODELS.md). Par rapport au 1.5B, le principal avantage du 3B n’est pas la vitesse mais **la discipline de format** — le 1.5B oublie souvent le protocole de préfixe `CMD:` / `TEXT:`, alors que le 3B le respecte presque toujours, avec un taux d’erreur nettement plus bas.

## 🗂️ Arborescence du projet

```text
termux-ai-harness/
├── app/                 # Application de bureau Electron (main / preload / renderer / web.js)
├── android/             # Coque Android WebView (compilée directement avec aapt2 + d8 + apksigner, sans Gradle)
├── docs/
│   ├── index.html       # Site officiel (chinois/anglais, statistiques de téléchargement en direct depuis Releases)
│   ├── web/             # Interface web
│   ├── manual/          # Manuel chinois de 20 pages
│   └── backup/          # Site de secours
├── bin/                 # Lanceurs termuxai / termuxai-harness
├── windows/             # Scripts PowerShell d’installation et de lancement
├── install.sh           # Script d’installation Termux / Linux
├── download-models.sh   # Téléchargement des modèles
└── build/icons/         # Icônes de l’application
```

## 🛠️ Compilation depuis les sources

```bash
# Application de bureau (plateforme actuelle)
cd app
npm install
npm run dist

# Android (nécessite android-sdk build-tools 34 + JDK)
cd android && cat BUILD.md
```

Les paquets de bureau pour les trois plateformes sont produits par `electron-builder` (`app/dist-app/`) ; Android passe par `aapt2 → d8 → zipalign → apksigner`. **La signature doit continuer d’utiliser `android/signing/termux-ai-harness.keystore`** — changer de clé empêche les anciens utilisateurs de mettre à jour.

## 🔍 Comment ça fonctionne hors ligne

- Inférence : `llama-server` local, `/v1/chat/completions` compatible OpenAI, flux SSE
- Discussion : uniquement en mémoire et dans `localStorage` / `userData` local, jamais envoyée
- Modèles : les fichiers GGUF restent en local ; l’application ne fait que les scanner et les recommander
- Recherche web : **déclenchée uniquement quand l’interrupteur est activé** ; utilise les interfaces publiques Bing / DuckDuckGo / Wikipédia, sans clé
- Lecture de pages web : un `BrowserWindow` hors écran charge la page en local ; `executeJavaScript` extrait le texte et `capturePage()` enregistre une capture dans `userData/shots/`

## ❓ FAQ

<details>
<summary><b>Peut-il démarrer sans llama-server ?</b></summary>

Oui. L’interface s’ouvre normalement et indique précisément ce qui manque ; ajoutez-le puis redémarrez le moteur.
</details>

<details>
<summary><b>Pourquoi une réponse commence-t-elle par null / un fragment vide ?</b></summary>

Corrigé en 1.3.0 : le premier fragment SSE `delta.content` de llama.cpp est souvent le JSON `null` ; les fragments vides sont désormais ignorés.
</details>

<details>
<summary><b>Android : installé, mais le modèle ne s’ouvre pas ?</b></summary>

Depuis la v1.6, l’APK intègre `llama-server` (~13 Mo, avec 9 bibliothèques d’exécution), et l’ouverture extrait automatiquement le moteur. Le modèle reste séparé : placez un GGUF dans `files/models` ou choisissez-le sur la page de démarrage. Seules les anciennes versions (la coque d’interface de 44 Ko) ont besoin d’un `llama-server` installé à part.
</details>

## 📄 Licence et crédits

- Projet : [MIT](LICENSE) © Huangqia123
- Moteur d’inférence : [llama.cpp](https://github.com/ggml-org/llama.cpp) (MIT)
- Modèles : [série Qwen2.5](https://huggingface.co/Qwen) (Apache-2.0)
- Licences des polices et icônes : voir [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

<div align="center">
<br />
<sub>Built for people who want their AI to work when the network doesn't.</sub>
</div>
