<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### ネイティブ macOS マルチトラック AI 音声・BGM・ポッドキャスト制作スタジオ
**7.6 MB DMG · 14 MB ネイティブ Rust/Tauri アプリ（Electron 不要）· Gemini 3.8 TTS & Lyria AI 音楽 · 43 ツール MCP**

[![Version](https://img.shields.io/badge/release-v1.4.3-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20Voices%20%C2%B7%20AI%20BGM-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-41%20Live%20Tools-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 主な機能

- **🎙️ Gemini 3.8 Flash TTS（30 公式ボイス · 24+ 言語）**：全ボイスが多言語自動判定に対応。クラウド音声クローン、SRT 字幕／発音台本の分離、**25 種の公式音声タグ**（`<chuckle>`、`<short pause>`、`<breath>` 等）、生成前コスト見積もりを搭載。
- **✨ Google Lyria AI BGM 生成 & ローカル音楽ライブラリ**：同じ `GEMINI_API_KEY` で **Lyria 3 Clip**（30秒・$0.04）および **Lyria 3.5**（フル楽曲・$0.08）からオリジナル BGM を生成。**目標秒数指定（3〜240秒、自動フェードアウト調整）**、ローカル保存、再生／停止切替、★ お気に入り、リネーム、削除に対応。
- **🎚️ 本格 DAW 級タイムライン & 2D 音量エンベロープ**：クリップ上で**左右ドラッグ＝フェードイン／アウト、上下ドラッグ＝音量（0%–150%）**を直感操作。**ピッチ維持スピード調整（0.5x–2.0x）**、ボーダーレスなパネル幅調整、**トラック上下ドラッグ並べ替え**、自動切替 2 タブインスペクター、**60–120fps GPU 再生ヘッド**、**-16 LUFS** マスタリング＆`.srt` 字幕一括書き出しに対応。
- **🎵 API キー不要の無料効果音・BGM ライブラリ**：内蔵 64 種、🇯🇵 **効果音ラボ（200+ 商用無料・キー不要）**、🎬 **Envato Mixkit（BGM & 効果音・キー不要）**、Freesound CC0 に対応。
- **🤖 43 ツール内蔵 MCP サーバー（`heliovox-mcp`）**：Claude / Antigravity / Cursor / Codex から Lyria 音楽生成を含む全機能をリアルタイム操作可能。
- **🌍 7 言語ネイティブ UI**：English / 繁體中文 / 简体中文 / 日本語 / 한국어 / Español / Français。

## クイックスタート（macOS）
1. [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) から **`HelioVox_1.4.3_aarch64.dmg`**（または `.zip`）をダウンロードして起動。
2. **環境設定（`Cmd+,`）→ AI エンジンとキー** に `GEMINI_API_KEY` を入力するだけですぐに使えます。

---

## ライセンス — 商用利用禁止（Non-Commercial Only）
**HelioVox Non-Commercial Source-Available License (NC-1.0)**：個人・教育・非営利目的のみ無料。商用利用・再販は厳禁です（[LICENSE](../LICENSE)）。

<div align="center">

### Author
Created by **Austin** · [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
