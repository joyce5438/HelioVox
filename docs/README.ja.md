<div align="center">

- v1.8.0: Canvas and viewport-culled timeline for 5,000+ clips, virtualized script list, and instant vocal cleanup A/B audition.

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### ネイティブ macOS・Windows マルチトラック AI 音声・BGM・ポッドキャスト制作スタジオ
**14 MB Universal macOS DMG · ネイティブ Rust/Tauri アプリ（Electron 不要）· Gemini 3.8、Seed TTS 3.0、Fish Audio S3、ElevenLabs & Lyria AI 音楽 · 52 ツール MCP**

[![Version](https://img.shields.io/badge/release-v1.8.0-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-14%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20%2B%20Seed%203.0%20%2B%20Fish%20S3-70%20Voices%20%C2%B7%20Lyria%20BGM-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20Live%20Tools-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## HelioVox とは？

スタジオ品質の AI ポッドキャスト・ナレーション・動画吹き替えを、散らかった API スクリプトや WAV フォルダに悩まされずに制作できます。

**HelioVox** は **Rust + Tauri v2** 製の超軽量ネイティブ macOS・Windows マルチトラック音声制作スタジオです。**Google Gemini 3.8 Flash TTS**、**ByteDance Seed TTS 3.0**、**Fish Audio S3 Pro**、**ElevenLabs**、**Google Lyria AI 音楽生成**、**Model Context Protocol（MCP）** を統合し、美しい **Apple Liquid Glass** UI 上で Claude・Antigravity・Cursor・Codex とリアルタイムに共同制作できます。

---

## 主な機能

- 音声生成の **ElevenLabs v4** と音楽生成の **ElevenLabs Music v2**。
- **言語間発音チェッカー**：台湾・中国大陸の用語差 28,729 件の内蔵辞書、年号検出、個人ルールに対応。TTS テキストのみを編集し、字幕は変更しません。
- **M4A 書き出し**、カバーアートと完全な ID3／MP4 メタデータに対応。WAV に合わせたスマート SRT 分割はコンパクト／標準モードと末尾句読点の削除に対応。
- **ネイティブ macOS Universal／Windows x64**：Windows には FFmpeg を同梱し、コンソールウィンドウは表示されません。

### 🌐 ワンクリック多言語台本翻訳 ＋ 多言語ボイスクローン（1つの台本を 24+ 言語で発声）
- **1つの台本 → 24+ 言語に即変換**：編集画面やプロジェクトハブの **`🌐 多言語化`** から、既存の `GEMINI_API_KEY` を使って **Gemini 3.8 Flash** で台本全体を 24 以上の言語へ一括翻訳。
- **同じクローンボイスのまま多言語吹き替え**：元プロジェクトを上書きせず新規複製し、話者ボイス（**クローンボイス含む**）・BGM／効果音トラック・`<chuckle>` などの感情タグをすべて維持。ワンクリックで全セリフの音声生成と `.srt` 字幕出力まで完結します。

### 🎙️ 4大主力 TTS スタジオ：Gemini 3.8 ＋ Seed TTS 3.0 ＋ Fish Audio S3 ＋ ElevenLabs
- **トラックごとの4エンジン共存**：同じプロジェクト内で **Google Gemini 3.8 Flash TTS**、**ByteDance Seed TTS 3.0**、**Fish Audio S3 Pro**、**ElevenLabs** を話者トラック別に同時混在可能（`[Gemini]` / `[Seed]` / `[Fish]` / `[EL]` 表記＆インスペクター自動追従）。
- **Google Gemini 3.8 Flash TTS（30 ボイス · 24+ 言語）**：公式 30 種の多言語ボイス、クラウド・ボイスクローン、25 種の公式感情タグ（`<chuckle>`, `<laugh>`, `<short pause>`, `<sigh>` など）。
- **ByteDance Seed TTS 3.0（公式 40 ボイス · BytePlus & Volcengine）**：公式 `v3/tts/unidirectional` API、40 種の公式ボイス＋カスタム `SpeakerID`、**82 種の公式 `[bracket]` 感情タグ**、および Gemini `<tag>` ↔ Seed `[tag]` 双方向自動変換に対応。
- **Fish Audio S3 Pro（`s3-pro-free` 無料 API / `s3-pro` / `drama-3`）**：68 言語対応 S3 Pro エンジン、数万のコミュニティボイス検索・人気ランキング・ページネーション対応の 7 カテゴリ Voice Studio、および自動タグ変換を搭載。
- **ElevenLabs（`eleven_v3` / `eleven_multilingual_v2` / `eleven_flash_v2_5` / `eleven_turbo_v2_5`）**：公式プリセット **12 ボイス**、マイボイス／クローン同期（`/v1/voices`）、共有ボイスライブラリ検索（`/v1/shared-voices`）、**Eleven v3 `[bracket]` 感情タグ**、およびモデル別 Voice Settings（v3 3段階安定度 / v2 連続スライダー）を搭載。
- **拡張可能なローカル／クラウドエンジン（`＋ エンジン追加`）**：**Kokoro-FastAPI**、**MLX-Audio（IndexTTS 2.5 対応）**、**Qwen TTS Flash（Alibaba Cloud DashScope ネイティブ・シンガポール／北京切替）**、および汎用 OpenAI 互換 `/v1/audio/speech` サーバーを追加可能。
- **ボイススタジオ＆クイックスロット**：4 項目カード、`24+ Langs` 即時ホバー表示、各エンジン最大 8 個のクイックスロット、各カードからの **`Apply ▾`** トラック直接適用・新規トラック作成に対応。デュアルテキスト設計（`display_text` vs `tts_text`）＋1行生成／一括生成＆コスト事前見積付き。

### ✨ Google Lyria AI 音楽生成＆ローカルライブラリ
- 同じ `GEMINI_API_KEY` で **Lyria 3 Clip**（30秒・\$0.04）／**Lyria 3.5**（フル尺・\$0.08）の 44.1 kHz ステレオ BGM を生成。3〜240 秒の任意尺指定、ローカル保存、試聴／お気に入り／リネーム対応。

### 🎚️ プロ仕様 DAW タイムライン・スマート編集＆マスタリング
- **✨ スマート編集スイート**：クリップ単位の**前後無音自動トリミング**（クリップ間の自然な間は保持）、**ワンクリック BGM 自動ダッキング**、カスタム間隔での自動再配置＆リップル編集。
- **2D 音量エンベロープ＆フェード操作**、**原音ピッチ維持の速度調整（`0.5x–2.0x`）**、**60–120fps GPU 再生ヘッド**、**100 段階 Undo/Redo**、**-16 LUFS** マスタリング MP3/WAV＋`.srt`＋ステム書き出し。

### 🎵 API キー不要の無料効果音・BGM ライブラリ
- **内蔵 64 種 CC0**、**🇯🇵 効果音ラボ（200+）**、**🎬 Envato Mixkit**、**🎧 Unminus**、**🌐 Openverse CC0** をすべて API キー不要で利用可能（お気に入り登録対応）。

### 🤖 52 個のリアルタイム MCP ツール＆ライブ AI Co-Pilot
- `HelioVox.app` にネイティブ Rust 製 **`heliovox-mcp`** を同梱。Claude・Antigravity・Cursor・Codex から 52 ツールをリアルタイム操作可能。
- **✦ Live AI Co-Pilot プレゼンス**：AI が MCP で編集すると画面上部に Liquid Glass 通知が表示され、編集対象のクリップ／セリフが 1.4 秒間ゴールドに光ります。

---

## クイックスタート（macOS／Windows）

**Windows：** [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) から **`HelioVox_1.8.0_x64-setup.exe`** をダウンロードして実行します。FFmpeg は同梱されています。初回起動時に Windows SmartScreen の警告が表示された場合は、**「詳細情報」→「実行」**を選択してください。

**macOS:**

1. [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) から **`HelioVox_1.8.0_universal.dmg`**（または **`HelioVox-1.8.0-macOS-universal.zip`**）をダウンロード。
2. **HelioVox.app** を `/Applications` にドラッグして起動。
3. **環境設定（`Cmd+,`）→ AI エンジン＆キー** で `GEMINI_API_KEY` を設定。

---

## ライセンス — 非商用限定（Non-Commercial Only）

**HelioVox Non-Commercial Source-Available License (NC-1.0)** により、個人・教育・非商用研究目的で無料利用できます。商用利用・再販売・有料ホスティングは禁止です（[LICENSE](../LICENSE)）。

<div align="center">

Created with ☀️ by **Austin** · X: [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
