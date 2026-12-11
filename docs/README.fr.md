<div align="center">

- v1.8.0: Canvas and viewport-culled timeline for 5,000+ clips, virtualized script list, and instant vocal cleanup A/B audition.

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### Studio natif macOS et Windows multipiste de voix IA, musique et podcast
**DMG Universal macOS 14 Mo · App native (Rust/Tauri, zéro Electron) · Gemini 3.8, Seed TTS 3.0, Fish Audio S3, ElevenLabs & Lyria · 52 outils MCP**

[![Version](https://img.shields.io/badge/release-v1.8.0-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-14%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20%2B%20Seed%203.0%20%2B%20Fish%20S3-70%20Voix%20%C2%B7%20Lyria%20BGM-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20Outils%20Live-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Français**

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## Fonctionnalités clés

- **ElevenLabs v4 et ElevenLabs Music v2** pour générer voix et musique.
- **Vérificateur de prononciation entre langues** : dictionnaire intégré de 28 729 différences entre Taïwan et la Chine continentale, détection des années et règles personnelles ; seul le texte TTS est modifié, sans toucher aux sous-titres.
- **Export M4A** avec pochette et métadonnées ID3/MP4 complètes ; segmentation SRT intelligente alignée sur le WAV, en modes compact ou standard, avec suppression facultative de la ponctuation finale.
- **macOS Universal et Windows x64 natifs** : FFmpeg est inclus sous Windows, sans fenêtre de console intempestive.

### 🌐 Traduction multilingue en un clic ＋ Clonage vocal multilingue
- **Un seul script → 24+ langues avec les mêmes voix** : Cliquez sur **`🌐 Traduire`** depuis le studio ou l'accueil pour traduire l'intégralité de votre script en **24+ langues Gemini 3.8 TTS** via **Gemini 3.8 Flash** avec votre même `GEMINI_API_KEY`.
- **Vos voix clonées dans toutes les langues** : Duplique le projet sans jamais écraser l'original, conserve toutes les voix (**y compris vos voix clonées**), pistes BGM/SFX et balises vocales (`<chuckle>`, `<short pause>`, etc.), et peut synthétiser tout l'épisode doublé + `.srt` en un clic.

### 🎙️ Studio TTS 4 Moteurs Phares : Gemini 3.8 ＋ Seed TTS 3.0 ＋ Fish Audio S3 ＋ ElevenLabs
- **Coexistence de 4 moteurs par piste** : Combinez **Google Gemini 3.8 Flash TTS** (30 voix · 24+ langues), **ByteDance Seed TTS 3.0** (40 voix · 82 balises `[bracket]`), **Fish Audio S3 Pro** (`s3-pro-free` gratuit / `s3-pro` · 50 000+ voix) et **ElevenLabs** (`eleven_v3` avec balises `[bracket]` et 3 modes de stabilité, `multilingual_v2`, `flash_v2_5`, 12 voix officielles + clones + Voice Library) sur différentes pistes (`[Gemini]` / `[Seed]` / `[Fish]` / `[EL]`).
- **Moteurs locaux et cloud extensibles (`+ Ajouter un moteur`)** : Ajoutez **Kokoro-FastAPI**, **MLX-Audio (y compris IndexTTS 2.5)**, **Qwen TTS Flash** (Alibaba Cloud DashScope natif Singapour/Pékin) ou tout serveur compatible OpenAI `/v1/audio/speech`.
- **Voice Studio, Quick-Slots & double texte** : Jusqu'à 8 favoris rapides par moteur, menu **`Apply ▾`** par carte pour assigner une voix à une piste ou en créer une nouvelle, architecture double texte (`display_text` / `tts_text`) et synthèse ligne par ligne ou par lot avec estimation de coût.

### ✨ Générateur musical IA Google Lyria & bibliothèque locale
- Générez des BGM stéréo 44,1 kHz avec **Lyria 3 Clip** (\$0.04) ou **Lyria 3.5** (\$0.08), durée personnalisée (3–240s), favoris et sauvegarde locale.

### 🎚️ Timeline DAW multipiste, Montage IA & Mastering
- **✨ Suite Montage IA** : **Suppression auto des silences par clip** (préserve les pauses naturelles entre clips), **auto-ducking BGM en un clic** et réalignement automatique.
- **Enveloppe de volume 2D**, vitesse sans altération de hauteur (`0.5x–2.0x`), 100 niveaux d'annulation et export **-16 LUFS** MP3/WAV + `.srt` + Stems.

### 🎵 Immense bibliothèque SFX & BGM gratuite sans clé API
- **64 sons CC0 intégrés**, **🇯🇵 SoundEffect-Lab (200+)**, **🎬 Envato Mixkit**, **🎧 Unminus** et **🌐 Openverse CC0** sans aucune clé API.

### 🤖 52 outils MCP en direct & présence AI Co-Pilot
- Binaire natif Rust **`heliovox-mcp`** intégré dans `HelioVox.app` pour un pilotage temps réel par Claude, Antigravity, Cursor ou Codex, avec pastille **`✦ AI Co-Pilot`** et halo doré sur les éléments modifiés.

---

## Démarrage rapide (macOS / Windows)

**Windows :** Téléchargez et exécutez **`HelioVox_1.8.0_x64-setup.exe`** depuis [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) ; FFmpeg est inclus. Si Windows SmartScreen affiche un avertissement au premier lancement, cliquez sur **Informations complémentaires → Exécuter quand même**.

**macOS:**

1. Téléchargez **`HelioVox_1.8.0_universal.dmg`** (ou **`HelioVox-1.8.0-macOS-universal.zip`**) depuis [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest).
2. Glissez **HelioVox.app** dans `/Applications` et lancez l'application.
3. Saisissez votre `GEMINI_API_KEY` dans **Préférences (`Cmd+,`)**.

---

## Licence — Usage non commercial uniquement (Non-Commercial Only)

Distribué sous **HelioVox Non-Commercial Source-Available License (NC-1.0)** — gratuit pour un usage personnel et éducatif ; tout usage commercial est interdit ([LICENSE](../LICENSE)).

<div align="center">

Created with ☀️ by **Austin** · X : [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
