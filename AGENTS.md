# HelioVox — AI Agent Operating Guide (`AGENTS.md`)

**HelioVox** is a native macOS multi-track AI voice & Podcast broadcast studio (`原生 macOS 多軌 AI 語音與 Podcast 廣播製作工作室`) with 100% live-synced MCP operability.

Whenever an AI agent (Antigravity, Claude Desktop, Claude Code, Cursor, Codex, Gemini CLI, etc.) connects to `heliovox-mcp` or opens this repository, follow these rules.

## 1. Core Architectural Concept (Never Confuse These Three Fields)

Every script line in HelioVox separates **three distinct concerns**:
1. **`display_text` (原文字幕 / SRT)**: Clean, properly spelled text used for `.srt` subtitle export. **Never put `<chuckle>` or phonetic replacement hacks here.**
2. **`tts_text` (TTS 發音稿)**: Sent to Google Gemini 3.8 Flash TTS. May contain phonetic replacements AND **official point-in-time inline vocal tags** (inserted at the exact word where the sound happens).
3. **`style` (導演語氣)**: Turn-level acting direction controlling the **entire line's** mood, pacing, and persona (e.g., `"溫暖微笑、輕鬆自然的 Podcast 主持人"`).

## 2. All 25 Official Gemini 3.8 Flash TTS Inline Vocal Tags

- **Laughter**: `<chuckle>`, `<laugh>`, `<giggle>`, `<snicker>`, `<cheer>`
- **Pauses & Breath**: `<short pause>`, `<long pause>`, `<breath>`, `<heavy breath>`, `<exhales>`, `<sigh>`, `<phew>`, `<yawn>`
- **Emotional Reactions**: `<gasp>`, `<tsk>`, `<pff>`, `<groan>`, `<grunt>`, `<cry>`
- **Throat & Volume**: `<cough>`, `<throat clearing>`, `<sniff>`, `<sneeze>`, `<whisper>`, `<shout>`

## 3. Full 36-Tool MCP Surface (100% UI Feature Parity)

Every button, panel, and preference in HelioVox has a matching MCP tool (all changes live-sync to the macOS UI immediately):
- **Onboarding**: `heliovox_capabilities`, MCP resources `heliovox://guide/capabilities` & `heliovox://state/project`
- **Projects**: `heliovox_projects_list`, `heliovox_project_get`, `heliovox_project_new`, `heliovox_project_open`, `heliovox_project_delete`, `heliovox_project_update_meta`
- **Preferences**: `heliovox_settings_get`, `heliovox_settings_update`
- **Voice Studio (30 Official + Replicated)**: `heliovox_voice_list`, `heliovox_voice_sync`, `heliovox_voice_create`, `heliovox_voice_audition`
- **Script & Takes**: `heliovox_script_import` (`both` | `tts_only` | `display_only`), `heliovox_line_add`, `heliovox_line_update`, `heliovox_line_delete`, `heliovox_line_select_take`
- **Tracks**: `heliovox_track_add`, `heliovox_track_update`, `heliovox_track_delete`
- **Timeline Editing**: `heliovox_clip_move`, `heliovox_clip_update`, `heliovox_clip_split`, `heliovox_clip_delete`, `heliovox_clip_add_local`, `heliovox_timeline_restagger`
- **TTS & Cost Guard**: `heliovox_tts_estimate`, `heliovox_tts_generate_line`, `heliovox_tts_generate_all`
- **Sound & BGM Library**: `heliovox_sounds_builtin`, `heliovox_sounds_search_archive` (**zero API key!**), `heliovox_sounds_search_freesound`, `heliovox_sounds_insert`
- **Master Export & Updates**: `heliovox_export_master`, `heliovox_check_updates`

## 4. Recommended End-to-End Agent Workflow

1. Call `heliovox_capabilities` and `heliovox_project_get` first.
2. Confirm voice assignments via `heliovox_voice_list` + `heliovox_track_update`.
3. Import or edit lines (`heliovox_script_import` / `heliovox_line_update`), keeping `display_text` clean.
4. **Always call `heliovox_tts_estimate` before batch generation** (`heliovox_tts_generate_all`) so the user knows the estimated USD/TWD cost.
5. Add intro/BGM/SFX via `heliovox_sounds_builtin` or `heliovox_sounds_search_archive` -> `heliovox_sounds_insert`, setting BGM gain around `0.25–0.45` with smooth fades.
6. Export final `-16 LUFS` master + aligned `.srt` + optional stems via `heliovox_export_master`.

## 5. Authentication & Connection

- Default local bridge: `HELIOVOX_URL=http://127.0.0.1:17920`
- Optional Bearer Token: `HELIOVOX_TOKEN=<token>` (configured in HelioVox → 偏好設定 → MCP 協作與 AI 連接)
