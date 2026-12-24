#![recursion_limit = "512"]

use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

fn bridge_base_url() -> String {
    std::env::var("HELIOVOX_URL")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "http://127.0.0.1:17920".to_string())
}

fn bridge_token() -> Option<String> {
    std::env::var("HELIOVOX_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn tool_definitions() -> Value {
    json!([
        // --- Discovery & Capabilities ---
        {
            "name": "heliovox_capabilities",
            "description": "Read HelioVox's self-describing guide: dual-text (SRT vs TTS) architecture, all 25 official Gemini 3.8 Flash TTS inline vocal tags, and recommended end-to-end podcast production workflow. Call this first when onboarding.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        // --- Projects ---
        {
            "name": "heliovox_projects_list",
            "description": "List all saved HelioVox projects in the Project Hub (id, name, project_dir, line_count, clip_count).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "heliovox_project_get",
            "description": "Read the active live HelioVox project (tracks, script lines, timeline clips, takes, gap, ripple_edit).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "heliovox_project_new",
            "description": "Create a new blank HelioVox project and switch the live studio to it.",
            "inputSchema": {
                "type": "object",
                "properties": { "name": { "type": "string", "description": "Project title, e.g. 'EP02 | AI Podcast'" } },
                "required": ["name"]
            }
        },
        {
            "name": "heliovox_project_open",
            "description": "Open an existing HelioVox project by its project_dir (from heliovox_projects_list).",
            "inputSchema": {
                "type": "object",
                "properties": { "project_dir": { "type": "string" } },
                "required": ["project_dir"]
            }
        },
        {
            "name": "heliovox_project_delete",
            "description": "Permanently delete a saved project directory from disk.",
            "inputSchema": {
                "type": "object",
                "properties": { "project_dir": { "type": "string" } },
                "required": ["project_dir"]
            }
        },
        {
            "name": "heliovox_project_update_meta",
            "description": "Update active project metadata: rename project, change default_gap_sec between voice clips, or toggle ripple_edit.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "default_gap_sec": { "type": "number" },
                    "ripple_edit": { "type": "boolean" }
                }
            }
        },
        // --- Settings ---
        {
            "name": "heliovox_settings_get",
            "description": "Read current HelioVox settings (tts_model, default_gap_sec, theme, locale, mcp status, API key presence, update_feed_url).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "heliovox_settings_update",
            "description": "Update HelioVox preferences live (tts_model, default_gap_sec, theme: 'light'|'dark', locale: 'zh-TW'|'en'|'ja', freesound_api_key, update_feed_url).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tts_model": { "type": "string", "enum": ["gemini-3.8-flash-tts", "gemini-3.8-flash-lite-tts"] },
                    "tts_provider": { "type": "string", "description": "gemini, seed, fish, elevenlabs, or custom:<engine-id>" },
                    "seed_region": { "type": "string", "enum": ["byteplus", "volcengine"] },
                    "seed_resource_id": { "type": "string", "description": "e.g. seed-tts-3.0" },
                    "fish_model": { "type": "string", "description": "s3-pro-free, s3-pro, or drama-3" },
                    "elevenlabs_model": { "type": "string", "description": "eleven_v4, eleven_v4_turbo, eleven_v3, eleven_multilingual_v2, eleven_flash_v2_5, or eleven_turbo_v2_5" },
                    "pronunciation_rules": { "type": "array", "items": { "type": "object" }, "description": "Cross-language pronunciation rules [{term, replacement, note}]" },
                    "custom_engines": { "type": "array", "items": { "type": "object" }, "description": "Replace engine definitions. Use settings_get summaries; omitted api_key preserves an existing engine key by ID, explicit empty api_key clears it." },
                    "default_gap_sec": { "type": "number" },
                    "theme": { "type": "string", "enum": ["light", "dark"] },
                    "locale": { "type": "string", "enum": ["en", "zh-TW", "zh-CN", "ja", "ko", "es", "fr"] },
                    "freesound_api_key": { "type": "string" },
                    "update_feed_url": { "type": "string" }
                }
            }
        },
        // --- Voices ---
        {
            "name": "heliovox_voice_list",
            "description": "List available TTS voices. Pass provider='all' to inspect Gemini (30), Seed TTS 3.0 (40), Fish Audio S3, and all configured custom engines, or filter by 'gemini' | 'seed' | 'fish' | 'custom:<id>'.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "provider": { "type": "string", "description": "gemini (default), seed, fish, custom:<engine-id>, or all" }
                }
            }
        },
        {
            "name": "heliovox_fish_voices_search",
            "description": "Search 50,000+ Fish Audio community voices, trending charts, or your own cloned Fish voices via the live Fish Audio catalog API.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Optional search keyword (e.g. narrator, anime, warm)" },
                    "language": { "type": "string", "description": "Optional language filter (zh, en, ja, ko, es, fr)" },
                    "tag": { "type": "string", "description": "Optional tag filter (female, male, narration, anime, character, asmr)" },
                    "self_only": { "type": "boolean", "description": "Set true to list only your own cloned Fish Audio voices" },
                    "page_number": { "type": "integer" },
                    "page_size": { "type": "integer" },
                    "sort_by": { "type": "string", "enum": ["task_count", "created_at"] }
                }
            }
        },
        {
            "name": "heliovox_voice_sync",
            "description": "Sync replicated custom voices from the user's Google Gemini account into HelioVox.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "heliovox_voice_create",
            "description": "Create a new Google replicated voice from a 20-25s speaker sample audio and 5s consent recording.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "display_name": { "type": "string" },
                    "language_code": { "type": "string", "description": "e.g. en-US or zh-CN" },
                    "source_audio_path": { "type": "string" },
                    "consent_audio_path": { "type": "string" }
                },
                "required": ["display_name", "source_audio_path", "consent_audio_path"]
            }
        },
        {
            "name": "heliovox_voice_audition",
            "description": "Synthesize a short audition WAV clip for any voice_id with sample_text and return the generated file path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "voice_id": { "type": "string" },
                    "sample_text": { "type": "string" },
                    "provider": { "type": "string", "description": "gemini, seed, fish, or custom:<engine-id>" }
                },
                "required": ["voice_id", "sample_text"]
            }
        },
        // --- Script & Lines ---
        {
            "name": "heliovox_script_import",
            "description": "Import a script ('Speaker: text') into HelioVox. Automatically splits by speaker and creates missing speaker tracks. mode='both' fills both SRT display_text and tts_text; mode='tts_only' updates only tts_text while preserving SRT; mode='display_only' updates only SRT display_text.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "raw_text": { "type": "string" },
                    "mode": { "type": "string", "enum": ["both", "tts_only", "display_only"] }
                },
                "required": ["raw_text"]
            }
        },
        {
            "name": "heliovox_line_add",
            "description": "Append a single new script line to the active project.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "speaker_name": { "type": "string" },
                    "scene": { "type": "string" },
                    "display_text": { "type": "string" },
                    "tts_text": { "type": "string" },
                    "style": { "type": "string" }
                },
                "required": ["display_text"]
            }
        },
        {
            "name": "heliovox_line_update",
            "description": "Update a script line's speaker/track, scene, display_text (SRT subtitle), tts_text (pronunciation + official Gemini inline tags like <chuckle>, <short pause>), or style (turn-level director mood).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "line_id": { "type": "string" },
                    "track_id": { "type": "string" },
                    "speaker_name": { "type": "string" },
                    "scene": { "type": "string" },
                    "display_text": { "type": "string" },
                    "tts_text": { "type": "string" },
                    "style": { "type": "string" }
                },
                "required": ["line_id"]
            }
        },
        {
            "name": "heliovox_line_delete",
            "description": "Delete a script line and its linked timeline clip.",
            "inputSchema": {
                "type": "object",
                "properties": { "line_id": { "type": "string" } },
                "required": ["line_id"]
            }
        },
        {
            "name": "heliovox_line_select_take",
            "description": "Switch which generated Take is active on the timeline for a given script line.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "line_id": { "type": "string" },
                    "take_id": { "type": "string" }
                },
                "required": ["line_id", "take_id"]
            }
        },
        // --- Tracks ---
        {
            "name": "heliovox_track_add",
            "description": "Add a new track (speaker, bgm, or sfx) to HelioVox's multi-track timeline.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "kind": { "type": "string", "enum": ["speaker", "bgm", "sfx"] },
                    "voice_id": { "type": "string", "description": "Gemini voice ID" },
                    "seed_voice_id": { "type": "string", "description": "ByteDance Seed TTS 3.0 speaker ID" },
                    "fish_voice_id": { "type": "string", "description": "Fish Audio S3 reference_id (or 'default')" },
                    "elevenlabs_voice_id": { "type": "string", "description": "ElevenLabs voice_id (e.g. EXAVITQu4vr4xnSDxMaL)" },
                    "tts_provider": { "type": "string", "description": "gemini, seed, fish, or custom:<engine-id>" },
                    "custom_voice_id": { "type": "string" },
                    "color": { "type": "string" }
                },
                "required": ["name", "kind"]
            }
        },
        {
            "name": "heliovox_track_update",
            "description": "Update a track's name, assigned voice_id, color, volume (0.0-2.0), muted, or solo state.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "name": { "type": "string" },
                    "voice_id": { "type": "string", "description": "Gemini voice ID" },
                    "seed_voice_id": { "type": "string", "description": "ByteDance Seed TTS 3.0 speaker ID" },
                    "fish_voice_id": { "type": "string", "description": "Fish Audio S3 reference_id (or 'default')" },
                    "elevenlabs_voice_id": { "type": "string", "description": "ElevenLabs voice_id (e.g. EXAVITQu4vr4xnSDxMaL)" },
                    "tts_provider": { "type": "string", "description": "gemini, seed, fish, or custom:<engine-id>" },
                    "custom_voice_id": { "type": "string" },
                    "color": { "type": "string" },
                    "volume": { "type": "number" },
                    "speed": { "type": "number", "description": "Whole-track pitch-preserved playback speed (0.5 to 2.0, default 1.0)" },
                    "muted": { "type": "boolean" },
                    "solo": { "type": "boolean" }
                },
                "required": ["track_id"]
            }
        },
        {
            "name": "heliovox_track_delete",
            "description": "Delete a track and all clips on that track.",
            "inputSchema": {
                "type": "object",
                "properties": { "track_id": { "type": "string" } },
                "required": ["track_id"]
            }
        },
        // --- Timeline Clips ---
        {
            "name": "heliovox_clip_move",
            "description": "Move a timeline clip to a new start_sec, optionally rippling subsequent voice clips.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clip_id": { "type": "string" },
                    "start_sec": { "type": "number" },
                    "ripple": { "type": "boolean" }
                },
                "required": ["clip_id", "start_sec"]
            }
        },
        {
            "name": "heliovox_clip_update",
            "description": "Adjust clip trim_start_sec, trim_end_sec, gain (0.0-2.0), fade_in_sec, fade_out_sec, or label.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clip_id": { "type": "string" },
                    "label": { "type": "string" },
                    "trim_start_sec": { "type": "number" },
                    "trim_end_sec": { "type": "number" },
                    "gain": { "type": "number" },
                    "speed": { "type": "number", "description": "Single-clip pitch-preserved playback speed (0.5 to 2.0, default 1.0)" },
                    "fade_in_sec": { "type": "number" },
                    "fade_out_sec": { "type": "number" }
                },
                "required": ["clip_id"]
            }
        },
        {
            "name": "heliovox_clip_split",
            "description": "Split a timeline clip into two clips at split_at_sec (same as Cmd+B in the UI).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clip_id": { "type": "string" },
                    "split_at_sec": { "type": "number" }
                },
                "required": ["clip_id", "split_at_sec"]
            }
        },
        {
            "name": "heliovox_clip_delete",
            "description": "Remove a clip from the timeline.",
            "inputSchema": {
                "type": "object",
                "properties": { "clip_id": { "type": "string" } },
                "required": ["clip_id"]
            }
        },
        {
            "name": "heliovox_clip_add_local",
            "description": "Place any local audio file (WAV/MP3/M4A) onto a specified track at start_sec.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_id": { "type": "string" },
                    "file_path": { "type": "string" },
                    "start_sec": { "type": "number" }
                },
                "required": ["track_id", "file_path"]
            }
        },
        {
            "name": "heliovox_timeline_restagger",
            "description": "Auto-stagger all voice clips sequentially across speaker tracks with gap_sec spacing.",
            "inputSchema": {
                "type": "object",
                "properties": { "gap_sec": { "type": "number" } }
            }
        },
        // --- TTS Generation & Cost ---
        {
            "name": "heliovox_tts_estimate",
            "description": "Estimate Gemini 3.8 Flash TTS duration and API cost (USD/TWD) before generating audio.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "line_ids": { "type": "array", "items": { "type": "string" } }
                }
            }
        },
        {
            "name": "heliovox_tts_generate_line",
            "description": "Generate (or re-roll a new Take) for a specific script line using Gemini 3.8 Flash TTS and auto-stagger it on the timeline.",
            "inputSchema": {
                "type": "object",
                "properties": { "line_id": { "type": "string" } },
                "required": ["line_id"]
            }
        },
        {
            "name": "heliovox_tts_generate_all",
            "description": "Batch-generate TTS audio for all missing lines (only_missing=true, default) or regenerate all lines (only_missing=false).",
            "inputSchema": {
                "type": "object",
                "properties": { "only_missing": { "type": "boolean" } }
            }
        },
        // --- Sound & BGM Library ---
        {
            "name": "heliovox_sounds_builtin",
            "description": "List HelioVox's built-in royalty-free broadcast intros, transitions, outros, and lo-fi beds.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "heliovox_sounds_browse_jp",
            "description": "Browse Japan's free commercial-use SFX library (効果音ラボ soundeffect-lab.info) with ZERO API key. Categories: anime, button, life, environment, battle, voice.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "category": { "type": "string", "enum": ["anime", "button", "life", "environment", "battle", "voice"] },
                    "query": { "type": "string" }
                }
            }
        },
        {
            "name": "heliovox_sounds_search_mixkit",
            "description": "Search Envato Mixkit free commercial-use stock music (kind='music') or video-editing SFX (kind='sfx') with ZERO API key.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["music", "sfx"] },
                    "query": { "type": "string" }
                },
                "required": ["kind"]
            }
        },
        {
            "name": "heliovox_sounds_search_unminus",
            "description": "Browse or search Unminus curated high-quality free BGM tracks (zero API key, no attribution required).",
            "inputSchema": {
                "type": "object",
                "properties": { "query": { "type": "string", "description": "Optional mood/genre keyword (leave empty for curated list)" } }
            }
        },
        {
            "name": "heliovox_sounds_search_openverse",
            "description": "Search the official Openverse Audio API (WordPress — CC0 / Public Domain audio, zero API key).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "English search keyword, e.g. piano, rain, whoosh, jazz" },
                    "category": { "type": "string", "enum": ["all", "music", "sfx"] }
                },
                "required": ["query"]
            }
        },
        {
            "name": "heliovox_sounds_search_freesound",
            "description": "Search Freesound CC0 sounds (requires Freesound API Key configured in HelioVox Preferences).",
            "inputSchema": {
                "type": "object",
                "properties": { "query": { "type": "string" } },
                "required": ["query"]
            }
        },
        {
            "name": "heliovox_sounds_insert",
            "description": "Download (if online) and insert a SoundAsset (from builtin/jp/mixkit/freesound/ai_music) onto track_id at start_sec.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "asset": { "type": "object" },
                    "track_id": { "type": "string" },
                    "start_sec": { "type": "number" }
                },
                "required": ["asset", "track_id", "start_sec"]
            }
        },
        // --- AI Generated Music (Google Lyria) ---
        {
            "name": "heliovox_ai_music_list",
            "description": "List all locally saved AI-generated BGM tracks created with Google Lyria in HelioVox.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "heliovox_ai_music_generate",
            "description": "Generate custom BGM music using Google Lyria (lyria-3-clip-preview for 30s clips, lyria-3.5 for full-length songs, or lyria-4 for 48kHz up-to-5min tracks) or ElevenLabs Music v2. Saves locally and optionally inserts directly onto track_id at start_sec.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string", "description": "Style/mood/BPM description, e.g. 'Lo-Fi cafe piano 90 BPM warm chill'" },
                    "model": { "type": "string", "enum": ["lyria-3-clip-preview", "lyria-3.5", "lyria-4", "elevenlabs_music_v2"] },
                    "title": { "type": "string", "description": "Optional custom display name for the saved track" },
                    "instrumental": { "type": "boolean", "description": "Default true (no vocals)" },
                    "duration_sec": { "type": "number", "description": "Optional target duration in seconds (2-300); trims cleanly with fade-out if shorter than generated audio" },
                    "track_id": { "type": "string", "description": "Optional timeline track ID to immediately insert the generated music onto" },
                    "start_sec": { "type": "number", "description": "Start time in seconds when track_id is provided (default 0)" }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "heliovox_ai_music_rename",
            "description": "Rename a locally saved AI-generated music track by its id.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "new_name": { "type": "string" }
                },
                "required": ["id", "new_name"]
            }
        },
        {
            "name": "heliovox_ai_music_delete",
            "description": "Delete a locally saved AI-generated music track (and its local MP3 file) by its id.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string" }
                },
                "required": ["id"]
            }
        },
        // --- Pro DAW Editing, Playback & Favorites (v1.5.0) ---
        {
            "name": "heliovox_timeline_auto_duck",
            "description": "Automatically duck BGM clips during speaker dialogue (splitting BGM smoothly with fade ramps so music dips under voices and rises in intros/outros/pauses).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "duck_gain": { "type": "number", "description": "BGM gain during speech (0.05-1.0, default 0.22)" },
                    "normal_gain": { "type": "number", "description": "BGM gain during non-speech (0.1-1.5, default 0.65)" },
                    "fade_sec": { "type": "number", "description": "Smooth transition ramp in seconds (default 0.35)" },
                    "merge_gap_sec": { "type": "number", "description": "Merge speech gaps shorter than this so BGM stays smoothly ducked (default 0.9)" }
                }
            }
        },
        {
            "name": "heliovox_clip_trim_silence",
            "description": "Trim leading and trailing silence INSIDE individual clip audio files (never modifies inter-clip gaps or clip start_sec). Pass clip_id for one clip, or omit clip_id to trim all speaker clips.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clip_id": { "type": "string", "description": "Optional specific clip ID; omit to trim all speaker clips individually" },
                    "threshold_db": { "type": "number", "description": "Silence threshold in dBFS (default -38)" },
                    "pad_sec": { "type": "number", "description": "Natural breathing pad kept around speech edges (default 0.05s)" }
                }
            }
        },
        {
            "name": "heliovox_playback_control",
            "description": "Control live audio playback and playhead position inside the running HelioVox Studio window.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["play", "pause", "stop", "seek"] },
                    "sec": { "type": "number", "description": "Optional playhead time in seconds to seek to before playing/pausing" }
                },
                "required": ["action"]
            }
        },
        {
            "name": "heliovox_track_reorder",
            "description": "Reorder timeline tracks vertically by supplying full track_ids array or moving track_id to to_index.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "track_ids": { "type": "array", "items": { "type": "string" } },
                    "track_id": { "type": "string" },
                    "to_index": { "type": "integer" }
                }
            }
        },
        {
            "name": "heliovox_line_reorder",
            "description": "Reorder script lines by supplying full line_ids array or moving line_id to to_index.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "line_ids": { "type": "array", "items": { "type": "string" } },
                    "line_id": { "type": "string" },
                    "to_index": { "type": "integer" }
                }
            }
        },
        {
            "name": "heliovox_clip_duplicate",
            "description": "Duplicate an existing timeline clip (e.g. reuse a transition SFX or BGM bed at another timestamp or track).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clip_id": { "type": "string" },
                    "target_track_id": { "type": "string" },
                    "start_sec": { "type": "number" }
                },
                "required": ["clip_id"]
            }
        },
        {
            "name": "heliovox_sounds_favorites",
            "description": "List, add, or remove sounds in the user's starred Favorites sound library.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list", "add", "remove"] },
                    "asset": { "type": "object", "description": "Required when action='add'" },
                    "asset_id": { "type": "string", "description": "Required when action='remove'" }
                }
            }
        },
        // --- Export & Updates ---
        {
            "name": "heliovox_export_master",
            "description": "Mix and export the HelioVox timeline to WAV/MP3 (with optional -16 LUFS loudnorm, stems, and aligned SRT subtitles).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "output_path": { "type": "string" },
                    "format": { "type": "string", "enum": ["wav", "mp3", "m4a"] },
                    "normalize_lufs": { "type": "boolean" },
                    "voice_enhance": { "type": "string", "enum": ["off", "broadcast", "ai_denoise"] },
                    "export_srt": { "type": "boolean" },
                    "srt_max_chars": { "type": "integer", "description": "Smart SRT max CJK chars per cue (14=compact, 20=standard, 0=unsplit)" },
                    "srt_strip_trailing_punct": { "type": "boolean" },
                    "cover_image_path": { "type": "string" },
                    "meta_title": { "type": "string" },
                    "meta_artist": { "type": "string" },
                    "meta_album": { "type": "string" },
                    "meta_album_artist": { "type": "string" },
                    "meta_genre": { "type": "string" },
                    "meta_year": { "type": "string" },
                    "meta_track": { "type": "string" },
                    "meta_comment": { "type": "string" },
                    "export_stems": { "type": "boolean" }
                },
                "required": ["output_path", "format"]
            }
        },
        {
            "name": "heliovox_project_translate",
            "description": "Duplicate the active project and translate all script lines into a target language using Gemini 3.8 Flash while preserving speaker voices, cloned voices, BGM/SFX tracks, and inline vocal tags. Optionally batch-synthesizes all translated lines.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_language_code": { "type": "string", "description": "e.g. en, ja, ko, es, fr, zh-TW, zh-CN" },
                    "target_language_name": { "type": "string", "description": "e.g. English, Japanese, Korean" },
                    "new_project_name": { "type": "string", "description": "Optional name for the duplicated translated project" },
                    "auto_synthesize": { "type": "boolean", "description": "If true, automatically synthesizes all translated lines after translation" }
                },
                "required": ["target_language_code", "target_language_name"]
            }
        },
        {
            "name": "heliovox_check_updates",
            "description": "Check whether a newer release of HelioVox is available from the configured update feed URL.",
            "inputSchema": { "type": "object", "properties": {} }
        }
    ])
}

async fn send_req(
    client: &reqwest::Client,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> Result<Value, String> {
    let base = bridge_base_url();
    let url = format!("{base}{path}");
    let mut rb = match method {
        "GET" => client.get(&url),
        _ => client.post(&url),
    };
    if let Some(tok) = bridge_token() {
        rb = rb.header("Authorization", format!("Bearer {tok}"));
    }
    if let Some(b) = body {
        rb = rb.json(b);
    }
    let resp = rb.send().await.map_err(|e| {
        format!("無法連線到正在執行的 HelioVox App ({base})，請先開啟 HelioVox.app 並確認偏好設定中的 MCP 伺服器已啟用: {e}")
    })?;
    resp.json::<Value>().await.map_err(|e| e.to_string())
}

async fn dispatch_tool(client: &reqwest::Client, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "heliovox_capabilities" => send_req(client, "GET", "/api/capabilities", None).await,
        "heliovox_projects_list" => send_req(client, "GET", "/api/projects", None).await,
        "heliovox_project_get" => send_req(client, "GET", "/api/project", None).await,
        "heliovox_project_new" => send_req(client, "POST", "/api/project/new", Some(args)).await,
        "heliovox_project_open" => send_req(client, "POST", "/api/project/open", Some(args)).await,
        "heliovox_project_delete" => send_req(client, "POST", "/api/project/delete", Some(args)).await,
        "heliovox_project_update_meta" => send_req(client, "POST", "/api/project/update_meta", Some(args)).await,
        "heliovox_settings_get" => send_req(client, "GET", "/api/settings", None).await,
        "heliovox_settings_update" => send_req(client, "POST", "/api/settings", Some(args)).await,
        "heliovox_voice_list" => {
            let prov = args.get("provider").and_then(|v| v.as_str()).unwrap_or("gemini");
            let path = format!("/api/voices?provider={prov}");
            send_req(client, "GET", &path, None).await
        }
        "heliovox_fish_voices_search" => send_req(client, "POST", "/api/voices/fish/search", Some(args)).await,
        "heliovox_voice_sync" => send_req(client, "POST", "/api/voices/sync", Some(&json!({}))).await,
        "heliovox_voice_create" => send_req(client, "POST", "/api/voices/create", Some(args)).await,
        "heliovox_voice_audition" => send_req(client, "POST", "/api/voices/audition", Some(args)).await,
        "heliovox_script_import" => send_req(client, "POST", "/api/script/import", Some(args)).await,
        "heliovox_line_add" => send_req(client, "POST", "/api/line/add", Some(args)).await,
        "heliovox_line_update" => send_req(client, "POST", "/api/line/update", Some(args)).await,
        "heliovox_line_delete" => send_req(client, "POST", "/api/line/delete", Some(args)).await,
        "heliovox_line_select_take" => send_req(client, "POST", "/api/line/select_take", Some(args)).await,
        "heliovox_track_add" => send_req(client, "POST", "/api/track/add", Some(args)).await,
        "heliovox_track_update" => send_req(client, "POST", "/api/track/update", Some(args)).await,
        "heliovox_track_delete" => send_req(client, "POST", "/api/track/delete", Some(args)).await,
        "heliovox_clip_move" => send_req(client, "POST", "/api/clip/move", Some(args)).await,
        "heliovox_clip_update" => send_req(client, "POST", "/api/clip/update", Some(args)).await,
        "heliovox_clip_split" => send_req(client, "POST", "/api/clip/split", Some(args)).await,
        "heliovox_clip_delete" => send_req(client, "POST", "/api/clip/delete", Some(args)).await,
        "heliovox_clip_add_local" => send_req(client, "POST", "/api/clip/add_local", Some(args)).await,
        "heliovox_timeline_restagger" => send_req(client, "POST", "/api/timeline/restagger", Some(args)).await,
        "heliovox_tts_estimate" => send_req(client, "POST", "/api/tts/estimate", Some(args)).await,
        "heliovox_tts_generate_line" => send_req(client, "POST", "/api/tts/generate_line", Some(args)).await,
        "heliovox_tts_generate_all" => send_req(client, "POST", "/api/tts/generate_all", Some(args)).await,
        "heliovox_sounds_builtin" => send_req(client, "GET", "/api/sounds/builtin", None).await,
        "heliovox_sounds_browse_jp" => send_req(client, "POST", "/api/sounds/browse_jp", Some(args)).await,
        "heliovox_sounds_search_mixkit" => send_req(client, "POST", "/api/sounds/search_mixkit", Some(args)).await,
        "heliovox_sounds_search_unminus" => send_req(client, "POST", "/api/sounds/search_unminus", Some(args)).await,
        "heliovox_sounds_search_openverse" => send_req(client, "POST", "/api/sounds/search_openverse", Some(args)).await,
        "heliovox_sounds_search_freesound" => send_req(client, "POST", "/api/sounds/search_freesound", Some(args)).await,
        "heliovox_sounds_insert" => send_req(client, "POST", "/api/sounds/insert", Some(args)).await,
        "heliovox_ai_music_list" => send_req(client, "GET", "/api/ai_music/list", None).await,
        "heliovox_ai_music_generate" => send_req(client, "POST", "/api/ai_music/generate", Some(args)).await,
        "heliovox_ai_music_rename" => send_req(client, "POST", "/api/ai_music/rename", Some(args)).await,
        "heliovox_ai_music_delete" => send_req(client, "POST", "/api/ai_music/delete", Some(args)).await,
        "heliovox_timeline_auto_duck" => send_req(client, "POST", "/api/timeline/auto_duck", Some(args)).await,
        "heliovox_clip_trim_silence" => send_req(client, "POST", "/api/clip/trim_silence", Some(args)).await,
        "heliovox_playback_control" => send_req(client, "POST", "/api/playback/control", Some(args)).await,
        "heliovox_track_reorder" => send_req(client, "POST", "/api/track/reorder", Some(args)).await,
        "heliovox_line_reorder" => send_req(client, "POST", "/api/line/reorder", Some(args)).await,
        "heliovox_clip_duplicate" => send_req(client, "POST", "/api/clip/duplicate", Some(args)).await,
        "heliovox_sounds_favorites" => send_req(client, "POST", "/api/sounds/favorites", Some(args)).await,
        "heliovox_export_master" => {
            #[cfg(target_os = "windows")]
            let default_output = std::env::temp_dir().join("heliovox_master.mp3").to_string_lossy().into_owned();
            #[cfg(not(target_os = "windows"))]
            let default_output = "/tmp/heliovox_master.mp3".to_string();
            let body = json!({
                "output_path": args.get("output_path").and_then(|v| v.as_str()).unwrap_or(&default_output),
                "format": args.get("format").and_then(|v| v.as_str()).unwrap_or("mp3"),
                "normalize_lufs": args.get("normalize_lufs").and_then(|v| v.as_bool()).unwrap_or(true),
                "voice_enhance": args.get("voice_enhance").and_then(|v| v.as_str()).unwrap_or("off"),
                "export_srt": args.get("export_srt").and_then(|v| v.as_bool()).unwrap_or(true),
                "srt_max_chars": args.get("srt_max_chars").and_then(|v| v.as_u64()).unwrap_or(14),
                "srt_strip_trailing_punct": args.get("srt_strip_trailing_punct").and_then(|v| v.as_bool()).unwrap_or(true),
                "cover_image_path": args.get("cover_image_path").and_then(|v| v.as_str()),
                "meta_title": args.get("meta_title").and_then(|v| v.as_str()),
                "meta_artist": args.get("meta_artist").and_then(|v| v.as_str()),
                "meta_album": args.get("meta_album").and_then(|v| v.as_str()),
                "meta_album_artist": args.get("meta_album_artist").and_then(|v| v.as_str()),
                "meta_genre": args.get("meta_genre").and_then(|v| v.as_str()),
                "meta_year": args.get("meta_year").and_then(|v| v.as_str()),
                "meta_track": args.get("meta_track").and_then(|v| v.as_str()),
                "meta_comment": args.get("meta_comment").and_then(|v| v.as_str()),
                "export_stems": args.get("export_stems").and_then(|v| v.as_bool()).unwrap_or(false),
            });
            send_req(client, "POST", "/api/export", Some(&body)).await
        }
        "heliovox_project_translate" => send_req(client, "POST", "/api/project/translate", Some(args)).await,
        "heliovox_check_updates" => send_req(client, "GET", "/api/updates/check", None).await,
        _ => Err(format!("Unknown tool: {name}")),
    }
}

#[tokio::main]
async fn main() {
    let client = reqwest::Client::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines().flatten() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");

        let response = match method {
            "initialize" => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "resources": { "subscribe": false, "listChanged": false },
                        "prompts": { "listChanged": false }
                    },
                    "serverInfo": { "name": "heliovox-mcp", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": "HelioVox is a native macOS multi-track AI voice & podcast studio. Call heliovox_capabilities first to inspect its dual-text (SRT vs TTS) workflow, 25 official Gemini inline vocal tags, Lyria AI music generation, and 40 full-parity tools."
                }
            })),
            "notifications/initialized" => None,
            "tools/list" => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tool_definitions() }
            })),
            "resources/list" => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "resources": [
                        {
                            "uri": "heliovox://guide/capabilities",
                            "name": "HelioVox AI Agent Capabilities & Workflow Guide",
                            "description": "Dual-text SRT/TTS rules, 25 official Gemini 3.8 Flash TTS inline tags, and step-by-step podcast production guide.",
                            "mimeType": "application/json"
                        },
                        {
                            "uri": "heliovox://state/project",
                            "name": "Active HelioVox Project JSON",
                            "description": "Live state of tracks, script lines, takes, and timeline clips.",
                            "mimeType": "application/json"
                        }
                    ]
                }
            })),
            "resources/read" => {
                let uri = req.pointer("/params/uri").and_then(|s| s.as_str()).unwrap_or("");
                let fetched = match uri {
                    "heliovox://guide/capabilities" => send_req(&client, "GET", "/api/capabilities", None).await,
                    "heliovox://state/project" => send_req(&client, "GET", "/api/project", None).await,
                    _ => Err(format!("Unknown resource URI: {uri}")),
                };
                match fetched {
                    Ok(v) => Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "contents": [{
                                "uri": uri,
                                "mimeType": "application/json",
                                "text": serde_json::to_string_pretty(&v).unwrap_or_default()
                            }]
                        }
                    })),
                    Err(e) => Some(json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32000, "message": e }
                    })),
                }
            }
            "prompts/list" => Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "prompts": [
                        {
                            "name": "produce_podcast_episode",
                            "description": "End-to-end podcast production workflow in HelioVox: import script, assign voices, polish TTS tags & director styles, add BGM/SFX, generate audio, and export master + SRT."
                        },
                        {
                            "name": "polish_script_for_tts",
                            "description": "Review all lines in the active HelioVox project and add natural Gemini 3.8 Flash TTS inline vocal tags and director styles without altering clean SRT subtitles."
                        }
                    ]
                }
            })),
            "prompts/get" => {
                let pname = req.pointer("/params/name").and_then(|s| s.as_str()).unwrap_or("");
                let text = match pname {
                    "produce_podcast_episode" => "請先呼叫 heliovox_capabilities 與 heliovox_project_get 了解目前專案狀態，接著依序完成：1) 匯入或整理腳本（保持 display_text 為乾淨 SRT 字幕，在 tts_text 加入合適的官方 <...> 動作標籤並在 style 寫整句導演語氣）；2) 用 heliovox_voice_list 與 heliovox_track_update 指定聲線；3) 用 heliovox_tts_estimate 預估費用並請使用者確認後生成；4) 視需要從內建庫或 Archive 免費庫插入片頭／BGM；5) 最後用 heliovox_export_master 匯出母帶與 SRT。",
                    _ => "請先呼叫 heliovox_project_get 讀取目前所有台詞，保留每句的 display_text 原文字幕不變，並用 heliovox_line_update 幫每句的 tts_text 加入自然的官方動作標籤（如 <chuckle>、<short pause>、<breath>）與整句導演語氣 style。",
                };
                Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "messages": [{ "role": "user", "content": { "type": "text", "text": text } }]
                    }
                }))
            }
            "tools/call" => {
                let name = req.pointer("/params/name").and_then(|s| s.as_str()).unwrap_or("");
                let args = req.pointer("/params/arguments").cloned().unwrap_or_else(|| json!({}));
                let call_res = dispatch_tool(&client, name, &args).await;
                let result = match call_res {
                    Ok(v) => json!({
                        "content": [{ "type": "text", "text": serde_json::to_string_pretty(&v).unwrap_or_default() }]
                    }),
                    Err(e) => json!({
                        "isError": true,
                        "content": [{ "type": "text", "text": e }]
                    }),
                };
                Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
            }
            _ => id.map(|i| {
                json!({
                    "jsonrpc": "2.0",
                    "id": i,
                    "error": { "code": -32601, "message": format!("Method not found: {method}") }
                })
            }),
        };

        if let Some(resp) = response {
            let _ = writeln!(stdout, "{}", resp);
            let _ = stdout.flush();
        }
    }
}
