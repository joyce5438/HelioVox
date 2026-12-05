<div align="center">

<img src="docs/assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### Native macOS Multi-Track AI Voice, Music & Podcast Broadcast Studio
**7.6 MB DMG · 14 MB Native Rust/Tauri App (Zero Electron Bloat) · Gemini 3.8 TTS & Lyria AI Music · 50-Tool Live MCP Server**

[![Version](https://img.shields.io/badge/release-v1.5.2-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20Voices%20%C2%B7%20AI%20BGM-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-50%20Live%20Tools-10B981?style=for-the-badge)](MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](LICENSE)

**English** · [繁體中文](docs/README.zh-TW.md) · [简体中文](docs/README.zh-CN.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md)

<br />

<img src="docs/assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## Why HelioVox?

Creating studio-grade AI podcasts, voiceovers, and video narrations shouldn't mean juggling raw API scripts, messy WAV folders, and broken subtitles.

**HelioVox** is a lightning-fast **native macOS (Rust + Tauri v2)** multi-track broadcast workstation built around **Google Gemini 3.8 Flash TTS**, **Google Lyria AI Music**, and **Model Context Protocol (MCP)** — letting you edit visually in a refined **Apple Liquid Glass + Y2K Broadcast** interface while AI agents (Claude, Antigravity, Cursor, Codex) co-produce live on the exact same timeline.

---

## Key Features

### 🌐 One-Click Multi-Language Script Translation & Multilingual Voice Cloning
- **One Script → 24+ Languages in the Exact Same Voices**: Click **`🌐 Translate`** from any project in the **Studio** or **Project Hub** to translate your entire podcast script into **24+ Gemini TTS languages** (English, Mandarin, Japanese, Korean, Spanish, French, German, Thai, Vietnamese, and more) via **Gemini 3.8 Flash** using your same `GEMINI_API_KEY`.
- **Same Cloned Voices Across Languages**: Automatically duplicates your project (never overwriting the original), preserves all speaker voices — **including your cloned voices** — plus BGM & SFX tracks, keeps inline vocal tags (`<chuckle>`, `<short pause>`, etc.) intact, and optionally batch-synthesizes the full dubbed episode + aligned `.srt` subtitles in one click.

### 🎙️ Gemini 3.8 Flash TTS Studio (30 Voices · 24+ Languages)
- **All 30 Official Multilingual Prebuilt Voices** (`Zephyr`, `Puck`, `Charon`, `Kore`, `Fenrir`, `Aoede`, etc.) — every voice natively speaks **24+ languages** (English, Mandarin, Japanese, Korean, Spanish, French, German, and more) with automatic language detection and **zero unwanted translation**.
- **Cloud Voice Cloning**: Upload a 20–25s voice sample + 5s consent recording directly inside the extensible **Multi-Provider Voice Studio** (with expansion slots ready for Local MLX/Kokoro/GPT-SoVITS & 3rd-party APIs).
- **Dual-Text Architecture (SRT vs. TTS)**: Keep `display_text` crystal-clean for `.srt` subtitles while customizing `tts_text` with phonetic tweaks and **all 25 official Gemini inline vocal tags** (`<chuckle>`, `<laugh>`, `<short pause>`, `<breath>`, `<sigh>`, `<gasp>`, `<whisper>`, etc.) plus whole-line **Director Style** prompts.
- **Line-by-Line & Batch Synthesis + Cost Guard**: Generate any individual line on demand (with full **Take 1 / Take 2 / Take 3** Re-roll history), or batch-generate **Missing** / **All** lines in one click — always previewing real-time USD/TWD cost estimates before synthesis.

### ✨ Built-in Google Lyria AI Music Generator & Local Library
- Generate custom **44.1 kHz stereo BGM, intros, and ambient beds** using your same `GEMINI_API_KEY` via **Lyria 3 Clip** (30s · \$0.04) or **Lyria 3.5** (full-length · \$0.08).
- **Custom Target Duration (3–240s)**: Type any exact duration — shorter clips are automatically trimmed with a smooth FFmpeg fade-out.
- **Persistent Local AI Library**: Every generated track is auto-saved locally with instant single-channel **Preview / Stop**, **Insert to Timeline**, **★ Star Favorites**, **Inline Rename**, and **Delete** — plus a one-click **`✨ AI Gen`** shortcut right on BGM & SFX track headers.

### 🎚️ Pro DAW Multi-Track Timeline, Smart Edit & Mastering
- **✨ Smart Edit Suite**:
  - **Per-Clip Auto-Trim Silence**: Automatically trims leading & trailing dead air strictly inside each individual audio clip while preserving natural conversational gaps between clips.
  - **One-Click Smart BGM Auto-Ducking**: Automatically ducks background music beneath active speech with smooth crossfades.
  - **Auto-Stagger & Ripple Edit**: Instantly re-stagger multi-speaker dialogue tracks with any custom gap.
- **2D Visual Volume Envelope & Fade Handles**: Drag clip handles **horizontally** for smooth Fade-In/Fade-Out ramps and **vertically** (or drag the horizontal gain line) to dial clip volume (0%–150%) with live HUD readouts.
- **Pitch-Preserved Speed Control (`0.5x–2.0x`)**: Speed up or slow down any individual clip or entire track without chipmunk/robot pitch distortion.
- **Flexible Workspace**: Borderless edge-drag resizable panels (Script ↔ Timeline & List ↔ Inspector), **vertical drag-to-reorder tracks**, auto-switching **2-Tab Inspector** (`🎙️ Director & TTS` | `🎚️ Clip Properties`), **60–120fps GPU playhead**, and sticky high-precision time ruler.
- **Project Hub (`Cmd+O`) & Mastering (`Cmd+E`)**: Instant auto-save, **100-step Undo/Redo**, Split at Playhead (`Cmd+B`), and one-click **-16 LUFS** broadcast MP3/WAV export with aligned `.srt` subtitles and optional per-track **Stems**.

### 🎵 Huge Zero-API-Key Free SFX & Video BGM Library
- **★ Favorites Tab**: Star your go-to sounds from any source (including AI-generated music) and save them permanently.
- **64 Built-in Royalty-Free Broadcast SFX & BGM**: Intros, transitions, variety SFX, lo-fi/jazz/tech BGM, and ambient beds — 100% offline CC0.
- **🇯🇵 Japan SoundEffect-Lab (`効果音ラボ`)**: 200+ studio-recorded Japanese commercial-free SFX across 6 categories — **zero API key**.
- **🎬 Envato Mixkit Stock Music & Video SFX**: Pro video-editing BGM tracks & transition SFX — **zero API key**.
- **🎧 Unminus Curated Free BGM**: Handpicked high-quality royalty-free background music — **zero API key, no attribution required**.
- **🌐 Openverse (Official WordPress Audio API)**: Thousands of CC0 / Public Domain music & SFX via official public REST API — **zero API key**.
- **Freesound CC0**: Optional free API key expansion.

### 🤖 100% AI-Operable via Built-in MCP Server (50 Live Tools)
- Ships with a native Rust **`heliovox-mcp`** binary bundled inside `HelioVox.app` (`Contents/MacOS/heliovox-mcp`).
- **50 Full-Parity MCP Tools + 2 Resources + 2 Prompts**: Every project, track, clip, voice, free SFX search, **Lyria AI music generation**, **Auto-Trim Silence**, **Smart Auto-Ducking**, **Live Playback Control**, preference, and export action can be driven by **Claude Desktop, Antigravity, Cursor, Windsurf, or Codex** with **real-time UI sync**.
- **✦ Live AI Co-Pilot Presence**: Whenever an external AI edits your timeline via MCP, a top-center Liquid Glass pill (`✦ AI Co-Pilot`) slides in and the touched clip or script line pulses with a 1.4s golden shimmer ring.
- Built-in **MCP Connection Center** in Preferences (`Cmd+,`): toggle server on/off, configure optional Bearer Token security, and one-click copy client JSON or a localized universal AI prompt.

### 🌍 Native 7-Language UI
Switch seamlessly between **English (Default)**, **繁體中文**, **简体中文**, **日本語**, **한국어**, **Español**, and **Français** — automatically adapting UI copy, audition sentences, director presets, and MCP prompts.

---

## Quick Start (macOS)

1. Download **`HelioVox_1.5.2_universal.dmg`** (or **`HelioVox-1.5.2-macOS-universal.zip`**) from the [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest).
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
