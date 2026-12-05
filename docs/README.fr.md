<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### Studio macOS natif multipiste de voix IA, musique et podcast
**DMG 7.6 Mo · App native macOS 14 Mo (Rust/Tauri, zéro Electron) · Gemini 3.8 TTS & Lyria · 50 outils MCP**

[![Version](https://img.shields.io/badge/release-v1.5.2-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20Voix%20%C2%B7%20BGM%20IA-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-50%20Outils%20Live-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Français**

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## Fonctionnalités clés

### 🌐 Traduction multilingue en un clic ＋ Clonage vocal multilingue
- **Un seul script → 24+ langues avec les mêmes voix** : Cliquez sur **`🌐 Traduire`** depuis le studio ou l'accueil pour traduire l'intégralité de votre script en **24+ langues Gemini 3.8 TTS** via **Gemini 3.8 Flash** avec votre même `GEMINI_API_KEY`.
- **Vos voix clonées dans toutes les langues** : Duplique le projet sans jamais écraser l'original, conserve toutes les voix (**y compris vos voix clonées**), pistes BGM/SFX et balises vocales (`<chuckle>`, `<short pause>`, etc.), et peut synthétiser tout l'épisode doublé + `.srt` en un clic.

### 🎙️ Studio Gemini 3.8 Flash TTS (30 voix · 24+ langues)
- **30 voix officielles multilingues** + **clonage vocal cloud**, architecture double texte (`display_text` pour `.srt` et `tts_text` avec 25 balises vocales), et **génération ligne par ligne ou par lot** avec estimation de coût et historique des prises.

### ✨ Générateur musical IA Google Lyria & bibliothèque locale
- Générez des BGM stéréo 44,1 kHz avec **Lyria 3 Clip** (\$0.04) ou **Lyria 3.5** (\$0.08), durée personnalisée (3–240s), favoris et sauvegarde locale.

### 🎚️ Timeline DAW multipiste, Montage IA & Mastering
- **✨ Suite Montage IA** : **Suppression auto des silences par clip** (préserve les pauses naturelles entre clips), **auto-ducking BGM en un clic** et réalignement automatique.
- **Enveloppe de volume 2D**, vitesse sans altération de hauteur (`0.5x–2.0x`), 100 niveaux d'annulation et export **-16 LUFS** MP3/WAV + `.srt` + Stems.

### 🎵 Immense bibliothèque SFX & BGM gratuite sans clé API
- **64 sons CC0 intégrés**, **🇯🇵 SoundEffect-Lab (200+)**, **🎬 Envato Mixkit**, **🎧 Unminus** et **🌐 Openverse CC0** sans aucune clé API.

### 🤖 50 outils MCP en direct & présence AI Co-Pilot
- Binaire natif Rust **`heliovox-mcp`** intégré dans `HelioVox.app` pour un pilotage temps réel par Claude, Antigravity, Cursor ou Codex, avec pastille **`✦ AI Co-Pilot`** et halo doré sur les éléments modifiés.

---

## Démarrage rapide (macOS)

1. Téléchargez **`HelioVox_1.5.2_universal.dmg`** (ou **`HelioVox-1.5.2-macOS-universal.zip`**) depuis [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest).
2. Glissez **HelioVox.app** dans `/Applications` et lancez l'application.
3. Saisissez votre `GEMINI_API_KEY` dans **Préférences (`Cmd+,`)**.

---

## Licence — Usage non commercial uniquement (Non-Commercial Only)

Distribué sous **HelioVox Non-Commercial Source-Available License (NC-1.0)** — gratuit pour un usage personnel et éducatif ; tout usage commercial est interdit ([LICENSE](../LICENSE)).

<div align="center">

Created with ☀️ by **Austin** · X : [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
