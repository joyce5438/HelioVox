<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### ネイティブ macOS マルチトラック AI 音声・BGM・ポッドキャスト制作スタジオ
**7.6 MB DMG · 14 MB ネイティブ Rust/Tauri アプリ（Electron 不要）· Gemini 3.8 TTS & Lyria AI 音楽 · 50 ツール MCP**

[![Version](https://img.shields.io/badge/release-v1.5.2-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20Voices%20%C2%B7%20AI%20BGM-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-50%20Live%20Tools-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## HelioVox とは？

スタジオ品質の AI ポッドキャスト・ナレーション・動画吹き替えを、散らかった API スクリプトや WAV フォルダに悩まされずに制作できます。

**HelioVox** は **Rust + Tauri v2** 製の超軽量ネイティブ macOS マルチトラック音声制作スタジオです。**Google Gemini 3.8 Flash TTS**、**Google Lyria AI 音楽生成**、**Model Context Protocol（MCP）** を統合し、美しい **Apple Liquid Glass** UI 上で Claude・Antigravity・Cursor・Codex とリアルタイムに共同制作できます。

---

## 主な機能

### 🌐 ワンクリック多言語台本翻訳 ＋ 多言語ボイスクローン（1つの台本を 24+ 言語で発声）
- **1つの台本 → 24+ 言語に即変換**：編集画面やプロジェクトハブの **`🌐 多言語化`** から、既存の `GEMINI_API_KEY` を使って **Gemini 3.8 Flash** で台本全体を 24 以上の言語へ一括翻訳。
- **同じクローンボイスのまま多言語吹き替え**：元プロジェクトを上書きせず新規複製し、話者ボイス（**クローンボイス含む**）・BGM／効果音トラック・`<chuckle>` などの感情タグをすべて維持。ワンクリックで全セリフの音声生成と `.srt` 字幕出力まで完結します。

### 🎙️ Gemini 3.8 Flash TTS スタジオ（30 ボイス · 24+ 言語）
- **公式 30 種の多言語ボイス**：全ボイスが 24+ 言語をネイティブ発声。言語自動判定で意図しない誤翻訳を防止。
- **クラウド・ボイスクローン**：20〜25 秒の音声サンプル＋5 秒の同意録音で専用ボイスを作成可能。
- **デュアルテキスト設計（字幕 vs. 読み上げ）**：`.srt` 用の `display_text` と、25 種の公式感情タグ（`<chuckle>`, `<laugh>`, `<short pause>`, `<sigh>` など）対応の `tts_text` を分離管理。
- **1行ごとの生成／一括生成 ＋ コスト事前見積**：単発生成・リロール（Take 履歴管理）と未生成／全件一括生成の両方に対応し、実行前にリアルタイムで費用を表示します。

### ✨ Google Lyria AI 音楽生成＆ローカルライブラリ
- 同じ `GEMINI_API_KEY` で **Lyria 3 Clip**（30秒・\$0.04）／**Lyria 3.5**（フル尺・\$0.08）の 44.1 kHz ステレオ BGM を生成。3〜240 秒の任意尺指定、ローカル保存、試聴／お気に入り／リネーム対応。

### 🎚️ プロ仕様 DAW タイムライン・スマート編集＆マスタリング
- **✨ スマート編集スイート**：クリップ単位の**前後無音自動トリミング**（クリップ間の自然な間は保持）、**ワンクリック BGM 自動ダッキング**、カスタム間隔での自動再配置＆リップル編集。
- **2D 音量エンベロープ＆フェード操作**、**原音ピッチ維持の速度調整（`0.5x–2.0x`）**、**60–120fps GPU 再生ヘッド**、**100 段階 Undo/Redo**、**-16 LUFS** マスタリング MP3/WAV＋`.srt`＋ステム書き出し。

### 🎵 API キー不要の無料効果音・BGM ライブラリ
- **内蔵 64 種 CC0**、**🇯🇵 効果音ラボ（200+）**、**🎬 Envato Mixkit**、**🎧 Unminus**、**🌐 Openverse CC0** をすべて API キー不要で利用可能（お気に入り登録対応）。

### 🤖 50 個のリアルタイム MCP ツール＆ライブ AI Co-Pilot
- `HelioVox.app` にネイティブ Rust 製 **`heliovox-mcp`** を同梱。Claude・Antigravity・Cursor・Codex から 50 ツールをリアルタイム操作可能。
- **✦ Live AI Co-Pilot プレゼンス**：AI が MCP で編集すると画面上部に Liquid Glass 通知が表示され、編集対象のクリップ／セリフが 1.4 秒間ゴールドに光ります。

---

## クイックスタート（macOS）

1. [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) から **`HelioVox_1.5.2_universal.dmg`**（または **`HelioVox-1.5.2-macOS-universal.zip`**）をダウンロード。
2. **HelioVox.app** を `/Applications` にドラッグして起動。
3. **環境設定（`Cmd+,`）→ AI エンジン＆キー** で `GEMINI_API_KEY` を設定。

---

## ライセンス — 非商用限定（Non-Commercial Only）

**HelioVox Non-Commercial Source-Available License (NC-1.0)** により、個人・教育・非商用研究目的で無料利用できます。商用利用・再販売・有料ホスティングは禁止です（[LICENSE](../LICENSE)）。

<div align="center">

Created with ☀️ by **Austin** · X: [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
