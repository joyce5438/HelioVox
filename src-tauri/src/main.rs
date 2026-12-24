#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod custom_tts;
mod gemini;
mod http;
mod mcp_bridge;
mod models;
mod elevenlabs;
mod fish_tts;
mod seed_tts;
mod soundlib;
mod storage;

use models::{
    AppSettings, AudioTake, CustomEngine, CustomVoice, CostEstimate, ExportRequest, ExportResult, Project, ProjectSummary,
    ScriptLine, SoundAsset, TimelineClip, UpdateCheckResult, VoiceProfile,
};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
#[cfg(target_os = "macos")]
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::{AppHandle, Emitter, State};

pub(crate) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)]
pub(crate) struct SharedState {
    pub(crate) project: Arc<Mutex<Project>>,
    pub(crate) settings: Arc<Mutex<AppSettings>>,
    pub(crate) voices: Arc<Mutex<Vec<VoiceProfile>>>,
    pub(crate) app_handle: Arc<Mutex<Option<AppHandle>>>,
}

impl SharedState {
    pub(crate) fn emit_project(&self) {
        if let Some(app) = self.app_handle.lock().unwrap().as_ref() {
            if let Ok(p) = self.project.lock() {
                let _ = app.emit("project-updated", p.clone());
            }
        }
    }

    fn emit_settings(&self) {
        if let Some(app) = self.app_handle.lock().unwrap().as_ref() {
            if let Ok(s) = self.settings.lock() {
                let _ = app.emit("settings-updated", s.clone());
            }
        }
    }

    pub(crate) fn emit_playback(&self, action: &str, sec: Option<f64>) {
        if let Some(app) = self.app_handle.lock().unwrap().as_ref() {
            let _ = app.emit(
                "playback-control",
                serde_json::json!({ "action": action, "sec": sec }),
            );
        }
    }

    pub(crate) fn emit_ai_activity(&self, label: &str, target_id: Option<&str>) {
        if let Some(app) = self.app_handle.lock().unwrap().as_ref() {
            let _ = app.emit(
                "ai-activity",
                serde_json::json!({ "label": label, "target_id": target_id }),
            );
        }
    }
}

#[tauri::command]
async fn preview_voice_enhance(clip_path: String, mode: String, trim_start_sec: f64, trim_end_sec: f64, source_duration_sec: f64, speed: f64) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        use std::hash::{Hash, Hasher};
        let cache = storage::app_support_dir().join("cache");
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        clip_path.hash(&mut hash); mode.hash(&mut hash);
        for x in [trim_start_sec, trim_end_sec, source_duration_sec, speed] { x.to_bits().hash(&mut hash); }
        let path = cache.join(format!("vocal-preview-{:016x}.wav", hash.finish()));
        audio::preview_vocal_cleanup(&clip_path, &mode, trim_start_sec, trim_end_sec, source_duration_sec, speed, &path)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_project(state: State<'_, SharedState>) -> Project {
    state.project.lock().unwrap().clone()
}

#[tauri::command]
fn update_project(state: State<'_, SharedState>, project: Project) -> Result<Project, String> {
    storage::save_project(&project)?;
    *state.project.lock().unwrap() = project.clone();
    Ok(project)
}

#[tauri::command]
fn list_projects() -> Vec<ProjectSummary> {
    storage::list_projects()
}

#[tauri::command]
fn new_project(state: State<'_, SharedState>, name: String) -> Result<Project, String> {
    let p = storage::create_blank_project(&name)?;
    *state.project.lock().unwrap() = p.clone();
    Ok(p)
}

#[tauri::command]
fn open_project(state: State<'_, SharedState>, project_dir: String) -> Result<Project, String> {
    let p = storage::load_project_from_dir(&project_dir)?;
    *state.project.lock().unwrap() = p.clone();
    Ok(p)
}

#[tauri::command]
fn rename_project(state: State<'_, SharedState>, project_dir: String, new_name: String) -> Result<String, String> {
    let name = storage::rename_project_dir(&project_dir, &new_name)?;
    let mut project = state.project.lock().unwrap();
    if project.project_dir == project_dir {
        project.name = name.clone();
    }
    Ok(name)
}

#[tauri::command]
fn delete_project(project_dir: String) -> Result<(), String> {
    storage::delete_project_dir(&project_dir)
}

#[tauri::command]
fn save_project_as(state: State<'_, SharedState>, new_name: String) -> Result<Project, String> {
    let mut p = state.project.lock().unwrap().clone();
    let new_id = format!("proj-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    let new_dir = storage::app_support_dir().join("projects").join(&new_id);
    std::fs::create_dir_all(new_dir.join("audio")).map_err(|e| e.to_string())?;
    p.id = new_id;
    p.name = new_name.trim().to_string();
    p.project_dir = new_dir.to_string_lossy().to_string();
    storage::save_project(&p)?;
    *state.project.lock().unwrap() = p.clone();
    Ok(p)
}

#[tauri::command]
fn get_settings(state: State<'_, SharedState>) -> AppSettings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn update_settings(
    state: State<'_, SharedState>,
    mut settings: AppSettings,
) -> Result<AppSettings, String> {
    settings.api_key = gemini::decode_keychain_secret(&settings.api_key);
    storage::save_settings(&settings)?;
    *state.settings.lock().unwrap() = settings.clone();
    Ok(settings)
}

#[tauri::command]
async fn test_api_connection(api_key: String) -> Result<String, String> {
    gemini::test_api_key(&api_key).await
}

#[tauri::command]
fn list_voices(state: State<'_, SharedState>) -> Vec<VoiceProfile> {
    state.voices.lock().unwrap().clone()
}

#[tauri::command]
async fn create_voice(
    state: State<'_, SharedState>,
    display_name: String,
    language_code: String,
    source_path: String,
    consent_path: String,
) -> Result<VoiceProfile, String> {
    let api_key = state.settings.lock().unwrap().api_key.clone();
    if api_key.trim().is_empty() {
        return Err("請先於設定頁填入 GEMINI_API_KEY".to_string());
    }
    let voices_dir = storage::app_support_dir().join("voices");
    let profile = gemini::create_replicated_voice(
        &api_key,
        &display_name,
        &language_code,
        &source_path,
        &consent_path,
        &voices_dir,
    )
    .await?;

    let mut guard = state.voices.lock().unwrap();
    guard.push(profile.clone());
    storage::save_custom_voices(&guard)?;
    Ok(profile)
}

#[tauri::command]
async fn sync_voices(state: State<'_, SharedState>) -> Result<Vec<VoiceProfile>, String> {
    let api_key = state.settings.lock().unwrap().api_key.clone();
    if api_key.trim().is_empty() {
        return Err("請先於設定頁填入 GEMINI_API_KEY".to_string());
    }
    let remote = gemini::sync_google_replicated_voices(&api_key).await?;
    let mut guard = state.voices.lock().unwrap();
    for rv in remote {
        if !guard.iter().any(|x| x.google_voice_id == rv.google_voice_id) {
            guard.push(rv);
        }
    }
    storage::save_custom_voices(&guard)?;
    Ok(guard.clone())
}

#[tauri::command]
async fn test_seed_connection(
    api_key: String,
    app_id: Option<String>,
    region: Option<String>,
    resource_id: Option<String>,
) -> Result<String, String> {
    seed_tts::test_seed_connection(
        &api_key,
        app_id.as_deref().unwrap_or(""),
        region.as_deref().unwrap_or("byteplus"),
        resource_id.as_deref().unwrap_or("seed-tts-3.0"),
    )
    .await
}

#[tauri::command]
fn list_seed_voices(state: State<'_, SharedState>) -> Vec<VoiceProfile> {
    let mut list = seed_tts::prebuilt_seed_voices();
    let custom = state.settings.lock().unwrap().seed_custom_voices.clone();
    for v in custom {
        if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
            list.insert(0, v);
        }
    }
    list
}

#[tauri::command]
async fn test_fish_connection(
    api_key: String,
    model: Option<String>,
) -> Result<String, String> {
    fish_tts::test_fish_connection(&api_key, model.as_deref().unwrap_or("s3-pro-free")).await
}

#[tauri::command]
async fn test_elevenlabs_connection(api_key: String) -> Result<String, String> {
    elevenlabs::test_elevenlabs_connection(&api_key).await
}

#[tauri::command]
fn list_elevenlabs_voices(state: State<'_, SharedState>) -> Vec<VoiceProfile> {
    let mut list = elevenlabs::preset_elevenlabs_voices();
    let custom = state.settings.lock().unwrap().elevenlabs_custom_voices.clone();
    for v in custom {
        if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
            list.insert(0, v);
        }
    }
    list
}

#[tauri::command]
async fn fetch_elevenlabs_my_voices(
    state: State<'_, SharedState>,
) -> Result<Vec<elevenlabs::ElevenLabsVoiceItem>, String> {
    let key = state.settings.lock().unwrap().elevenlabs_api_key.clone();
    elevenlabs::fetch_my_voices(&key).await
}

#[tauri::command]
async fn search_elevenlabs_shared_voices(
    state: State<'_, SharedState>,
    query: Option<String>,
    language: Option<String>,
    gender: Option<String>,
    page_size: Option<u32>,
) -> Result<Vec<elevenlabs::ElevenLabsVoiceItem>, String> {
    let key = state.settings.lock().unwrap().elevenlabs_api_key.clone();
    elevenlabs::search_shared_voices(
        &key,
        query.as_deref(),
        language.as_deref(),
        gender.as_deref(),
        page_size.unwrap_or(24),
    )
    .await
}

#[tauri::command]
async fn custom_engine_test(engine: CustomEngine) -> Result<String, String> {
    custom_tts::test_connection(&engine).await
}

#[tauri::command]
async fn custom_engine_voices(engine: CustomEngine) -> Result<Vec<CustomVoice>, String> {
    custom_tts::discover_voices(&engine).await
}

#[tauri::command]
fn list_fish_voices(state: State<'_, SharedState>) -> Vec<VoiceProfile> {
    let mut list = fish_tts::prebuilt_fish_voices();
    let custom = state.settings.lock().unwrap().fish_custom_voices.clone();
    for v in custom {
        if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
            list.insert(0, v);
        }
    }
    list
}

#[tauri::command]
async fn sync_fish_voices(
    state: State<'_, SharedState>,
    page_number: Option<u32>,
    page_size: Option<u32>,
    sort_by: Option<String>,
    self_only: Option<bool>,
    query: Option<String>,
    language: Option<String>,
    tag: Option<String>,
) -> Result<fish_tts::FishCatalogPage, String> {
    let settings = state.settings.lock().unwrap().clone();
    fish_tts::search_fish_catalog(
        &settings.fish_api_key,
        page_number.unwrap_or(1),
        page_size.unwrap_or(24),
        sort_by.as_deref().unwrap_or("task_count"),
        self_only.unwrap_or(false),
        query.as_deref(),
        language.as_deref(),
        tag.as_deref(),
    )
    .await
}

#[tauri::command]
async fn audition_voice(
    state: State<'_, SharedState>,
    google_voice_id: String,
    sample_text: String,
    provider: Option<String>,
) -> Result<String, String> {
    run_audition_voice(&state, &google_voice_id, &sample_text, provider.as_deref()).await
}

pub(crate) async fn run_audition_voice(
    shared: &SharedState,
    google_voice_id: &str,
    sample_text: &str,
    provider: Option<&str>,
) -> Result<String, String> {
    let settings = shared.settings.lock().unwrap().clone();
    let eff_provider = provider.unwrap_or(&settings.tts_provider);
    custom_tts::validate_provider(&settings, eff_provider)?;
    let out_path = storage::app_support_dir()
        .join("voices")
        .join(format!("audition_{}.wav", uuid::Uuid::new_v4()));
    let out_str = out_path.to_string_lossy().to_string();
    if eff_provider.starts_with("custom:") {
        let engine = custom_tts::resolve(&settings, eff_provider)?;
        custom_tts::synthesize_wav(engine, google_voice_id, sample_text, &out_str).await?;
    } else if eff_provider == "seed" {
        seed_tts::synthesize_seed_wav(
            &settings.seed_api_key,
            &settings.seed_app_id,
            &settings.seed_region,
            &settings.seed_resource_id,
            &google_voice_id,
            &sample_text,
            "",
            &out_str,
        )
        .await?;
    } else if eff_provider == "fish" {
        fish_tts::synthesize_fish_wav(
            &settings.fish_api_key,
            &settings.fish_model,
            &google_voice_id,
            &sample_text,
            &out_str,
        )
        .await?;
    } else if eff_provider == "elevenlabs" {
        elevenlabs::synthesize_elevenlabs_wav(
            &settings.elevenlabs_api_key,
            &settings.elevenlabs_model,
            &google_voice_id,
            &sample_text,
            settings.elevenlabs_stability,
            settings.elevenlabs_similarity,
            settings.elevenlabs_style,
            settings.elevenlabs_speed,
            &out_str,
        )
        .await?;
    } else {
        if settings.api_key.trim().is_empty() {
            return Err("請先於設定頁填入 GEMINI_API_KEY".to_string());
        }
        gemini::synthesize_line_wav(
            &settings.api_key,
            &settings.tts_model,
            &google_voice_id,
            &sample_text,
            "natural, warm, clear broadcast podcast host tone matching the language of the text",
            &out_str,
        )
        .await?;
    }
    Ok(out_str)
}

#[tauri::command]
fn import_script_text(
    state: State<'_, SharedState>,
    raw_text: String,
    mode: String,
) -> Result<Project, String> {
    let mut p = state.project.lock().unwrap();
    let n = storage::parse_raw_script(&mut p, &raw_text, &mode);
    if n == 0 {
        return Err("無法從文字中解析出「說話者：台詞」格式，請確認每行有冒號".to_string());
    }
    storage::save_project(&p)?;
    Ok(p.clone())
}

#[tauri::command]
fn estimate_generation_cost(
    state: State<'_, SharedState>,
    line_ids: Option<Vec<String>>,
) -> CostEstimate {
    let p = state.project.lock().unwrap();
    let model = state.settings.lock().unwrap().tts_model.clone();
    let target: Vec<&ScriptLine> = match line_ids {
        Some(ids) => p.lines.iter().filter(|l| ids.contains(&l.id)).collect(),
        None => p.lines.iter().collect(),
    };
    storage::estimate_cost(&target, &model)
}

pub(crate) async fn run_generate_line(shared: &SharedState, line_id: &str) -> Result<Project, String> {
    let settings = shared.settings.lock().unwrap().clone();

    let (provider_id, voice_id, tts_text, style, audio_dir, take_num) = {
        let p = shared.project.lock().unwrap();
        let line = p
            .lines
            .iter()
            .find(|l| l.id == line_id)
            .ok_or_else(|| format!("找不到台詞 {line_id}"))?;
        let track = p
            .tracks
            .iter()
            .find(|t| t.id == line.track_id)
            .ok_or_else(|| "找不到對應軌道".to_string())?;
        let track_provider = track
            .tts_provider
            .as_deref()
            .unwrap_or(&settings.tts_provider)
            .to_string();
        custom_tts::validate_provider(&settings, &track_provider)?;
        let vid = if track_provider.starts_with("custom:") {
            custom_tts::resolve(&settings, &track_provider)?;
            track.custom_voice_id.clone().filter(|id| !id.trim().is_empty())
                .ok_or_else(|| "Choose a custom engine voice ID for this track".to_string())?
        } else if track_provider == "seed" {
            track
                .seed_voice_id
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "zh_female_vv_uranus_bigtts".to_string())
        } else if track_provider == "fish" {
            track
                .fish_voice_id
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "default".to_string())
        } else if track_provider == "elevenlabs" {
            track
                .elevenlabs_voice_id
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "EXAVITQu4vr4xnSDxMaL".to_string())
        } else {
            track
                .voice_id
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "Kore".to_string())
        };
        (
            track_provider,
            vid,
            line.tts_text.clone(),
            line.style.clone(),
            PathBuf::from(&p.project_dir).join("audio"),
            line.takes.len() + 1,
        )
    };

    if provider_id == "seed" {
        if settings.seed_api_key.trim().is_empty() {
            return Err("請先於偏好設定填入 Seed TTS 3.0 API Key".to_string());
        }
    } else if provider_id == "fish" {
        if settings.fish_api_key.trim().is_empty() {
            return Err("請先於偏好設定填入 Fish Audio API Key".to_string());
        }
    } else if provider_id == "elevenlabs" {
        if settings.elevenlabs_api_key.trim().is_empty() {
            return Err("請先於偏好設定填入 ElevenLabs API Key".to_string());
        }
    } else if !provider_id.starts_with("custom:") && settings.api_key.trim().is_empty() {
        return Err("請先於設定頁填入 GEMINI_API_KEY".to_string());
    }

    std::fs::create_dir_all(&audio_dir).map_err(|e| e.to_string())?;
    let take_id = format!("take-{}", uuid::Uuid::new_v4());
    let out_wav = audio_dir.join(format!("{line_id}_t{take_num}_{}.wav", &take_id[5..11]));
    let out_str = out_wav.to_string_lossy().to_string();

    if provider_id.starts_with("custom:") {
        let engine = custom_tts::resolve(&settings, &provider_id)?;
        custom_tts::synthesize_wav(engine, &voice_id, &tts_text, &out_str).await?;
    } else if provider_id == "seed" {
        seed_tts::synthesize_seed_wav(
            &settings.seed_api_key,
            &settings.seed_app_id,
            &settings.seed_region,
            &settings.seed_resource_id,
            &voice_id,
            &tts_text,
            &style,
            &out_str,
        )
        .await?;
    } else if provider_id == "fish" {
        fish_tts::synthesize_fish_wav(
            &settings.fish_api_key,
            &settings.fish_model,
            &voice_id,
            &tts_text,
            &out_str,
        )
        .await?;
    } else if provider_id == "elevenlabs" {
        elevenlabs::synthesize_elevenlabs_wav(
            &settings.elevenlabs_api_key,
            &settings.elevenlabs_model,
            &voice_id,
            &tts_text,
            settings.elevenlabs_stability,
            settings.elevenlabs_similarity,
            settings.elevenlabs_style,
            settings.elevenlabs_speed,
            &out_str,
        )
        .await?;
    } else {
        gemini::synthesize_line_wav(
            &settings.api_key,
            &settings.tts_model,
            &voice_id,
            &tts_text,
            &style,
            &out_str,
        )
        .await?;
    }
    let out_for_analyze = out_str.clone();
    let (dur, peaks) = tokio::task::spawn_blocking(move || audio::analyze_wav(&out_for_analyze, 64))
        .await
        .map_err(|e| format!("音訊分析任務異常: {e}"))??;

    let take = AudioTake {
        id: take_id.clone(),
        label: if provider_id.starts_with("custom:") {
            format!("Take {take_num} · {}", custom_tts::resolve(&settings, &provider_id)?.name)
        } else if provider_id == "seed" {
            format!("Take {take_num} · Seed 3.0")
        } else if provider_id == "fish" {
            format!("Take {take_num} · Fish S3")
        } else if provider_id == "elevenlabs" {
            format!("Take {take_num} · ElevenLabs")
        } else {
            format!("Take {take_num} · Gemini")
        },
        file_path: out_str,
        duration_sec: dur,
        peaks,
        style_used: style,
        tts_text_used: tts_text,
        created_at: format!("{take_num}"),
        engine: Some(provider_id),
    };

    let updated = {
        let mut p = shared.project.lock().unwrap();
        if let Some(line) = p.lines.iter_mut().find(|l| l.id == line_id) {
            line.takes.push(take);
            line.active_take_id = Some(take_id);
        }
        storage::restagger_voice_clips(&mut p);
        storage::save_project(&p)?;
        p.clone()
    };
    shared.emit_project();
    Ok(updated)
}

#[tauri::command]
async fn generate_line_audio(
    state: State<'_, SharedState>,
    line_id: String,
) -> Result<Project, String> {
    run_generate_line(&state, &line_id).await
}

pub(crate) struct BatchGenerateOutcome {
    pub(crate) project: Project,
    pub(crate) total_targeted: usize,
    pub(crate) succeeded: usize,
    pub(crate) failures: Vec<(String, String)>,
}

/// Generates all targeted lines with bounded concurrency (3 parallel workers) and
/// per-line fault isolation so a single transient API timeout never aborts the whole batch.
pub(crate) async fn run_generate_all_lines(
    shared: &SharedState,
    only_missing: bool,
) -> BatchGenerateOutcome {
    const MAX_CONCURRENCY: usize = 3;
    let ids: Vec<String> = {
        let p = shared.project.lock().unwrap();
        p.lines
            .iter()
            .filter(|l| !only_missing || l.takes.is_empty())
            .map(|l| l.id.clone())
            .collect()
    };
    let total_targeted = ids.len();
    if total_targeted == 0 {
        return BatchGenerateOutcome {
            project: shared.project.lock().unwrap().clone(),
            total_targeted: 0,
            succeeded: 0,
            failures: Vec::new(),
        };
    }

    let sem = Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENCY));
    let mut join_set = tokio::task::JoinSet::new();
    for id in ids {
        let st = shared.clone();
        let sem_clone = Arc::clone(&sem);
        join_set.spawn(async move {
            let _permit = sem_clone
                .acquire_owned()
                .await
                .map_err(|e| (id.clone(), format!("並行排程異常: {e}")))?;
            match run_generate_line(&st, &id).await {
                Ok(_) => Ok(id),
                Err(e) => Err((id, e)),
            }
        });
    }

    let mut succeeded = 0usize;
    let mut failures = Vec::new();
    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(_)) => succeeded += 1,
            Ok(Err((lid, err))) => failures.push((lid, err)),
            Err(join_err) => failures.push(("unknown".to_string(), format!("任務異常中止: {join_err}"))),
        }
    }

    let project = shared.project.lock().unwrap().clone();
    BatchGenerateOutcome {
        project,
        total_targeted,
        succeeded,
        failures,
    }
}

#[tauri::command]
async fn generate_all_lines(
    state: State<'_, SharedState>,
    only_missing: bool,
) -> Result<Project, String> {
    let outcome = run_generate_all_lines(&state, only_missing).await;
    if outcome.failures.is_empty() {
        return Ok(outcome.project);
    }
    let sample = &outcome.failures[0].1;
    if outcome.succeeded == 0 {
        return Err(sample.clone());
    }
    Err(format!(
        "已完成 {}/{} 句，{} 句失敗（已完成句子已自動保留；首個錯誤：{}）",
        outcome.succeeded,
        outcome.total_targeted,
        outcome.failures.len(),
        sample
    ))
}

#[tauri::command]
fn restagger_timeline(state: State<'_, SharedState>, gap_sec: f64) -> Result<Project, String> {
    let mut p = state.project.lock().unwrap();
    p.default_gap_sec = gap_sec;
    storage::restagger_voice_clips(&mut p);
    storage::save_project(&p)?;
    Ok(p.clone())
}

#[tauri::command]
fn split_clip(
    state: State<'_, SharedState>,
    clip_id: String,
    split_at_sec: f64,
) -> Result<Project, String> {
    let mut p = state.project.lock().unwrap();
    storage::split_clip_at(&mut p, &clip_id, split_at_sec)?;
    storage::save_project(&p)?;
    Ok(p.clone())
}

#[tauri::command]
fn add_local_audio_clip(
    state: State<'_, SharedState>,
    track_id: String,
    source_path: String,
    start_sec: f64,
    label_override: Option<String>,
) -> Result<Project, String> {
    let mut p = state.project.lock().unwrap();
    let audio_dir = PathBuf::from(&p.project_dir).join("audio");
    std::fs::create_dir_all(&audio_dir).map_err(|e| e.to_string())?;
    let cid = format!("clip-{}", uuid::Uuid::new_v4());
    let dest = audio_dir.join(format!("{cid}.wav"));
    let dest_str = dest.to_string_lossy().to_string();
    let (dur, peaks) = audio::probe_and_prepare_audio(&source_path, &dest_str)?;
    let label = label_override.unwrap_or_else(|| {
        PathBuf::from(&source_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Audio Clip")
            .to_string()
    });
    p.clips.push(TimelineClip {
        id: cid,
        track_id,
        line_id: None,
        label,
        display_text: String::new(),
        file_path: dest_str,
        start_sec: start_sec.max(0.0),
        source_duration_sec: dur,
        trim_start_sec: 0.0,
        trim_end_sec: 0.0,
        gain: 1.0,
        speed: 1.0,
        fade_in_sec: 0.25,
        fade_out_sec: 0.8,
        peaks,
    });
    storage::save_project(&p)?;
    Ok(p.clone())
}

#[tauri::command]
fn list_builtin_sounds() -> Vec<SoundAsset> {
    soundlib::ensure_builtin_sounds()
}

#[tauri::command]
async fn prepare_sound_preview(asset: SoundAsset) -> Result<String, String> {
    if let Some(lp) = asset.local_path {
        if PathBuf::from(&lp).exists() {
            return Ok(lp);
        }
        return soundlib::materialize_builtin_sound(&asset.id);
    }
    if let Some(url) = asset.preview_url {
        return soundlib::download_sound_to_cache(&asset.id, &url).await;
    }
    Err("音效來源路徑無效".to_string())
}

#[tauri::command]
async fn browse_jp_sounds(category: String, query: String) -> Result<Vec<SoundAsset>, String> {
    soundlib::browse_jp_soundeffect_lab(&category, &query).await
}

#[tauri::command]
async fn search_mixkit_sounds(kind: String, query: String) -> Result<Vec<SoundAsset>, String> {
    soundlib::search_mixkit_sounds(&kind, &query).await
}

#[tauri::command]
async fn search_unminus_sounds(query: String) -> Result<Vec<SoundAsset>, String> {
    soundlib::search_unminus(&query).await
}

#[tauri::command]
async fn search_openverse_sounds(query: String, category: String) -> Result<Vec<SoundAsset>, String> {
    soundlib::search_openverse(&query, &category).await
}

#[tauri::command]
async fn search_online_sounds(
    state: State<'_, SharedState>,
    query: String,
) -> Result<Vec<SoundAsset>, String> {
    let key = state.settings.lock().unwrap().freesound_api_key.clone();
    soundlib::search_freesound(&key, &query).await
}

#[tauri::command]
async fn insert_sound_asset(
    state: State<'_, SharedState>,
    asset: SoundAsset,
    track_id: String,
    start_sec: f64,
) -> Result<Project, String> {
    let local_source = if let Some(lp) = asset.local_path {
        if PathBuf::from(&lp).exists() {
            lp
        } else {
            soundlib::materialize_builtin_sound(&asset.id)?
        }
    } else if let Some(url) = asset.preview_url {
        soundlib::download_sound_to_cache(&asset.id, &url).await?
    } else {
        return Err("音效來源路徑無效".to_string());
    };
    add_local_audio_clip(state, track_id, local_source, start_sec, Some(asset.name))
}

pub(crate) async fn run_ai_music_generation(
    gemini_api_key: &str,
    elevenlabs_api_key: &str,
    model: &str,
    prompt: &str,
    title: Option<&str>,
    instrumental: bool,
    duration_sec: Option<f64>,
) -> Result<SoundAsset, String> {
    let trimmed_model = model.trim();
    let is_elevenlabs_music = trimmed_model.starts_with("elevenlabs_music")
        || trimmed_model == "music_v2"
        || trimmed_model == "music_v1";
    let model_id = if is_elevenlabs_music {
        "ElevenLabs Music"
    } else {
        match trimmed_model {
            "lyria-4" => "lyria-4",
            "lyria-3.5" | "lyria-3-pro-preview" => "lyria-3.5",
            _ => "lyria-3-clip-preview",
        }
    };
    let id = format!("ai-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    let out_path = soundlib::ai_music_dir().join(format!("{id}.mp3"));
    let out_str = out_path.to_string_lossy().to_string();

    let dur = if is_elevenlabs_music {
        elevenlabs::generate_elevenlabs_music(
            elevenlabs_api_key,
            trimmed_model,
            prompt,
            instrumental,
            duration_sec,
            &out_str,
        )
        .await?
    } else {
        gemini::generate_lyria_music(
            gemini_api_key,
            model_id,
            prompt,
            instrumental,
            duration_sec,
            &out_str,
        )
        .await?
    };

    let display_name = match title.map(str::trim).filter(|s| !s.is_empty()) {
        Some(t) => t.to_string(),
        None => {
            let clean: String = prompt.trim().chars().take(36).collect();
            if prompt.trim().chars().count() > 36 {
                format!("{clean}…")
            } else {
                clean
            }
        }
    };

    let created_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default();

    let rec = soundlib::AiMusicRecord {
        id,
        name: display_name,
        prompt: prompt.trim().to_string(),
        model: model_id.to_string(),
        duration_sec: dur,
        file_path: out_str,
        created_at,
    };
    soundlib::save_ai_music_record(rec)
}

#[tauri::command]
fn list_ai_music() -> Vec<SoundAsset> {
    soundlib::list_ai_music()
}

#[tauri::command]
async fn generate_ai_music(
    state: State<'_, SharedState>,
    prompt: String,
    model: Option<String>,
    title: Option<String>,
    instrumental: Option<bool>,
    duration_sec: Option<f64>,
) -> Result<SoundAsset, String> {
    let (gemini_key, el_key) = {
        let s = state.settings.lock().unwrap();
        (s.api_key.clone(), s.elevenlabs_api_key.clone())
    };
    run_ai_music_generation(
        &gemini_key,
        &el_key,
        model.as_deref().unwrap_or("lyria-3-clip-preview"),
        &prompt,
        title.as_deref(),
        instrumental.unwrap_or(true),
        duration_sec,
    )
    .await
}

#[tauri::command]
fn rename_ai_music(id: String, new_name: String) -> Result<SoundAsset, String> {
    soundlib::rename_ai_music(&id, &new_name)
}

#[tauri::command]
fn delete_ai_music(id: String) -> Result<(), String> {
    soundlib::delete_ai_music(&id)
}

#[tauri::command]
async fn translate_project(
    state: tauri::State<'_, SharedState>,
    project_dir: Option<String>,
    target_language_code: String,
    target_language_name: String,
    new_name: Option<String>,
    keep_bgm_sfx: Option<bool>,
    auto_generate_tts: Option<bool>,
) -> Result<Project, String> {
    translate_project_core(
        state.inner(),
        project_dir,
        target_language_code,
        target_language_name,
        new_name,
        keep_bgm_sfx.unwrap_or(true),
        auto_generate_tts.unwrap_or(false),
    )
    .await
}

pub(crate) async fn translate_project_core(
    st: &SharedState,
    project_dir: Option<String>,
    target_language_code: String,
    target_language_name: String,
    new_name: Option<String>,
    keep_bgm_sfx: bool,
    auto_generate_tts: bool,
) -> Result<Project, String> {
    let source = if let Some(dir) = project_dir.filter(|s| !s.trim().is_empty()) {
        storage::load_project_from_dir(&dir)?
    } else {
        st.project.lock().unwrap().clone()
    };

    let settings = st.settings.lock().unwrap().clone();
    if settings.api_key.trim().is_empty() {
        return Err("請先在偏好設定填入 GEMINI_API_KEY".to_string());
    }

    let translated_items = gemini::translate_script_lines(
        &settings.api_key,
        &target_language_name,
        &target_language_code,
        &source.lines,
    )
    .await?;

    let tr_map: std::collections::HashMap<String, gemini::TranslatedLineItem> = translated_items
        .into_iter()
        .map(|it| (it.id.clone(), it))
        .collect();

    let new_id = format!("proj-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    let new_dir = storage::app_support_dir().join("projects").join(&new_id);
    let new_audio_dir = new_dir.join("audio");
    std::fs::create_dir_all(&new_audio_dir).map_err(|e| e.to_string())?;

    let short_tag = target_language_code
        .split('-')
        .next()
        .unwrap_or("TR")
        .to_uppercase();
    let final_name = new_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{} [{}]", source.name, short_tag));

    let next_tracks = if keep_bgm_sfx {
        source.tracks.clone()
    } else {
        source
            .tracks
            .iter()
            .filter(|t| t.kind == "speaker")
            .cloned()
            .collect()
    };

    let next_lines: Vec<models::ScriptLine> = source
        .lines
        .iter()
        .map(|l| {
            let mut nl = l.clone();
            if let Some(tr) = tr_map.get(&l.id) {
                nl.display_text = tr.display_text.clone();
                nl.tts_text = tr.tts_text.clone();
                if !tr.style.trim().is_empty() {
                    nl.style = tr.style.clone();
                }
            }
            nl.takes = Vec::new();
            nl.active_take_id = None;
            nl
        })
        .collect();

    // Preserve BGM / SFX clips cleanly, copying project-local audio files so the new project is self-contained
    let mut next_clips: Vec<models::TimelineClip> = Vec::new();
    if keep_bgm_sfx {
        let old_dir = std::path::PathBuf::from(&source.project_dir);
        for clip in &source.clips {
            if clip.line_id.is_some() {
                continue;
            }
            let mut nc = clip.clone();
            let src_path = std::path::PathBuf::from(&clip.file_path);
            if src_path.starts_with(&old_dir) && src_path.exists() {
                if let Some(fname) = src_path.file_name() {
                    let dest = new_audio_dir.join(fname);
                    if std::fs::copy(&src_path, &dest).is_ok() {
                        nc.file_path = dest.to_string_lossy().to_string();
                    }
                }
            }
            next_clips.push(nc);
        }
    }

    let mut new_project = Project {
        id: new_id,
        name: final_name,
        project_dir: new_dir.to_string_lossy().to_string(),
        default_gap_sec: source.default_gap_sec,
        ripple_edit: source.ripple_edit,
        tracks: next_tracks,
        lines: next_lines,
        clips: next_clips,
        cover_image_path: source.cover_image_path.clone(),
        meta_title: source.meta_title.clone(),
        meta_artist: source.meta_artist.clone(),
        meta_album: source.meta_album.clone(),
        meta_album_artist: source.meta_album_artist.clone(),
        meta_genre: source.meta_genre.clone(),
        meta_year: source.meta_year.clone(),
        meta_track: source.meta_track.clone(),
        meta_comment: source.meta_comment.clone(),
    };

    storage::save_project(&new_project)?;
    {
        let mut p = st.project.lock().unwrap();
        *p = new_project.clone();
    }
    st.emit_project();

    if auto_generate_tts && !new_project.lines.is_empty() {
        let line_ids: Vec<String> = new_project.lines.iter().map(|l| l.id.clone()).collect();
        for lid in line_ids {
            let _ = run_generate_line(st, &lid).await?;
        }
        new_project = st.project.lock().unwrap().clone();
    }

    Ok(new_project)
}

#[tauri::command]
fn trim_clip_silence(
    state: State<'_, SharedState>,
    clip_id: Option<String>,
    threshold_db: Option<f64>,
    pad_sec: Option<f64>,
) -> Result<Project, String> {
    let thresh = threshold_db.unwrap_or(-38.0);
    let pad = pad_sec.unwrap_or(0.05);
    let mut p = state.project.lock().unwrap();
    let speaker_ids: std::collections::HashSet<String> = p
        .tracks
        .iter()
        .filter(|t| t.kind == "speaker")
        .map(|t| t.id.clone())
        .collect();
    for c in &mut p.clips {
        let should_trim = match &clip_id {
            Some(cid) => c.id == *cid,
            None => speaker_ids.contains(&c.track_id),
        };
        if !should_trim {
            continue;
        }
        if let Ok((ts, te)) = audio::detect_clip_silence_trim(&c.file_path, thresh, pad) {
            c.trim_start_sec = ts;
            c.trim_end_sec = te;
        }
    }
    storage::save_project(&p)?;
    Ok(p.clone())
}

#[tauri::command]
fn auto_duck_bgm(
    state: State<'_, SharedState>,
    duck_gain: Option<f64>,
    normal_gain: Option<f64>,
    fade_sec: Option<f64>,
    merge_gap_sec: Option<f64>,
) -> Result<Project, String> {
    let mut p = state.project.lock().unwrap();
    audio::apply_auto_ducking(
        &mut p,
        duck_gain.unwrap_or(0.22),
        normal_gain.unwrap_or(0.65),
        fade_sec.unwrap_or(0.35),
        merge_gap_sec.unwrap_or(0.9),
    );
    storage::save_project(&p)?;
    Ok(p.clone())
}

#[tauri::command]
async fn export_master(state: State<'_, SharedState>, req: ExportRequest) -> Result<ExportResult, String> {
    let p = state.project.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || audio::export_project(&p, &req))
        .await
        .map_err(|e| format!("匯出母帶任務異常: {e}"))?
}

// ---------- Software Update Check & System Helpers ----------

fn parse_semver(v: &str) -> (u32, u32, u32) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let parts: Vec<u32> = clean
        .split('.')
        .map(|p| {
            p.chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .unwrap_or(0)
        })
        .collect();
    (
        parts.first().copied().unwrap_or(0),
        parts.get(1).copied().unwrap_or(0),
        parts.get(2).copied().unwrap_or(0),
    )
}

pub(crate) async fn run_update_check(feed_url: &str) -> UpdateCheckResult {
    let raw_url = feed_url.trim();
    let url = if raw_url.is_empty() || raw_url.contains("heliovox-studio/HelioVox") {
        "https://api.github.com/repos/joyce5438/HelioVox/releases/latest"
    } else {
        raw_url
    };

    let client = crate::http::client();

    let resp = client
        .get(url)
        .header("User-Agent", format!("HelioVox/{APP_VERSION}"))
        .header("Accept", "application/vnd.github+json, application/json")
        .send()
        .await;

    let Ok(r) = resp else {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            update_available: false,
            release_notes: String::new(),
            download_url: String::new(),
            status_message: format!("目前為 v{APP_VERSION}（無法連線至更新伺服器，請檢查網路或更新網址）"),
        };
    };

    if !r.status().is_success() {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            update_available: false,
            release_notes: "當你正式發佈第一個 GitHub Release（例如 tag v1.6.0 並附上 .dmg / .exe）後，所有用戶點選「檢查更新」即可自動偵測並一鍵下載新版。".to_string(),
            download_url: String::new(),
            status_message: format!("目前已是最新版本 v{APP_VERSION}（尚未偵測到遠端公開 Release）"),
        };
    }

    let Ok(val) = r.json::<Value>().await else {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            update_available: false,
            release_notes: String::new(),
            download_url: String::new(),
            status_message: format!("目前為 v{APP_VERSION}（更新來源回傳格式無法解析）"),
        };
    };

    let raw_latest = val
        .get("tag_name")
        .or_else(|| val.get("version"))
        .and_then(|v| v.as_str())
        .unwrap_or(APP_VERSION);
    let latest_clean = raw_latest.trim().trim_start_matches('v').trim_start_matches('V');
    let update_available = parse_semver(latest_clean) > parse_semver(APP_VERSION);

    let notes = val
        .get("body")
        .or_else(|| val.get("release_notes"))
        .or_else(|| val.get("notes"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let download_url = val
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|arr| {
            #[cfg(target_os = "windows")]
            let asset = ["-setup.exe", ".exe", ".msi", ".zip"].iter().find_map(|suffix| {
                arr.iter().find(|x| x.get("name").and_then(|n| n.as_str())
                    .map(|s| s.to_ascii_lowercase().ends_with(suffix)).unwrap_or(false))
            });
            #[cfg(not(target_os = "windows"))]
            let asset = arr.iter().find(|x| {
                x.get("name").and_then(|n| n.as_str())
                    .map(|s| s.ends_with(".dmg") || s.ends_with(".zip") || s.ends_with(".tar.gz"))
                    .unwrap_or(false)
            });
            asset
                .and_then(|x| x.get("browser_download_url"))
                .and_then(|u| u.as_str())
        })
        .or_else(|| val.get("html_url").and_then(|u| u.as_str()))
        .or_else(|| val.get("download_url").and_then(|u| u.as_str()))
        .or_else(|| val.get("url").and_then(|u| u.as_str()))
        .unwrap_or("")
        .to_string();

    let status_message = if update_available {
        format!("發現新版本 v{latest_clean}！（目前為 v{APP_VERSION}）")
    } else {
        format!("目前已是最新版本 v{APP_VERSION}")
    };

    UpdateCheckResult {
        current_version: APP_VERSION.to_string(),
        latest_version: latest_clean.to_string(),
        update_available,
        release_notes: notes,
        download_url,
        status_message,
    }
}

#[tauri::command]
async fn check_for_updates(state: State<'_, SharedState>) -> Result<UpdateCheckResult, String> {
    let feed_url = state.settings.lock().unwrap().update_feed_url.clone();
    Ok(run_update_check(&feed_url).await)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("僅允許開啟 http/https 網址".to_string());
    }
    #[cfg(target_os = "macos")]
    let mut command = { let mut c = std::process::Command::new("open"); c.arg(trimmed); c };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = crate::audio::hidden_command("rundll32");
        c.args(["url.dll,FileProtocolHandler", trimmed]);
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let mut command = { let mut c = std::process::Command::new("xdg-open"); c.arg(trimmed); c };
    command.spawn()
        .map_err(|e| format!("開啟瀏覽器失敗: {e}"))?;
    Ok(())
}

#[tauri::command]
fn get_mcp_binary_path() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                for path in ["heliovox-mcp.exe", "bin/heliovox-mcp.exe", "resources/heliovox-mcp.exe"] {
                    let candidate = parent.join(path);
                    if candidate.exists() { return candidate.to_string_lossy().to_string(); }
                }
            }
        }
        "heliovox-mcp.exe".to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let sibling = parent.join("heliovox-mcp");
            if sibling.exists() {
                return sibling.to_string_lossy().to_string();
            }
        }
    }
    let app_bundle_path = PathBuf::from("/Applications/HelioVox.app/Contents/MacOS/heliovox-mcp");
    if app_bundle_path.exists() {
        return app_bundle_path.to_string_lossy().to_string();
    }
    "heliovox-mcp".to_string()
    }
}

// ---------- Local HTTP Live-Sync Bridge for MCP (127.0.0.1:17920) ----------

#[cfg(target_os = "macos")]
fn build_native_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    let about_item = MenuItemBuilder::with_id("open_about", "關於 HelioVox").build(app)?;
    let check_updates_item = MenuItemBuilder::with_id("check_updates", "檢查更新…").build(app)?;
    let settings_item = MenuItemBuilder::with_id("open_settings", "偏好設定…")
        .accelerator("CmdOrCtrl+,")
        .build(app)?;
    let app_sub = SubmenuBuilder::new(app, "HelioVox")
        .item(&about_item)
        .item(&check_updates_item)
        .separator()
        .item(&settings_item)
        .separator()
        .item(&PredefinedMenuItem::hide(app, Some("隱藏 HelioVox"))?)
        .item(&PredefinedMenuItem::quit(app, Some("結束 HelioVox"))?)
        .build()?;

    let new_proj = MenuItemBuilder::with_id("new_project", "新建專案…")
        .accelerator("CmdOrCtrl+N")
        .build(app)?;
    let open_proj = MenuItemBuilder::with_id("open_project", "專案大廳／開啟專案…")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;
    let close_proj = MenuItemBuilder::with_id("close_project", "關閉目前專案")
        .accelerator("CmdOrCtrl+W")
        .build(app)?;
    let save_proj = MenuItemBuilder::with_id("save_project", "儲存專案")
        .accelerator("CmdOrCtrl+S")
        .build(app)?;
    let import_script = MenuItemBuilder::with_id("import_script", "匯入腳本…")
        .accelerator("CmdOrCtrl+I")
        .build(app)?;
    let export_item = MenuItemBuilder::with_id("export_master", "匯出母帶與 SRT…")
        .accelerator("CmdOrCtrl+E")
        .build(app)?;

    let file_sub = SubmenuBuilder::new(app, "檔案")
        .item(&new_proj)
        .item(&open_proj)
        .item(&close_proj)
        .item(&save_proj)
        .separator()
        .item(&import_script)
        .item(&export_item)
        .build()?;

    let undo_item = MenuItemBuilder::with_id("undo", "復原")
        .accelerator("CmdOrCtrl+Z")
        .build(app)?;
    let redo_item = MenuItemBuilder::with_id("redo", "重做")
        .accelerator("CmdOrCtrl+Shift+Z")
        .build(app)?;
    let split_item = MenuItemBuilder::with_id("split_clip", "在播放頭分割片段")
        .accelerator("CmdOrCtrl+B")
        .build(app)?;
    let del_clip = MenuItemBuilder::with_id("delete_clip", "刪除選中片段")
        .accelerator("Backspace")
        .build(app)?;

    let edit_sub = SubmenuBuilder::new(app, "編輯")
        .item(&undo_item)
        .item(&redo_item)
        .separator()
        .item(&PredefinedMenuItem::cut(app, Some("剪下"))?)
        .item(&PredefinedMenuItem::copy(app, Some("拷貝"))?)
        .item(&PredefinedMenuItem::paste(app, Some("貼上"))?)
        .item(&PredefinedMenuItem::select_all(app, Some("全選"))?)
        .separator()
        .item(&split_item)
        .item(&del_clip)
        .build()?;

    let sounds_item = MenuItemBuilder::with_id("open_sounds", "音效與 BGM 庫…")
        .accelerator("CmdOrCtrl+K")
        .build(app)?;
    let voices_item = MenuItemBuilder::with_id("open_voices", "聲線庫…")
        .accelerator("CmdOrCtrl+L")
        .build(app)?;
    let toggle_theme = MenuItemBuilder::with_id("toggle_theme", "切換亮色／暗色模式")
        .accelerator("CmdOrCtrl+Shift+L")
        .build(app)?;
    let zoom_in = MenuItemBuilder::with_id("zoom_in", "放大時間軸")
        .accelerator("CmdOrCtrl+=")
        .build(app)?;
    let zoom_out = MenuItemBuilder::with_id("zoom_out", "縮小時間軸")
        .accelerator("CmdOrCtrl+-")
        .build(app)?;

    let view_sub = SubmenuBuilder::new(app, "檢視與媒體")
        .item(&sounds_item)
        .item(&voices_item)
        .separator()
        .item(&toggle_theme)
        .separator()
        .item(&zoom_in)
        .item(&zoom_out)
        .build()?;

    let play_toggle = MenuItemBuilder::with_id("toggle_play", "播放／暫停")
        .build(app)?;
    let jump_start = MenuItemBuilder::with_id("jump_start", "跳回時間軸開頭")
        .accelerator("CmdOrCtrl+Left")
        .build(app)?;

    let play_sub = SubmenuBuilder::new(app, "播放")
        .item(&play_toggle)
        .item(&jump_start)
        .build()?;

    MenuBuilder::new(app)
        .item(&app_sub)
        .item(&file_sub)
        .item(&edit_sub)
        .item(&view_sub)
        .item(&play_sub)
        .build()
}

fn main() {
    let shared = SharedState {
        project: Arc::new(Mutex::new(storage::default_project())),
        settings: Arc::new(Mutex::new(storage::load_settings())),
        voices: Arc::new(Mutex::new(storage::load_voices())),
        app_handle: Arc::new(Mutex::new(None)),
    };
    let bridge_state = shared.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(shared.clone())
        .setup(move |app| {
            *shared.app_handle.lock().unwrap() = Some(app.handle().clone());
            #[cfg(target_os = "macos")]
            {
                let menu = build_native_menu(app.handle())?;
                app.set_menu(menu)?;
                let handle = app.handle().clone();
                app.on_menu_event(move |_app, event| {
                    let _ = handle.emit("menu-action", event.id().0.as_str());
                });
            }
            tauri::async_runtime::spawn(async move {
                soundlib::ensure_builtin_sounds();
                mcp_bridge::start_mcp_http_bridge(bridge_state).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            preview_voice_enhance,
            get_project,
            update_project,
            list_projects,
            new_project,
            open_project,
            rename_project,
            delete_project,
            save_project_as,
            get_settings,
            update_settings,
            test_api_connection,
            test_seed_connection,
            list_seed_voices,
            test_fish_connection,
            list_fish_voices,
            sync_fish_voices,
            test_elevenlabs_connection,
            list_elevenlabs_voices,
            fetch_elevenlabs_my_voices,
            search_elevenlabs_shared_voices,
            check_for_updates,
            open_external_url,
            get_mcp_binary_path,
            list_voices,
            create_voice,
            sync_voices,
            audition_voice,
            custom_engine_test,
            custom_engine_voices,
            import_script_text,
            estimate_generation_cost,
            generate_line_audio,
            generate_all_lines,
            restagger_timeline,
            split_clip,
            add_local_audio_clip,
            list_builtin_sounds,
            prepare_sound_preview,
            browse_jp_sounds,
            search_mixkit_sounds,
            search_unminus_sounds,
            search_openverse_sounds,
            search_online_sounds,
            insert_sound_asset,
            list_ai_music,
            generate_ai_music,
            rename_ai_music,
            delete_ai_music,
            trim_clip_silence,
            auto_duck_bgm,
            translate_project,
            export_master,
        ])
        .run(tauri::generate_context!())
        .expect("error while running HelioVox");
}
