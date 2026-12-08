<div align="center">

<img src="docs/assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### Native macOS Multi-Track AI Voice, Music & Podcast Broadcast Studio
**13 MB Universal macOS DMG · Native Rust/Tauri App (Zero Electron Bloat) · Gemini 3.8, Seed TTS 3.0, Fish Audio S3 & Lyria AI Music · 52-Tool Live MCP Server**

[![Version](https://img.shields.io/badge/release-v1.5.5-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-13%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20%2B%20Seed%203.0%20%2B%20Fish%20S3-70%20Voices%20%C2%B7%20Lyria%20BGM-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20Live%20Tools-10B981?style=for-the-badge)](MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](LICENSE)

**English** · [繁體中文](docs/README.zh-TW.md) · [简体中文](docs/README.zh-CN.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [Español](docs/README.es.md) · [Français](docs/README.fr.md)

<br />

<img src="docs/assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## Why HelioVox?

Creating studio-grade AI podcasts, voiceovers, and video narrations shouldn't mean juggling raw API scripts, messy WAV folders, and broken subtitles.

**HelioVox** is a lightning-fast **native macOS (Rust + Tauri v2)** multi-track broadcast workstation built around **Google Gemini 3.8 Flash TTS**, **ByteDance Seed TTS 3.0**, **Fish Audio S3 Pro**, **Google Lyria AI Music**, and **Model Context Protocol (MCP)** — letting you edit visually in a refined **Apple Liquid Glass + Y2K Broadcast** interface while AI agents (Claude, Antigravity, Cursor, Codex) co-produce live on the exact same timeline.

---

## Key Features

### 🌐 One-Click Multi-Language Script Translation & Multilingual Voice Cloning
- **One Script → 24+ Languages in the Exact Same Voices**: Click **`🌐 Translate`** from any project in the **Studio** or **Project Hub** to translate your entire podcast script into **24+ Gemini TTS languages** (English, Mandarin, Japanese, Korean, Spanish, French, German, Thai, Vietnamese, and more) via **Gemini 3.8 Flash** using your same `GEMINI_API_KEY`.
- **Same Cloned Voices Across Languages**: Automatically duplicates your project (never overwriting the original), preserves all speaker voices — **including your cloned voices** — plus BGM & SFX tracks, keeps inline vocal tags (`<chuckle>`, `<short pause>`, etc.) intact, and optionally batch-synthesizes the full dubbed episode + aligned `.srt` subtitles in one click.

### 🎙️ 3-Engine TTS Studio: Gemini 3.8 + ByteDance Seed TTS 3.0 + Fish Audio S3 Pro
- **Per-Track 3-Engine Coexistence**: Mix **Google Gemini 3.8 Flash TTS**, **ByteDance Seed TTS 3.0**, and **Fish Audio S3 Pro** on different speaker tracks in the same project simultaneously (`[Gemini]` / `[Seed]` / `[Fish]` track prefixes), with the Inspector 3-way engine bar and tag palette automatically following the selected line's track.
- **Google Gemini 3.8 Flash TTS (30 Voices · 24+ Languages)**: All 30 official multilingual prebuilt voices (`Zephyr`, `Puck`, `Charon`, `Kore`, `Fenrir`, `Aoede`, etc.) with automatic language detection, cloud **Voice Cloning** (20–25s sample + 5s consent), and all **25 official inline vocal tags** (`<chuckle>`, `<laugh>`, `<short pause>`, `<breath>`, `<sigh>`, `<gasp>`, `<whisper>`, etc.).
- **ByteDance Seed TTS 3.0 (40 Official Voices · BytePlus & Volcengine)**: Supports both **BytePlus (International)** and **Volcengine (China)** `v3/tts/unidirectional` APIs, 40 curated official voices + custom cloned `SpeakerID` slots, all **82 official `[bracket]` emotion/vocal tags**, and automatic bidirectional Gemini `<tag>` ↔ Seed `[tag]` conversion.
- **Fish Audio S3 Pro (`s3-pro-free` Free API / `s3-pro` / `drama-3`)**: Direct integration with Fish Audio's 68-language S3 Pro engine (including free tier API), live online search & pagination across **50,000+ community voices**, trending charts, personal clones, 7-category Voice Studio (`All · Preset Female · Preset Male · Quick · Cloned · Community · Trending`), and automatic Gemini `<tag>` ↔ Fish `[bracket]` tag conversion.
- **Extensible Custom Engines (`+ Add Engine`)**: Optionally plug in local or cloud OpenAI-compatible `/v1/audio/speech` servers (**Kokoro-FastAPI**, **MLX-Audio**, **OpenAI TTS**, or any custom endpoint) with a horizontally scrollable Inspector engine rail, per-engine Quick-Slots, and safe automatic vocal-tag stripping.
- **Voice Studio & Slim Quick-Slots**: Clean 4-field localized voice cards, instant `24+ Langs` hover tooltip, up to **8 Quick-Slot favorites** per engine, and per-card **`Apply ▾`** popover to assign any voice directly to an existing speaker track or create a **`+ New Speaker Track`**.
- **Dual-Text Architecture (SRT vs. TTS) & Cost Guard**: Keep `display_text` crystal-clean for `.srt` subtitles while customizing `tts_text` and whole-line **Director Style** prompts; generate line-by-line (with **Take 1 / Take 2 / Take 3** history) or batch-generate **Missing** / **All** with real-time USD/TWD cost estimates.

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

### 🤖 100% AI-Operable via Built-in MCP Server (52 Live Tools)
- Ships with a native Rust **`heliovox-mcp`** binary bundled inside `HelioVox.app` (`Contents/MacOS/heliovox-mcp`).
- **52 Full-Parity MCP Tools + 2 Resources + 2 Prompts**: Every project, track, clip, voice, free SFX search, **Lyria AI music generation**, **Auto-Trim Silence**, **Smart Auto-Ducking**, **Live Playback Control**, preference, and export action can be driven by **Claude Desktop, Antigravity, Cursor, Windsurf, or Codex** with **real-time UI sync**.
- **✦ Live AI Co-Pilot Presence**: Whenever an external AI edits your timeline via MCP, a top-center Liquid Glass pill (`✦ AI Co-Pilot`) slides in and the touched clip or script line pulses with a 1.4s golden shimmer ring.
- Built-in **MCP Connection Center** in Preferences (`Cmd+,`): toggle server on/off, configure optional Bearer Token security, and one-click copy client JSON or a localized universal AI prompt.

### 🌍 Native 7-Language UI
Switch seamlessly between **English (Default)**, **繁體中文**, **简体中文**, **日本語**, **한국어**, **Español**, and **Français** — automatically adapting UI copy, audition sentences, director presets, and MCP prompts.

---

## Quick Start (macOS)

1. Download **`HelioVox_1.5.5_universal.dmg`** (or **`HelioVox-1.5.5-macOS-universal.zip`**) from the [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest).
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
