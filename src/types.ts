export type TtsProvider = "gemini" | "seed" | "fish" | "elevenlabs" | `custom:${string}`;
export interface CustomVoice { id: string; name: string; }
export interface CustomEngine { id: string; name: string; template: "kokoro" | "mlx" | "qwen" | "openai" | "custom"; location: "local" | "cloud"; base_url: string; api_key: string; model: string; voices: CustomVoice[]; favorite_voice_ids: string[]; }

export interface PronunciationRule {
  term: string;
  replacement: string;
  note?: string;
}

export interface AppSettings {
  custom_engines?: CustomEngine[];
  api_key: string;
  tts_model: string;
  default_gap_sec: number;
  freesound_api_key: string;
  theme: "light" | "dark";
  locale: "en" | "zh-TW" | "zh-CN" | "ja" | "ko" | "es" | "fr";
  mcp_enabled: boolean;
  mcp_port: number;
  mcp_api_token: string;
  update_feed_url: string;
  auto_check_updates?: boolean;
  favorite_sounds: SoundAsset[];
  tts_provider?: "gemini" | "seed" | "fish" | "elevenlabs";
  seed_api_key?: string;
  seed_region?: "byteplus" | "volcengine";
  seed_resource_id?: string;
  seed_app_id?: string;
  seed_custom_voices?: VoiceProfile[];
  favorite_gemini_voices?: string[] | null;
  favorite_seed_voices?: string[] | null;
  fish_api_key?: string;
  fish_model?: string;
  fish_custom_voices?: VoiceProfile[];
  favorite_fish_voices?: string[] | null;
  elevenlabs_api_key?: string;
  elevenlabs_model?: string;
  elevenlabs_stability?: number;
  elevenlabs_similarity?: number;
  elevenlabs_style?: number;
  elevenlabs_speed?: number;
  elevenlabs_custom_voices?: VoiceProfile[];
  favorite_elevenlabs_voices?: string[] | null;
  pronunciation_rules?: PronunciationRule[];
}

export interface ElevenLabsVoiceItem {
  voice_id: string;
  name: string;
  category: string;
  description: string;
  gender: string;
  accent: string;
  language: string;
  preview_url?: string | null;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_notes: string;
  download_url: string;
  status_message: string;
}

export interface ProjectSummary {
  id: string;
  name: string;
  project_dir: string;
  line_count: number;
  clip_count: number;
  updated_at?: number;
  duration_sec?: number;
}

export interface SoundAsset {
  id: string;
  name: string;
  category: string;
  duration_sec: number;
  license: string;
  author: string;
  local_path?: string | null;
  preview_url?: string | null;
}

export interface VoiceProfile {
  id: string;
  display_name: string;
  kind: "prebuilt" | "replicated" | "seed_prebuilt" | "fish_prebuilt" | "fish_community" | string;
  google_voice_id: string;
  language_code: string;
  source_audio_path?: string | null;
  consent_audio_path?: string | null;
  expire_time?: string | null;
}

export interface Track {
  id: string;
  name: string;
  kind: "speaker" | "bgm" | "sfx";
  voice_id?: string | null;
  seed_voice_id?: string | null;
  fish_voice_id?: string | null;
  elevenlabs_voice_id?: string | null;
  tts_provider?: TtsProvider | null;
  custom_voice_id?: string | null;
  color: string;
  volume: number;
  speed?: number;
  muted: boolean;
  solo: boolean;
}

export interface AudioTake {
  id: string;
  label: string;
  file_path: string;
  duration_sec: number;
  peaks: number[];
  style_used: string;
  tts_text_used: string;
  created_at: string;
}

export interface ScriptLine {
  id: string;
  track_id: string;
  speaker_name: string;
  scene: string;
  display_text: string;
  tts_text: string;
  style: string;
  takes: AudioTake[];
  active_take_id?: string | null;
}

export interface TimelineClip {
  id: string;
  track_id: string;
  line_id?: string | null;
  label: string;
  display_text: string;
  file_path: string;
  start_sec: number;
  source_duration_sec: number;
  trim_start_sec: number;
  trim_end_sec: number;
  gain: number;
  speed?: number;
  fade_in_sec: number;
  fade_out_sec: number;
  peaks: number[];
}

export interface Project {
  id: string;
  name: string;
  project_dir: string;
  default_gap_sec: number;
  ripple_edit: boolean;
  tracks: Track[];
  lines: ScriptLine[];
  clips: TimelineClip[];
  cover_image_path?: string | null;
  meta_title?: string | null;
  meta_artist?: string | null;
  meta_album?: string | null;
  meta_album_artist?: string | null;
  meta_genre?: string | null;
  meta_year?: string | null;
  meta_track?: string | null;
  meta_comment?: string | null;
}

export interface CostEstimate {
  line_count: number;
  total_chars: number;
  est_seconds: number;
  est_usd: number;
  est_twd: number;
  model: string;
}

export interface ExportRequest {
  output_path: string;
  format: "wav" | "mp3" | "m4a";
  normalize_lufs: boolean;
  voice_enhance?: "off" | "broadcast" | "ai_denoise";
  export_srt: boolean;
  export_stems: boolean;
}

export interface ExportResult {
  audio_path: string;
  srt_path?: string | null;
  stem_paths: string[];
  total_duration_sec: number;
}

export interface FishCatalogVoice {
  id: string;
  title: string;
  description: string;
  languages: string[];
  tags: string[];
  task_count: number;
  like_count: number;
  is_self: boolean;
}

export interface FishCatalogPage {
  total: number;
  page_number: number;
  page_size: number;
  items: FishCatalogVoice[];
}
