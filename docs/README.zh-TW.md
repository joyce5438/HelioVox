<div align="center">

- v1.8.0: Canvas and viewport-culled timeline for 5,000+ clips, virtualized script list, and instant vocal cleanup A/B audition.

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 原生 macOS 與 Windows 多軌 AI 語音、配樂與 Podcast 廣播製作工作室
**14 MB Universal macOS 安裝檔 · 原生 Rust/Tauri 軟體（非笨重 Electron）· Gemini 3.8、Seed TTS 3.0、Fish Audio S3、ElevenLabs & Lyria AI 配樂 · 52 項即時 MCP 工具**

[![Version](https://img.shields.io/badge/release-v1.8.0-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-14%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/4%20大主力%20TTS%20引擎-Gemini%20%C2%B7%20Seed%20%C2%B7%20Fish%20%C2%B7%20ElevenLabs-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20項即時工具-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/授權-禁止商用%20Non--Commercial-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · **繁體中文** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 為什麼打造 HelioVox？

製作高品質 AI Podcast、配音解說與影片旁白，不該被迫在零散的 Python 腳本、雜亂的 WAV 資料夾與對不齊的字幕檔之間來回切換。

**HelioVox** 是一款輕快流暢的 **原生 macOS 與 Windows（Rust + Tauri v2）** 多軌廣播製作工作站，深度整合 **Google Gemini 3.8 Flash TTS**、**ByteDance Seed TTS 3.0**、**Fish Audio S3 Pro**、**ElevenLabs**、**Google Lyria AI 音樂生成** 與 **Model Context Protocol（MCP）** —— 讓你在精緻的 **Apple Liquid Glass + Y2K 廣播控台** 介面裡直覺剪輯，同時讓 Claude、Antigravity、Cursor、Codex 等 AI 代理直接在同一條時間軸上即時協作。

---

## 核心特色

- **ElevenLabs v4 與 ElevenLabs Music v2**：生成語音與配樂。
- **跨語發音檢查**：內建 28,729 筆台灣／中國大陸用語差異字典、年份偵測與個人規則；只修改 TTS 發音稿，不影響字幕。
- **M4A 匯出**支援封面與完整 ID3／MP4 中繼資料；智慧 WAV 對齊 SRT 分段提供精簡／標準模式，可選擇移除句尾標點。
- **原生 macOS Universal 與 Windows x64**：Windows 內建 FFmpeg，執行時不跳出主控台視窗。

### 🌐 一鍵劇本多語翻譯 ＋ 多語語音克隆（同一份劇本，24+ 國語言發聲）
- **一鍵轉換為其他語言**：無論在**編輯區**或**專案大廳**，點擊 **`🌐 多語版`** 即可用同一把 `GEMINI_API_KEY` 透過 **Gemini 3.8 Flash** 將整份劇本翻譯成 **24+ 種 Gemini TTS 原生支援語言**（英、中、日、韓、西、法、德、泰、越等）。
- **原班克隆聲線跨語發聲**：自動另存全新專案（絕不覆蓋原檔），完整保留所有角色聲線（**包含你的克隆聲線**）與 BGM／音效軌，保留 `<chuckle>`、`<short pause>` 等情緒標籤，並可一鍵批次生成整集外語配音與對齊的 `.srt` 字幕。

### 🎙️ 四大主力 TTS 語音工作室：Gemini 3.8 ＋ Seed TTS 3.0 ＋ Fish Audio S3 ＋ ElevenLabs
- **多軌道四引擎共存**：同一個專案裡，不同說話軌道可同時混用 **Google Gemini 3.8 Flash TTS**、**ByteDance Seed TTS 3.0**、**Fish Audio S3 Pro** 與 **ElevenLabs**（軌道下拉明確標示 `[Gemini]` / `[Seed]` / `[Fish]` / `[EL]`），右側檢視器引擎切換列、情緒標籤庫與語音控制項會自動跟隨選中台詞的軌道引擎。
- **Google Gemini 3.8 Flash TTS（30 聲線 · 24+ 語言）**：全部 30 款官方多語內建聲線（自動偵測語種絕不誤譯）、雲端 **聲線克隆**（20–25 秒樣本＋5 秒授權），以及全部 **25 種官方情緒標籤**（`<chuckle>`、`<laugh>`、`<short pause>`、`<sigh>` 等）。
- **ByteDance Seed TTS 3.0（40 官方聲線 · BytePlus 國際版 & 火山引擎中國版）**：完整支援 `v3/tts/unidirectional` API、40 款官方音色與自訂克隆 `SpeakerID`、全部 **82 種官方 `[bracket]` 情緒／人聲標籤**，並支援 Gemini `<tag>` ↔ Seed `[tag]` 雙向自動轉換。
- **Fish Audio S3 Pro（`s3-pro-free` 免費 API / `s3-pro` / `drama-3`）**：直連 Fish Audio 68 國語言 S3 Pro 引擎（預設支援免費 Fair-Use API），內建 7 大分類聲線庫（全部／預設女聲／預設男聲／常用／克隆／社群聲線／熱門聲線）、即時線上搜尋官網數萬個社群音色＋翻頁載入，並自動與 Gemini／Seed 雙向轉換情緒標籤。
- **ElevenLabs（`eleven_v3` / `eleven_multilingual_v2` / `eleven_flash_v2_5` / `eleven_turbo_v2_5`）**：原生支援 **12 組官方預設聲線**、帳號內克隆聲線同步（`/v1/voices`）與**社群聲線庫即時搜尋**（`/v1/shared-voices`）；支援 **Eleven v3 `[方括號]` 情緒演技標籤**與專屬三段穩定度（`Creative / Natural / Robust`）＋語速控制，以及 v2/v2.5 完整 Stability / Similarity / Style / Speed 滑桿。
- **可擴充本機與雲端引擎（`＋ 新增引擎`）**：除了四大主力外，內建 **Kokoro-FastAPI（本機）**、**MLX-Audio（本機，支援 IndexTTS 2.5）**、**Qwen TTS Flash（阿里雲 DashScope 原生，附新加坡國際站／北京中國站切換）** 與通用 OpenAI 相容 `/v1/audio/speech` 自訂引擎。
- **3 倍速並發批次生成＋防爆檔原子存檔**：批次 TTS 支援 3 路並發與單句容錯、專案與設定檔原子寫入防損毀、非阻塞 FFmpeg 母帶匯出，並內建啟動靜默更新提示卡片。
- **多引擎聲線庫與常用快捷槽**：統一 4 欄位多語音色卡、80ms 即時 `24+ Langs` 懸停清單、每引擎最多 **8 組常用快捷**，以及每張卡片自帶 **`Apply ▾`** 選單直接套用到指定軌道或新建軌道。
- **雙文本分離架構（字幕 vs. 配音）＋ 費用預估**：`display_text` 專供 `.srt` 字幕、`tts_text` 專供發音與導演語氣微調；支援逐句生成／重抽（Take 歷史）與一鍵批次生成。

### ✨ 內建 Google Lyria AI 音樂生成器與本機配樂庫
- 共用同一把 `GEMINI_API_KEY`，透過 **Lyria 3 Clip**（30 秒 · \$0.04）或 **Lyria 3.5**（完整曲目 · \$0.08）直接生成 **44.1 kHz 立體聲專屬 BGM、片頭與氛圍襯樂**。
- **自訂目標秒數（3–240 秒）**：自由輸入需求長度，較短片段自動以 FFmpeg 平滑淡出裁切。
- **持久化本機 AI 曲庫**：生成曲目自動本機存檔，支援單聲道即時**試聽／停止**、**一鍵插入時間軸**、**★ 喜愛收藏**、**原地重新命名**與刪除，BGM／音效軌更附帶一鍵 **`✨ AI 生成`** 捷徑。

### 🎚️ 專業 DAW 多軌時間軸、智慧剪輯與母帶匯出
- **✨ 智慧剪輯套件**：
  - **單片段自動去句首尾空白**：精準裁切每個獨立語音片段自身的句首句尾空白，絕不破壞片段之間自然的對話間隔。
  - **一鍵智慧壓低 BGM（Auto-Ducking）**：自動偵測人聲段落，平滑壓低背景音樂音量。
  - **自動交錯重排與連動推移（Ripple Edit）**：依自訂間隔一鍵重新排列多說話者對話軌。
- **2D 視覺音量包絡與淡入淡出控點**：左右拖拉控點調整淡入／淡出斜坡、上下拖拉控點或水平音量線即可即時微調 0%–150% 音量並顯示浮動數值 HUD。
- **原音高變速（`0.5x–2.0x`）**：單一片段或整條軌道皆可加速／減速而不變調。
- **彈性工作區與母帶輸出（`Cmd+E`）**：無邊框拖拉調整面板大小、軌道上下拖拉排序、自動切換雙分頁檢視器、**60–120fps GPU 播放頭**、**100 步復原／重做**、分割（`Cmd+B`），以及一鍵 **-16 LUFS** 廣播級 MP3／WAV 匯出（附精準 `.srt` 字幕與選用分軌 Stems）。

### 🎵 超大免金鑰免費音效與影片配樂庫
- **★ 常用喜愛分頁**：把任何來源（含 AI 配樂）的最愛音效永久收藏。
- **64 組內建免版稅廣播音效與配樂**：片頭、轉場、綜藝音效與 Lo-Fi／爵士／科技 BGM，100% 離線 CC0。
- **🇯🇵 日本 効果音ラボ（SoundEffect-Lab）**：6 大分類 200+ 款商用免費日系精品音效 —— **免 API Key**。
- **🎬 Envato Mixkit 影片配樂與音效**：專業剪輯配樂與轉場音效 —— **免 API Key**。
- **🎧 Unminus 精選免費配樂**：免標註來源的高質感免版稅 BGM —— **免 API Key**。
- **🌐 Openverse（WordPress 官方音訊 API）**：數千款 CC0／公有領域配樂與音效 —— **免 API Key**。
- **Freesound CC0**：支援選填免費 API Key 擴充。

### 🤖 內建 52 項即時 MCP 工具，100% AI 可操作
- 內建原生 Rust **`heliovox-mcp`** 執行檔，直接封裝於 `HelioVox.app` 內（`Contents/MacOS/heliovox-mcp`）。
- **52 項全功能 MCP 工具 ＋ 2 項資源 ＋ 2 組提示詞範本**：專案、軌道、片段、聲線、免費音效搜尋、**Lyria AI 配樂生成**、**自動去句首尾空白**、**智慧壓低 BGM**、**即時播放控制**與匯出皆可由 **Claude Desktop、Antigravity、Cursor、Windsurf 或 Codex** 即時驅動同步。
- **✦ Live AI Co-Pilot 即時光暈追蹤**：每當外部 AI 透過 MCP 操作時間軸時，視窗頂部會滑出毛玻璃 `✦ AI Co-Pilot` 提示，同時被編輯的片段或台詞卡片會閃過 1.4 秒金色流光邊框。
- 內建 **MCP 連線中心**（`Cmd+,`）：一鍵開關伺服器、設定選用 Bearer Token、並一鍵複製設定 JSON 或通用 AI 連接提示語。

### 🌍 原生 7 國語系介面
支援 **English（預設）**、**繁體中文**、**简体中文**、**日本語**、**한국어**、**Español**、**Français** 無縫切換。

---

## 快速開始（macOS／Windows）

**Windows：** 從 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下載並執行 **`HelioVox_1.8.0_x64-setup.exe`**，內含 FFmpeg。首次啟動若出現 Windows SmartScreen 警告，請點選 **「更多資訊」→「仍要執行」**。

**macOS:**

1. 前往 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下載 **`HelioVox_1.8.0_universal.dmg`**（或 **`HelioVox-1.8.0-macOS-universal.zip`**）。
2. 將 **HelioVox.app** 拖進 `/Applications` 並開啟。
3. 打開 **偏好設定（`Cmd+,`）→ AI 引擎與金鑰** 填入 `GEMINI_API_KEY`（若已透過 `gemini-api` CLI 存入 macOS 鑰匙圈將自動偵測）。
4. 選用：到 **偏好設定 → MCP 與 AI 代理** 一鍵複製 `mcp_config.json` 貼入 Claude／Cursor／Antigravity！

---

## 從原始碼建置

```bash
git clone https://github.com/joyce5438/HelioVox.git
cd HelioVox
npm install
cargo build --release --manifest-path src-tauri/Cargo.toml --bin heliovox-mcp
npx tauri build --bundles app,dmg
```

---

## 授權條款 — 禁止商用（Non-Commercial Only）

本專案採用 **HelioVox Non-Commercial Source-Available License (NC-1.0)**：
- ✅ 免費供**個人、教育與非商業研究**使用。
- ❌ 未經作者事前書面許可，**嚴禁商業使用、轉售、付費 SaaS 託管或商業再散布**。完整條款請參閱 [LICENSE](../LICENSE)。

---

<div align="center">

### 作者

Created with ☀️ by **Austin**  
追蹤 X（Twitter）：[**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
