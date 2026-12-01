<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 原生 macOS 多軌 AI 語音與 Podcast 廣播製作工作室
**支援 Google Gemini 3.8 Flash TTS · 36 項全功能即時 MCP 協作 · Apple Liquid Glass 介面**

[![Version](https://img.shields.io/badge/release-v1.3.2-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Platform](https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Native-111827?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20Flash%20TTS-30%20聲線%20%C2%B7%2024%2B%20語言-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-36%20項即時工具-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/授權-禁止商用%20Non--Commercial-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · **繁體中文** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 為什麼打造 HelioVox？

製作高品質 AI Podcast、有聲節目或影片旁白，不該整天在終端機跑腳本、手動對齊 WAV 與字幕。

**HelioVox** 是一款以 **Rust + Tauri v2** 打造的原生 macOS 多軌廣播製作工作室，深度整合 **Google Gemini 3.8 Flash TTS** 與 **Model Context Protocol (MCP)**。你可以在高雅細緻的 **Apple Liquid Glass ＋ Y2K 廣播控台**介面中直覺剪輯，同時讓 Claude、Antigravity、Cursor、Codex 等 AI 助手透過 MCP 與你即時協作同一張時間軸！

---

## 核心特色

- **🎙️ Gemini 3.8 Flash TTS 全功能整合（30 種官方聲線 · 24+ 國語音）**：所有官方聲線皆原生支援多語系自動偵測發音（不亂翻譯），並內建雲端聲線複製、字幕／發音稿雙欄分離、全部 **25 種官方人聲動作標籤**（`<chuckle>`、`<short pause>`、`<breath>`、`<sigh>` 等）與生成前費用預估。
- **🤖 36 項全功能即時 MCP 伺服器（`heliovox-mcp`）**：App 內建 MCP 開關、本機網址、選填 Bearer 金鑰與一鍵複製各家 AI 設定檔與通用提示語，所有按鈕與設定皆可由 AI 透過 MCP 即時操作並同步畫面。
- **🎚️ 專業多軌交錯時間軸**：啟動專案大廳（`Cmd+O`）、關閉專案（`Cmd+W`）、每次編輯自動儲存與 **100 步復原／重做**、連動推移、切割片段（`Cmd+B`）、頭尾修剪、淡入淡出，一鍵匯出 **-16 LUFS** 廣播母帶、精準 `.srt` 字幕與分軌 Stems。
- **🎵 龐大免 API Key 免費音效與影視配樂庫**：支援 **★ 常用喜愛** 永久收藏、**64 款內建免版稅廣播音效／BGM**、**🇯🇵 日本 効果音ラボ（200+ 真實錄音免 Key）**、**🎬 Envato Mixkit 影視配樂與剪輯轉場音效（免 Key）** 與 Freesound CC0。
- **🌍 原生 7 國介面語系**：支援 English（預設）、繁體中文、简体中文、日本語、한국어、Español、Français，連試唸例句、導演語氣範本與 AI 連接提示語皆隨語系自動適配。

---

## 快速安裝（macOS）

1. 前往 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下載 **`HelioVox-1.3.2-macOS-arm64.dmg`**（或 `.zip`）。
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
