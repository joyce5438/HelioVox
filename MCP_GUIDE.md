# HelioVox MCP 連接與 AI 協作指南

HelioVox 內建原生 Rust MCP Server（`heliovox-mcp`），支援 **52 項完整功能工具**（涵蓋 **Gemini 3.8 Flash TTS、ByteDance Seed TTS 3.0、Fish Audio S3 Pro＋5 萬社群聲線搜尋、可擴充自訂引擎**、一鍵多語翻譯專案、Google Lyria AI 配樂生成、日本 効果音ラボ／Mixkit 免金鑰音效庫、智慧去句首尾空白、自動壓低 BGM、即時播放控制、多軌剪輯與母帶匯出）、**2 項即時 MCP 資源（Resources）** 與 **2 項內建提示詞範本（Prompts）**，所有 AI 操作都會即時同步顯示在 HelioVox 視窗上。

## 1. 支援的 AI 客戶端設定範例（Antigravity / Claude Desktop / Cursor / Windsurf）

在你的 MCP 設定檔（如 `mcp_config.json` 或 `claude_desktop_config.json`）加入：

```json
{
  "mcpServers": {
    "heliovox": {
      "command": "/Applications/HelioVox.app/Contents/MacOS/heliovox-mcp",
      "env": {
        "HELIOVOX_URL": "http://127.0.0.1:17920",
        "HELIOVOX_TOKEN": ""
      }
    }
  }
}
```

> 若你在 HelioVox「偏好設定 → MCP 協作與 AI 連接」設定了安全金鑰，請將該金鑰填入 `HELIOVOX_TOKEN`。

## 2. 通用 AI 連接提示語（可直接貼給任何 AI 助手）

```text
你現在已連接到我電腦上的原生 macOS Podcast 製作軟體「HelioVox」（透過 heliovox MCP 伺服器，共 52 項工具）。
請先呼叫 `heliovox_capabilities` 與 `heliovox_project_get` 了解軟體規範與目前專案狀態，並可用 `heliovox_voice_list(provider="all")` 或 `heliovox_fish_voices_search` 瀏覽 Gemini / Seed 3.0 / Fish S3 / 自訂引擎聲線。
操作時請務必遵守：
1. 保持每句的 `display_text`（原文字幕）乾淨正確，不要放標籤；
2. 把官方 25 種人聲瞬間動作標籤（如 <chuckle>、<short pause>、<breath>）放進 `tts_text`；
3. 把整句的情緒與語速指示寫在 `style`（導演語氣）；
4. 批次生成語音前，務必先呼叫 `heliovox_tts_estimate` 向我回報預估費用；
5. 需要免費片頭／BGM／音效時，優先使用 `heliovox_sounds_builtin`、免 API Key 的 `heliovox_sounds_browse_jp`（日本 効果音ラボ）與 `heliovox_sounds_search_mixkit`（Envato Mixkit）；需要專屬客製 BGM 時可呼叫 `heliovox_ai_music_generate`（Google Lyria）直接生成並插入時間軸。
```
