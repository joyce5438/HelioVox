<div align="center">

<img src="docs/assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### Native macOS Multi-Track AI Voice & Podcast Broadcast Studio
**Powered by Google Gemini 3.8 Flash TTS · 36-Tool Live MCP Server · Apple Liquid Glass UI**

[![Version](https://img.shields.io/badge/release-v1.4.2-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Platform](https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Native-111827?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20Flash%20TTS-30%20Voices%20%C2%B7%2024%2B%20Languages-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-36%20Live%20Tools-10B981?style=for-the-badge)](MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](LICENSE)

**English** · [繁體中文](docs/README.zh-TW.md) · [简体中文](docs/README.zh-CN.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md)

<br />

<img src="docs/assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## Why HelioVox?

Creating studio-grade AI podcasts, voiceovers, and video narrations shouldn't mean juggling raw API scripts, messy WAV folders, and broken subtitles.

**HelioVox** is a lightning-fast **native macOS (Rust + Tauri v2)** multi-track broadcast workstation built around **Google Gemini 3.8 Flash TTS** and **Model Context Protocol (MCP)** — letting you edit visually in a refined **Apple Liquid Glass + Y2K Broadcast** interface while AI agents (Claude, Antigravity, Cursor, Codex) can co-produce live on the exact same timeline.

---

## Key Features

### 🎙️ Gemini 3.8 Flash TTS Studio (30 Voices · 24+ Languages)
- **All 30 Official Multilingual Prebuilt Voices** (`Zephyr`, `Puck`, `Charon`, `Kore`, `Fenrir`, `Aoede`, etc.) — every voice natively speaks **24+ languages** (English, Mandarin, Japanese, Korean, Spanish, French, German, and more) with automatic language detection and **zero unwanted translation**.
- **Cloud Voice Cloning**: Upload a 20–25s voice sample + 5s consent recording directly inside the extensible **Multi-Provider Voice Studio** (with expansion slots ready for Local MLX/Kokoro/GPT-SoVITS & 3rd-party APIs).
- **Dual-Text Architecture (SRT vs. TTS)**: Keep `display_text` crystal-clean for `.srt` subtitles while customizing `tts_text` with phonetic tweaks and **all 25 official Gemini inline vocal tags** (`<chuckle>`, `<laugh>`, `<short pause>`, `<breath>`, `<sigh>`, `<gasp>`, `<whisper>`, etc.) plus whole-line **Director Style** prompts.
- **Cost Guard**: Real-time USD/TWD cost estimation before batch synthesis, plus per-line **Take Re-roll** history.

### 🤖 100% AI-Operable via Built-in MCP Server (36 Live Tools)
- Ships with a native Rust **`heliovox-mcp`** binary bundled inside `HelioVox.app` (`Contents/MacOS/heliovox-mcp`).
- **36 Full-Parity MCP Tools + 2 Resources + 2 Prompts**: Every button, track, clip, voice, sound search, preference, and export action can be operated by **Claude Desktop, Antigravity, Cursor, Windsurf, or Codex** with **real-time UI sync**.
- Built-in **MCP Connection Center** in Preferences (`Cmd+,`): toggle server on/off, configure optional Bearer Token security, and one-click copy client JSON or a localized universal AI prompt.

### 🎚️ Multi-Track Broadcast Timeline & Mastering
- **Project Hub Launcher** (`Cmd+O`) & **Close Project** (`Cmd+W`), automatic instant save, and **100-step Undo/Redo** (`Cmd+Z` / `Cmd+Shift+Z`).
- Staggered speaker tracks, BGM & SFX tracks, drag-to-move with **Ripple Edit**, head/tail trimming, **Split at Playhead (`Cmd+B`)**, per-clip gain & fade-in/out, and live **ON AIR / LED Timecode / VU Meter**.
- **One-Click Master Export (`Cmd+E`)**: Broadcast-ready **-16 LUFS** MP3/WAV, perfectly aligned `.srt` subtitles, and optional per-track **Stems**.

### 🎵 Huge Zero-API-Key Free SFX & Video BGM Library
- **★ Favorites Tab**: Star your go-to sounds from any source and save them permanently.
- **64 Built-in Royalty-Free Broadcast SFX & BGM**: Intros, transitions, variety SFX, lo-fi/jazz/tech BGM, and ambient beds — 100% offline CC0.
- **🇯🇵 Japan SoundEffect-Lab (`効果音ラボ`)**: 200+ studio-recorded Japanese commercial-free SFX across 6 categories — **zero API key**.
- **🎬 Envato Mixkit Stock Music & Video SFX**: Pro video-editing BGM tracks & transition SFX — **zero API key**.
- **Freesound CC0**: Optional free API key expansion.

### 🌍 Native 7-Language UI
Switch seamlessly between **English (Default)**, **繁體中文**, **简体中文**, **日本語**, **한국어**, **Español**, and **Français** — automatically adapting UI copy, audition sentences, director presets, and MCP prompts.

---

## Quick Start (macOS)

1. Download **`HelioVox-1.4.2-macOS-arm64.dmg`** (or `.zip`) from the [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest).
2. Drag **HelioVox.app** into `/Applications` and launch.
3. Open **Preferences (`Cmd+,`) → AI Engines & Keys** and enter your `GEMINI_API_KEY` (auto-detected if stored in macOS Keychain via `gemini-api` CLI).
4. Optional: Open **Preferences → MCP & AI Agents** to copy the ready-to-paste `mcp_config.json` for Claude / Cursor / Antigravity!

---

## Build from Source

```bash
git clone https://github.com/joyce5438/HelioVox.git
cd HelioVox
npm install
cargo build --release --manifest-path src-tauri/Cargo.toml --bin heliovox-mcp
npx tauri build --bundles app,dmg
```

---

## License — Non-Commercial Only (禁止商用)

This project is released under the **HelioVox Non-Commercial Source-Available License (NC-1.0)**.
- ✅ Free for **personal, educational, and non-commercial research use**.
- ❌ **Commercial use, resale, paid SaaS hosting, or commercial redistribution is strictly prohibited** without prior written permission from the author. See [LICENSE](LICENSE) for full terms.

---

<div align="center">

### Author

Created with ☀️ by **Austin**  
Follow on X (Twitter): [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
