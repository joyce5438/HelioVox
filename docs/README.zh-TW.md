<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 原生 macOS 多軌 AI 語音、配樂與 Podcast 廣播製作工作室
**7.6 MB 安裝檔 · 14 MB 原生 Rust/Tauri 軟體（非笨重 Electron）· Gemini 3.8 TTS & Lyria AI 配樂 · 43 項即時 MCP 工具**

[![Version](https://img.shields.io/badge/release-v1.4.3-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20聲線%20%C2%B7%20AI%20配樂-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-41%20項即時工具-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/授權-禁止商用%20Non--Commercial-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · **繁體中文** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 為什麼打造 HelioVox？

製作高品質 AI Podcast、有聲節目或影片旁白，不該整天在終端機跑腳本、手動對齊 WAV 與字幕。

**HelioVox** 是一款以 **Rust + Tauri v2** 打造的原生 macOS 多軌廣播製作工作室，深度整合 **Google Gemini 3.8 Flash TTS**、**Google Lyria AI 配樂生成** 與 **Model Context Protocol (MCP)**。你可以在高雅細緻的 **Apple Liquid Glass ＋ Y2K 廣播控台**介面中直覺剪輯，同時讓 Claude、Antigravity、Cursor、Codex 等 AI 助手透過 MCP 與你即時協作同一張時間軸！

---

## 核心特色

- **🎙️ Gemini 3.8 Flash TTS 全功能整合（30 種官方聲線 · 24+ 國語音）**：所有官方聲線皆原生支援多語系自動偵測發音（不亂翻譯），內建雲端聲線複製、字幕／發音稿雙欄分離、全部 **25 種官方人聲動作標籤**（`<chuckle>`、`<short pause>`、`<breath>`、`<sigh>` 等）與生成前費用預估。
- **✨ 內建 Google Lyria AI 配樂生成與本機配樂庫**：使用同一把 `GEMINI_API_KEY` 呼叫 **Lyria 3 Clip**（30 秒片段 · $0.04）或 **Lyria 3.5**（完整曲目 · $0.08），支援**自訂目標秒數（3–240 秒，自動平滑淡出裁切）**，自動儲存至本機清單並支援試聽／停止切換、★ 星號收藏、行內重新命名與刪除；BGM／音效軌道頭還有一鍵 `✨ AI 生成` 快捷鈕。
- **🎚️ 專業 DAW 級多軌時間軸與 2D 音量包絡線**：
  - **2D 視覺淡入淡出＋音量包絡線**：左右拖曳片段圓點調整淡入／淡出秒數，上下拖曳圓點或中間水平線即時調整音量（0%–150%）。
  - **原音高不變聲調速（0.5x–2.0x）**：單一片段與整條軌道皆可自由加減速且不變聲。
  - **全客製化工作區**：無邊框自由拖拉分割面板、**軌道自由上下拖曳排序**、點台詞／片段自動切換右側雙分頁檢視器、**60–120fps GPU 絲滑播放頭**與高精度置頂時間尺。
  - **一鍵母帶匯出（`Cmd+E`）**：自動輸出 **-16 LUFS** 廣播級 MP3/WAV、精準對齊 `.srt` 字幕與分軌 Stems，支援 100 步復原／重做與即時自動儲存。
- **🎵 龐大免 API Key 免費音效與影視配樂庫**：支援 **★ 常用喜愛** 永久收藏、**64 款內建免版稅廣播音效／BGM**、**🇯🇵 日本 効果音ラボ（200+ 真實錄音免 Key）**、**🎬 Envato Mixkit 影視配樂與剪輯轉場音效（免 Key）** 與 Freesound CC0。
- **🤖 43 項全功能即時 MCP 伺服器（`heliovox-mcp`）**：涵蓋專案、軌道、片段、聲線、免費音效搜尋、**Lyria AI 配樂生成**與母帶匯出，所有操作皆可由 AI 即時操控並同步畫面。
- **🌍 原生 7 國介面語系**：支援 English（預設）、繁體中文、简体中文、日本語、한국어、Español、Français，連試唸例句、導演語氣範本與 AI 連接提示語皆隨語系自動適配。

---

## 快速安裝（macOS）

1. 前往 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下載 **`HelioVox_1.4.3_aarch64.dmg`**（或 **`HelioVox-1.4.3-macOS-arm64.zip`**）。
2. 將 **HelioVox.app** 拖入「應用程式」資料夾開啟。
3. 開啟 **偏好設定（`Cmd+,`）→ AI 引擎與金鑰** 填入 `GEMINI_API_KEY`，即可開始製作！

---

## 授權聲明 — 嚴禁商業使用（Non-Commercial Only）

本專案採用 **HelioVox Non-Commercial Source-Available License (NC-1.0)**：
- ✅ 免費提供**個人學習、非營利研究與個人非商業用途**使用。
- ❌ **嚴禁任何形式之商業使用、轉售、收費 SaaS 託管或商業再分發**。詳情請見 [LICENSE](../LICENSE)。

---

<div align="center">

### 作者 Author

由 **Austin** 設計與開發  
Twitter / X：[**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
