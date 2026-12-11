use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PronunciationRule {
    pub term: String,
    pub replacement: String,
    #[serde(default)]
    pub note: String,
}

fn default_pronunciation_rules() -> Vec<PronunciationRule> {
    vec![
        PronunciationRule {
            term: "垃圾".to_string(),
            replacement: "樂色".to_string(),
            note: "台灣發音：ㄌㄜˋ ㄙㄜˋ".to_string(),
        },
        PronunciationRule {
            term: "炸雞".to_string(),
            replacement: "詐雞".to_string(),
            note: "台灣發音：炸讀四聲".to_string(),
        },
        PronunciationRule {
            term: "企業".to_string(),
            replacement: "氣業".to_string(),
            note: "台灣發音：企讀四聲".to_string(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub api_key: String,
    pub tts_model: String,
    pub default_gap_sec: f64,
    pub freesound_api_key: String,
    pub theme: String,
    #[serde(default = "default_locale")]
    pub locale: String,
    #[serde(default = "default_mcp_enabled")]
    pub mcp_enabled: bool,
    #[serde(default = "default_mcp_port")]
    pub mcp_port: u16,
    #[serde(default)]
    pub mcp_api_token: String,
    #[serde(default = "default_update_feed_url")]
    pub update_feed_url: String,
    #[serde(default = "default_auto_check_updates")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub favorite_sounds: Vec<SoundAsset>,
    #[serde(default = "default_tts_provider")]
    pub tts_provider: String,
    #[serde(default)]
    pub seed_api_key: String,
    #[serde(default = "default_seed_region")]
    pub seed_region: String,
    #[serde(default = "default_seed_resource_id")]
    pub seed_resource_id: String,
    #[serde(default)]
    pub seed_app_id: String,
    #[serde(default)]
    pub seed_custom_voices: Vec<VoiceProfile>,
    #[serde(default)]
    pub favorite_gemini_voices: Option<Vec<String>>,
    #[serde(default)]
    pub favorite_seed_voices: Option<Vec<String>>,
    #[serde(default)]
    pub fish_api_key: String,
    #[serde(default = "default_fish_model")]
    pub fish_model: String,
    #[serde(default)]
    pub fish_custom_voices: Vec<VoiceProfile>,
    #[serde(default)]
    pub favorite_fish_voices: Option<Vec<String>>,
    #[serde(default)]
    pub elevenlabs_api_key: String,
    #[serde(default = "default_elevenlabs_model")]
    pub elevenlabs_model: String,
    #[serde(default = "default_elevenlabs_stability")]
    pub elevenlabs_stability: f64,
    #[serde(default = "default_elevenlabs_similarity")]
    pub elevenlabs_similarity: f64,
    #[serde(default)]
    pub elevenlabs_style: f64,
    #[serde(default = "default_elevenlabs_speed")]
    pub elevenlabs_speed: f64,
    #[serde(default)]
    pub elevenlabs_custom_voices: Vec<VoiceProfile>,
    #[serde(default)]
    pub favorite_elevenlabs_voices: Option<Vec<String>>,
    #[serde(default)]
    pub custom_engines: Vec<CustomEngine>,
    #[serde(default = "default_pronunciation_rules")]
    pub pronunciation_rules: Vec<PronunciationRule>,
}

fn default_fish_model() -> String {
    "s3-pro-free".to_string()
}

fn default_elevenlabs_model() -> String {
    "eleven_v3".to_string()
}

fn default_elevenlabs_stability() -> f64 {
    0.5
}

fn default_elevenlabs_similarity() -> f64 {
    0.75
}

fn default_elevenlabs_speed() -> f64 {
    1.0
}

fn default_tts_provider() -> String {
    "gemini".to_string()
}

fn default_seed_region() -> String {
    "byteplus".to_string()
}

fn default_seed_resource_id() -> String {
    "seed-tts-3.0".to_string()
}

fn default_locale() -> String {
    "en".to_string()
}

fn default_mcp_enabled() -> bool {
    true
}

fn default_mcp_port() -> u16 {
    17920
}

fn default_update_feed_url() -> String {
    "https://api.github.com/repos/joyce5438/HelioVox/releases/latest".to_string()
}

fn default_auto_check_updates() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            tts_model: "gemini-3.8-flash-tts".to_string(),
            default_gap_sec: 0.25,
            freesound_api_key: String::new(),
            theme: "light".to_string(),
            locale: "zh-TW".to_string(),
            mcp_enabled: true,
            mcp_port: 17920,
            mcp_api_token: String::new(),
            update_feed_url: default_update_feed_url(),
            auto_check_updates: true,
            favorite_sounds: Vec::new(),
            tts_provider: default_tts_provider(),
            seed_api_key: String::new(),
            seed_region: default_seed_region(),
            seed_resource_id: default_seed_resource_id(),
            seed_app_id: String::new(),
            seed_custom_voices: Vec::new(),
            favorite_gemini_voices: None,
            favorite_seed_voices: None,
            fish_api_key: String::new(),
            fish_model: default_fish_model(),
            fish_custom_voices: Vec::new(),
            favorite_fish_voices: None,
            elevenlabs_api_key: String::new(),
            elevenlabs_model: default_elevenlabs_model(),
            elevenlabs_stability: default_elevenlabs_stability(),
            elevenlabs_similarity: default_elevenlabs_similarity(),
            elevenlabs_style: 0.0,
            elevenlabs_speed: default_elevenlabs_speed(),
            elevenlabs_custom_voices: Vec::new(),
            favorite_elevenlabs_voices: None,
            custom_engines: Vec::new(),
            pronunciation_rules: default_pronunciation_rules(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomVoice {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomEngine {
    pub id: String,
    pub name: String,
    pub template: String, // kokoro | mlx | qwen | custom
    pub location: String, // local | cloud
    pub base_url: String, // API root, including /v1 where required
    #[serde(default)]
    pub api_key: String,
    pub model: String,
    #[serde(default)]
    pub voices: Vec<CustomVoice>,
    #[serde(default)]
    pub favorite_voice_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_notes: String,
    pub download_url: String,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub project_dir: String,
    pub line_count: usize,
    pub clip_count: usize,
    #[serde(default)]
    pub updated_at: u64,
    #[serde(default)]
    pub duration_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundAsset {
    pub id: String,
    pub name: String,
    pub category: String, // "bgm" | "sfx" | "broadcast"
    pub duration_sec: f64,
    pub license: String,
    pub author: String,
    pub local_path: Option<String>,
    pub preview_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceProfile {
    pub id: String,
    pub display_name: String,
    pub kind: String, // "prebuilt" | "replicated"
    pub google_voice_id: String,
    pub language_code: String,
    pub source_audio_path: Option<String>,
    pub consent_audio_path: Option<String>,
    pub expire_time: Option<String>,
}

fn default_speed() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub kind: String, // "speaker" | "bgm" | "sfx"
    pub voice_id: Option<String>,
    #[serde(default)]
    pub seed_voice_id: Option<String>,
    #[serde(default)]
    pub fish_voice_id: Option<String>,
    #[serde(default)]
    pub elevenlabs_voice_id: Option<String>,
    #[serde(default)]
    pub custom_voice_id: Option<String>,
    #[serde(default)]
    pub tts_provider: Option<String>,
    pub color: String,
    pub volume: f64,
    #[serde(default = "default_speed")]
    pub speed: f64,
    pub muted: bool,
    pub solo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTake {
    pub id: String,
    pub label: String,
    pub file_path: String,
    pub duration_sec: f64,
    pub peaks: Vec<f32>,
    pub style_used: String,
    pub tts_text_used: String,
    pub created_at: String,
    #[serde(default)]
    pub engine: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptLine {
    pub id: String,
    pub track_id: String,
    pub speaker_name: String,
    pub scene: String,
    pub display_text: String,
    pub tts_text: String,
    pub style: String,
    pub takes: Vec<AudioTake>,
    pub active_take_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineClip {
    pub id: String,
    pub track_id: String,
    pub line_id: Option<String>,
    pub label: String,
    pub display_text: String,
    pub file_path: String,
    pub start_sec: f64,
    pub source_duration_sec: f64,
    pub trim_start_sec: f64,
    pub trim_end_sec: f64,
    pub gain: f64,
    #[serde(default = "default_speed")]
    pub speed: f64,
    pub fade_in_sec: f64,
    pub fade_out_sec: f64,
    pub peaks: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub project_dir: String,
    pub default_gap_sec: f64,
    pub ripple_edit: bool,
    pub tracks: Vec<Track>,
    pub lines: Vec<ScriptLine>,
    pub clips: Vec<TimelineClip>,
    #[serde(default)]
    pub cover_image_path: Option<String>,
    #[serde(default)]
    pub meta_title: Option<String>,
    #[serde(default)]
    pub meta_artist: Option<String>,
    #[serde(default)]
    pub meta_album: Option<String>,
    #[serde(default)]
    pub meta_album_artist: Option<String>,
    #[serde(default)]
    pub meta_genre: Option<String>,
    #[serde(default)]
    pub meta_year: Option<String>,
    #[serde(default)]
    pub meta_track: Option<String>,
    #[serde(default)]
    pub meta_comment: Option<String>,
}

fn default_srt_max_chars() -> usize {
    16
}

fn default_voice_enhance() -> String { "off".to_string() }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRequest {
    pub output_path: String,
    pub format: String, // "wav" | "mp3" | "m4a"
    pub normalize_lufs: bool,
    #[serde(default = "default_voice_enhance")]
    pub voice_enhance: String,
    pub export_srt: bool,
    pub export_stems: bool,
    #[serde(default = "default_srt_max_chars")]
    pub srt_max_chars: usize,
    #[serde(default)]
    pub srt_strip_trailing_punct: bool,
    #[serde(default)]
    pub cover_image_path: Option<String>,
    #[serde(default)]
    pub meta_title: Option<String>,
    #[serde(default)]
    pub meta_artist: Option<String>,
    #[serde(default)]
    pub meta_album: Option<String>,
    #[serde(default)]
    pub meta_album_artist: Option<String>,
    #[serde(default)]
    pub meta_genre: Option<String>,
    #[serde(default)]
    pub meta_year: Option<String>,
    #[serde(default)]
    pub meta_track: Option<String>,
    #[serde(default)]
    pub meta_comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub audio_path: String,
    pub srt_path: Option<String>,
    pub stem_paths: Vec<String>,
    pub total_duration_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostEstimate {
    pub line_count: usize,
    pub total_chars: usize,
    pub est_seconds: f64,
    pub est_usd: f64,
    pub est_twd: f64,
    pub model: String,
}
