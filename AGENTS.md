# HelioVox — AI Agent Operating Guide (`AGENTS.md`)

**HelioVox** (`v1.6.0`) is a native macOS multi-track AI voice, music & Podcast broadcast studio (`原生 macOS 多軌 AI 語音、配樂與 Podcast 廣播製作工作室`) with **100% live-synced 52-tool MCP operability**.

Whenever an AI agent (Antigravity, Claude Desktop, Claude Code, Cursor, Codex, Gemini CLI, etc.) connects to `heliovox-mcp` or opens this repository, follow these rules.

## 1. Core Architectural Concept (Never Confuse These Three Fields)

Every script line in HelioVox separates **three distinct concerns**:
1. **`display_text` (原文字幕 / SRT)**: Clean, properly spelled text used for `.srt` subtitle export. **Never put `<chuckle>`, `[laughs]`, or phonetic replacement hacks here.**
2. **`tts_text` (TTS 發音稿)**: Sent to the line's track TTS engine. May contain phonetic replacements AND **point-in-time inline vocal/emotion tags** (automatically converted between Gemini `<tags>`, Seed/Fish `[brackets]`, or stripped safely for Custom OpenAI-compatible engines without modifying the stored script).
3. **`style` (導演語氣 / Context)**: Turn-level acting direction controlling the **entire line's** mood, pacing, and persona (Gemini Director Style or Seed TTS 3.0 Context).

## 2. Multi-Engine TTS Architecture (Per-Track Coexistence)

Every speaker track carries its own `tts_provider` (`"gemini"` | `"seed"` | `"fish"` | `"elevenlabs"` | `"custom:<engine-id>"`) and engine-specific voice ID (`voice_id`, `seed_voice_id`, `fish_voice_id`, `elevenlabs_voice_id`, `custom_voice_id`), so multiple engines coexist in the same project:
- **Google Gemini 3.8 Flash TTS (`"gemini"`)**: 30 multilingual prebuilt voices (24+ languages) + cloud voice cloning + **25 official `<angle>` inline vocal tags** (`<chuckle>`, `<laugh>`, `<giggle>`, `<snicker>`, `<cheer>`, `<short pause>`, `<long pause>`, `<breath>`, `<heavy breath>`, `<exhales>`, `<sigh>`, `<phew>`, `<yawn>`, `<gasp>`, `<tsk>`, `<pff>`, `<groan>`, `<snort>`, `<argh>`, `<sob>`, `<throat-clearing>`, `<cough>`, `<sneeze>`, `<whispers>`, `<shout>`).
- **ByteDance Seed TTS 3.0 (`"seed"`)**: BytePlus (International) & Volcengine (China) `v3/tts/unidirectional` API, 40 official voices (`uranus_bigtts`, `mars_bigtts`, `moon_bigtts`, `wvae_bigtts`) + custom SpeakerIDs + **82 official `[bracket]` tags** + automatic `X-Api-Resource-Id` routing.
- **Fish Audio S3 Pro (`"fish"`)**: `s3-pro-free` (free Fair-Use API), `s3-pro`, and `drama-3` via `POST /v1/tts`, 68 languages, `[bracket]` natural-language tags, and live search across **50,000+ community voices** (`heliovox_fish_voices_search`).
- **ElevenLabs (`"elevenlabs"`)**: `eleven_v4` / `eleven_v4_turbo` (90+ languages, superior voice consistency), `eleven_v3` (70+ languages, `[bracket]` Audio Tags & 3-mode stability `0.0/0.5/1.0`), `eleven_multilingual_v2`, `eleven_flash_v2_5`, and `eleven_turbo_v2_5` via `POST /v1/text-to-speech/{voice_id}`, 12 curated premade voices + live account clones (`/v1/voices`) + shared Voice Library search (`/v1/shared-voices`), plus **ElevenLabs Music v2** (`POST /v1/music` via `heliovox_ai_music_generate(model="elevenlabs_music_v2")`).
- **Extensible Custom Engines (`"custom:<id>"`)**: User-configured local or cloud engines — **Kokoro-FastAPI**, **MLX-Audio** (e.g. IndexTTS 2.5), **Qwen TTS Flash** (Alibaba Cloud DashScope native `/api/v1/services/aigc/multimodal-generation/generation` with Singapore & Beijing presets), or any OpenAI-compatible `/v1/audio/speech` server. Output is normalized to 24kHz mono PCM16 WAV; built-in tags are stripped safely before synthesis.

## 3. Full 52-Tool MCP Surface (100% UI Feature Parity)

Every button, panel, engine, and preference in HelioVox has a matching MCP tool (all changes live-sync to the macOS UI immediately with a golden `✦ AI Co-Pilot` shimmer):
- **Onboarding**: `heliovox_capabilities`, MCP resources `heliovox://guide/capabilities` & `heliovox://state/project`
- **Projects & Translation**: `heliovox_projects_list`, `heliovox_project_get`, `heliovox_project_new`, `heliovox_project_open`, `heliovox_project_delete`, `heliovox_project_update_meta`, `heliovox_project_translate`
- **Preferences & Engines**: `heliovox_settings_get`, `heliovox_settings_update` (`tts_provider`, `tts_model`, `seed_region`, `seed_resource_id`, `fish_model`, `elevenlabs_model`, `pronunciation_rules`, `custom_engines` with redacted API keys)
- **Voice Studio (All Engines)**: `heliovox_voice_list` (`provider`: `gemini` | `seed` | `fish` | `elevenlabs` | `custom:<id>` | `all`), `heliovox_voice_sync`, `heliovox_voice_create`, `heliovox_voice_audition`, `heliovox_fish_voices_search`
- **Script & Takes**: `heliovox_script_import` (`both` | `tts_only` | `display_only`), `heliovox_line_add`, `heliovox_line_update`, `heliovox_line_delete`, `heliovox_line_reorder`, `heliovox_line_select_take`
- **Tracks**: `heliovox_track_add`, `heliovox_track_update` (`tts_provider`, `voice_id`, `seed_voice_id`, `fish_voice_id`, `elevenlabs_voice_id`, `custom_voice_id`), `heliovox_track_delete`, `heliovox_track_reorder`
- **Timeline, Smart Edit & Playback**: `heliovox_clip_move`, `heliovox_clip_update`, `heliovox_clip_split`, `heliovox_clip_duplicate`, `heliovox_clip_delete`, `heliovox_clip_add_local`, `heliovox_clip_trim_silence`, `heliovox_timeline_restagger`, `heliovox_timeline_auto_duck`, `heliovox_playback_control`
- **TTS & Cost Guard**: `heliovox_tts_estimate`, `heliovox_tts_generate_line`, `heliovox_tts_generate_all`
- **AI Music (Lyria) & Free Sound Library**: `heliovox_ai_music_list`, `heliovox_ai_music_generate`, `heliovox_ai_music_rename`, `heliovox_ai_music_delete`, `heliovox_sounds_builtin`, `heliovox_sounds_browse_jp`, `heliovox_sounds_search_mixkit`, `heliovox_sounds_search_unminus`, `heliovox_sounds_search_openverse`, `heliovox_sounds_search_freesound`, `heliovox_sounds_favorites`, `heliovox_sounds_insert`
- **Master Export & Updates**: `heliovox_export_master` (`mp3` / `m4a` / `wav`, Cover Art + full ID3/MP4 tags, smart WAV-valley-aligned `.srt` with `srt_max_chars` & `srt_strip_trailing_punct`), `heliovox_check_updates`

## 4. Recommended End-to-End Agent Workflow

1. Call `heliovox_capabilities` and `heliovox_project_get` first.
2. Inspect voices across engines with `heliovox_voice_list(provider="all")` (or `heliovox_fish_voices_search`) and assign per-track engines/voices via `heliovox_track_update`.
3. Import or edit lines (`heliovox_script_import` / `heliovox_line_update`), keeping `display_text` clean.
4. **Always call `heliovox_tts_estimate` before batch generation** (`heliovox_tts_generate_all`) so the user knows the estimated USD/TWD cost.
5. Add intro/BGM/SFX via `heliovox_ai_music_generate` or zero-API-key libraries (`heliovox_sounds_builtin`, `heliovox_sounds_browse_jp`, `heliovox_sounds_search_mixkit`, `heliovox_sounds_search_unminus`, `heliovox_sounds_search_openverse`) -> `heliovox_sounds_insert`, then apply `heliovox_timeline_auto_duck` and `heliovox_clip_trim_silence`.
6. Export final `-16 LUFS` master + aligned `.srt` + optional stems via `heliovox_export_master`, or create dubbed editions via `heliovox_project_translate`.

## 5. Authentication & Connection

- Default local bridge: `HELIOVOX_URL=http://127.0.0.1:17920`
- Optional Bearer Token: `HELIOVOX_TOKEN=<token>` (configured in HelioVox → 偏好設定 → MCP 協作與 AI 連接)
