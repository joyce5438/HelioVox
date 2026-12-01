#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod gemini;
mod models;
mod soundlib;
mod storage;

use axum::{
    extract::State as AxumState,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use models::{
    AppSettings, AudioTake, CostEstimate, ExportRequest, ExportResult, Project, ProjectSummary,
    ScriptLine, SoundAsset, TimelineClip, Track, UpdateCheckResult, VoiceProfile,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::{AppHandle, Emitter, State};

const APP_VERSION: &str = "1.4.3";

#[derive(Clone)]
struct SharedState {
    project: Arc<Mutex<Project>>,
    settings: Arc<Mutex<AppSettings>>,
    voices: Arc<Mutex<Vec<VoiceProfile>>>,
    app_handle: Arc<Mutex<Option<AppHandle>>>,
}

impl SharedState {
    fn emit_project(&self) {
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
async fn audition_voice(
    state: State<'_, SharedState>,
    google_voice_id: String,
    sample_text: String,
) -> Result<String, String> {
    let (api_key, model) = {
        let s = state.settings.lock().unwrap();
        (s.api_key.clone(), s.tts_model.clone())
    };
    if api_key.trim().is_empty() {
        return Err("請先於設定頁填入 GEMINI_API_KEY".to_string());
    }
    let out_path = storage::app_support_dir()
        .join("voices")
        .join(format!("audition_{}.wav", uuid::Uuid::new_v4()));
    let out_str = out_path.to_string_lossy().to_string();
    gemini::synthesize_line_wav(
        &api_key,
        &model,
        &google_voice_id,
        &sample_text,
        "natural, warm, clear broadcast podcast host tone matching the language of the text",
        &out_str,
    )
    .await?;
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

async fn run_generate_line(shared: &SharedState, line_id: &str) -> Result<Project, String> {
    let (api_key, model) = {
        let s = shared.settings.lock().unwrap();
        (s.api_key.clone(), s.tts_model.clone())
    };
    if api_key.trim().is_empty() {
        return Err("請先於設定頁填入 GEMINI_API_KEY".to_string());
    }

    let (voice_id, tts_text, style, audio_dir, take_num) = {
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
        let vid = track
            .voice_id
            .clone()
            .unwrap_or_else(|| "Kore".to_string());
        (
            vid,
            line.tts_text.clone(),
            line.style.clone(),
            PathBuf::from(&p.project_dir).join("audio"),
            line.takes.len() + 1,
        )
    };

    std::fs::create_dir_all(&audio_dir).map_err(|e| e.to_string())?;
    let take_id = format!("take-{}", uuid::Uuid::new_v4());
    let out_wav = audio_dir.join(format!("{line_id}_t{take_num}_{}.wav", &take_id[5..11]));
    let out_str = out_wav.to_string_lossy().to_string();

    gemini::synthesize_line_wav(&api_key, &model, &voice_id, &tts_text, &style, &out_str).await?;
    let (dur, peaks) = audio::analyze_wav(&out_str, 64)?;

    let take = AudioTake {
        id: take_id.clone(),
        label: format!("Take {take_num}"),
        file_path: out_str,
        duration_sec: dur,
        peaks,
        style_used: style,
        tts_text_used: tts_text,
        created_at: format!("{take_num}"),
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

#[tauri::command]
async fn generate_all_lines(
    state: State<'_, SharedState>,
    only_missing: bool,
) -> Result<Project, String> {
    let ids: Vec<String> = {
        let p = state.project.lock().unwrap();
        p.lines
            .iter()
            .filter(|l| !only_missing || l.takes.is_empty())
            .map(|l| l.id.clone())
            .collect()
    };
    for id in ids {
        run_generate_line(&state, &id).await?;
    }
    Ok(state.project.lock().unwrap().clone())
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

async fn run_ai_music_generation(
    api_key: &str,
    model: &str,
    prompt: &str,
    title: Option<&str>,
    instrumental: bool,
    duration_sec: Option<f64>,
) -> Result<SoundAsset, String> {
    let model_id = match model.trim() {
        "lyria-3.5" | "lyria-3-pro-preview" => "lyria-3.5",
        _ => "lyria-3-clip-preview",
    };
    let id = format!("ai-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    let out_path = soundlib::ai_music_dir().join(format!("{id}.mp3"));
    let out_str = out_path.to_string_lossy().to_string();

    let dur = gemini::generate_lyria_music(
        api_key,
        model_id,
        prompt,
        instrumental,
        duration_sec,
        &out_str,
    )
    .await?;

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
    let api_key = state.settings.lock().unwrap().api_key.clone();
    run_ai_music_generation(
        &api_key,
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
fn export_master(state: State<'_, SharedState>, req: ExportRequest) -> Result<ExportResult, String> {
    let p = state.project.lock().unwrap();
    audio::export_project(&p, &req)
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

async fn run_update_check(feed_url: &str) -> UpdateCheckResult {
    let url = feed_url.trim();
    if url.is_empty() {
        return UpdateCheckResult {
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            update_available: false,
            release_notes: String::new(),
            download_url: String::new(),
            status_message: "尚未設定更新來源網址（請於偏好設定 → 軟體更新填入 GitHub Releases API 或自訂 JSON 網址）".to_string(),
        };
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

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
            release_notes: "當你正式發佈第一個 GitHub Release（例如 tag v1.2.0 並附上 .dmg/.app.tar.gz）後，所有用戶點選「檢查更新」即可自動偵測並一鍵下載新版。".to_string(),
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
            arr.iter()
                .find(|x| {
                    x.get("name")
                        .and_then(|n| n.as_str())
                        .map(|s| s.ends_with(".dmg") || s.ends_with(".zip") || s.ends_with(".tar.gz"))
                        .unwrap_or(false)
                })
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
    std::process::Command::new("open")
        .arg(trimmed)
        .spawn()
        .map_err(|e| format!("開啟瀏覽器失敗: {e}"))?;
    Ok(())
}

#[tauri::command]
fn get_mcp_binary_path() -> String {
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

// ---------- Local HTTP Live-Sync Bridge for MCP (127.0.0.1:17920) ----------

fn check_mcp_access(
    st: &SharedState,
    headers: &HeaderMap,
) -> Result<(), (StatusCode, Json<Value>)> {
    let settings = st.settings.lock().unwrap().clone();
    if !settings.mcp_enabled {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "ok": false,
                "error": "MCP 伺服器已在 HelioVox 偏好設定中停用，請開啟「偏好設定 → MCP 協作與 AI 連接」啟用。"
            })),
        ));
    }
    let expected = settings.mcp_api_token.trim();
    if !expected.is_empty() {
        let bearer = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(|s| s.trim());
        let custom = headers
            .get("x-heliovox-token")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim());
        if bearer != Some(expected) && custom != Some(expected) {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "ok": false,
                    "error": "MCP 金鑰驗證失敗：請確認 HELIOVOX_TOKEN 與 HelioVox 偏好設定中的 MCP 金鑰一致。"
                })),
            ));
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct McpProjectNameReq {
    name: String,
}

#[derive(Deserialize)]
struct McpProjectDirReq {
    project_dir: String,
}

#[derive(Deserialize)]
struct McpProjectMetaReq {
    name: Option<String>,
    default_gap_sec: Option<f64>,
    ripple_edit: Option<bool>,
}

#[derive(Deserialize)]
struct McpSettingsPatchReq {
    tts_model: Option<String>,
    default_gap_sec: Option<f64>,
    theme: Option<String>,
    locale: Option<String>,
    freesound_api_key: Option<String>,
    update_feed_url: Option<String>,
}

#[derive(Deserialize)]
struct McpImportReq {
    raw_text: String,
    mode: Option<String>,
}

#[derive(Deserialize)]
struct McpTrackAddReq {
    name: String,
    kind: String,
    voice_id: Option<String>,
    color: Option<String>,
}

#[derive(Deserialize)]
struct McpTrackUpdateReq {
    track_id: String,
    name: Option<String>,
    voice_id: Option<String>,
    color: Option<String>,
    volume: Option<f64>,
    speed: Option<f64>,
    muted: Option<bool>,
    solo: Option<bool>,
}

#[derive(Deserialize)]
struct McpTrackDeleteReq {
    track_id: String,
}

#[derive(Deserialize)]
struct McpLineAddReq {
    track_id: Option<String>,
    speaker_name: Option<String>,
    scene: Option<String>,
    display_text: String,
    tts_text: Option<String>,
    style: Option<String>,
}

#[derive(Deserialize)]
struct McpLineUpdateReq {
    line_id: String,
    track_id: Option<String>,
    speaker_name: Option<String>,
    scene: Option<String>,
    display_text: Option<String>,
    tts_text: Option<String>,
    style: Option<String>,
}

#[derive(Deserialize)]
struct McpLineDeleteReq {
    line_id: String,
}

#[derive(Deserialize)]
struct McpSelectTakeReq {
    line_id: String,
    take_id: String,
}

#[derive(Deserialize)]
struct McpClipMoveReq {
    clip_id: String,
    start_sec: f64,
    ripple: Option<bool>,
}

#[derive(Deserialize)]
struct McpClipUpdateReq {
    clip_id: String,
    label: Option<String>,
    trim_start_sec: Option<f64>,
    trim_end_sec: Option<f64>,
    gain: Option<f64>,
    speed: Option<f64>,
    fade_in_sec: Option<f64>,
    fade_out_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpClipSplitReq {
    clip_id: String,
    split_at_sec: f64,
}

#[derive(Deserialize)]
struct McpClipDeleteReq {
    clip_id: String,
}

#[derive(Deserialize)]
struct McpLocalClipReq {
    track_id: String,
    file_path: String,
    start_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpRestaggerReq {
    gap_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpGenerateLineReq {
    line_id: String,
}

#[derive(Deserialize)]
struct McpGenerateAllReq {
    only_missing: Option<bool>,
}

#[derive(Deserialize)]
struct McpEstimateReq {
    line_ids: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct McpVoiceCreateReq {
    display_name: String,
    language_code: Option<String>,
    source_audio_path: String,
    consent_audio_path: String,
}

#[derive(Deserialize)]
struct McpVoiceAuditionReq {
    voice_id: String,
    sample_text: String,
}

#[derive(Deserialize)]
struct McpSoundSearchReq {
    query: String,
}

#[derive(Deserialize)]
struct McpOpenverseSearchReq {
    query: Option<String>,
    category: Option<String>,
}

#[derive(Deserialize)]
struct McpSoundInsertReq {
    asset: SoundAsset,
    track_id: String,
    start_sec: f64,
}

#[derive(Deserialize)]
struct McpAiMusicGenerateReq {
    prompt: String,
    model: Option<String>,
    title: Option<String>,
    instrumental: Option<bool>,
    duration_sec: Option<f64>,
    track_id: Option<String>,
    start_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpAiMusicRenameReq {
    id: String,
    new_name: String,
}

#[derive(Deserialize)]
struct McpAiMusicDeleteReq {
    id: String,
}

fn capabilities_payload() -> Value {
    json!({
        "app": "HelioVox",
        "version": APP_VERSION,
        "description": "原生 macOS 多軌 AI 語音與 Podcast 廣播製作工作室 (Native macOS Multi-Track AI Voice & Podcast Broadcast Studio)",
        "dual_text_architecture": {
            "display_text": "原文字幕（匯出 .srt 用，保持正確漢字與標點，不放發音標籤）",
            "tts_text": "送給 Google Gemini 3.8 Flash TTS 的發音稿（可插入官方 <...> 瞬間動作標籤與發音替換字）",
            "style": "導演語氣（控制整句話的情緒、節奏、口吻，例如：溫暖微笑、新聞播報、神秘低語）"
        },
        "official_gemini_inline_tags": {
            "laughter": ["<chuckle>", "<laugh>", "<giggle>", "<snicker>", "<cheer>"],
            "pauses_and_breath": ["<short pause>", "<long pause>", "<breath>", "<heavy breath>", "<exhales>", "<sigh>", "<phew>", "<yawn>"],
            "emotional_reactions": ["<gasp>", "<tsk>", "<pff>", "<groan>", "<grunt>", "<cry>"],
            "throat_and_volume": ["<cough>", "<throat clearing>", "<sniff>", "<sneeze>", "<whisper>", "<shout>"]
        },
        "recommended_workflow": [
            "1. Call heliovox_project_get or heliovox_projects_list / heliovox_project_new to inspect or create a project.",
            "2. Call heliovox_voice_list to inspect all 30 Gemini prebuilt voices & replicated voices.",
            "3. Call heliovox_script_import (mode='both') to import 'Speaker: text' script; tracks are auto-created.",
            "4. Call heliovox_track_update to assign voices, colors, and volume/mute/solo.",
            "5. Call heliovox_line_update to polish tts_text (adding official inline tags) and style (director mood) while keeping display_text clean for SRT.",
            "6. Call heliovox_tts_estimate before batch generation, then heliovox_tts_generate_line or heliovox_tts_generate_all.",
            "7. Optionally search free BGM/SFX with heliovox_sounds_builtin or heliovox_sounds_search_archive (no API key required!) and insert via heliovox_sounds_insert.",
            "8. Fine-tune timing/volume/fades with heliovox_clip_move, heliovox_clip_update, heliovox_clip_split, heliovox_timeline_restagger.",
            "9. Export final master audio + aligned SRT + stems via heliovox_export_master."
        ]
    })
}

async fn start_mcp_http_bridge(shared: SharedState) {
    let port = shared.settings.lock().unwrap().mcp_port;
    let app = Router::new()
        .route(
            "/health",
            get(|AxumState(st): AxumState<SharedState>| async move {
                let s = st.settings.lock().unwrap().clone();
                Json(json!({
                    "app": "heliovox",
                    "version": APP_VERSION,
                    "mcp_enabled": s.mcp_enabled,
                    "auth_required": !s.mcp_api_token.trim().is_empty(),
                    "port": s.mcp_port
                }))
            }),
        )
        .route(
            "/api/capabilities",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                (StatusCode::OK, Json(capabilities_payload()))
            }),
        )
        // --- Projects ---
        .route(
            "/api/projects",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                (StatusCode::OK, Json(json!(storage::list_projects())))
            }),
        )
        .route(
            "/api/project",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                (StatusCode::OK, Json(json!(st.project.lock().unwrap().clone())))
            }),
        )
        .route(
            "/api/project/new",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpProjectNameReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match storage::create_blank_project(&req.name) {
                    Ok(p) => {
                        *st.project.lock().unwrap() = p.clone();
                        st.emit_project();
                        (StatusCode::OK, Json(json!({"ok": true, "project": p})))
                    }
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/project/open",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpProjectDirReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match storage::load_project_from_dir(&req.project_dir) {
                    Ok(p) => {
                        *st.project.lock().unwrap() = p.clone();
                        st.emit_project();
                        (StatusCode::OK, Json(json!({"ok": true, "project": p})))
                    }
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/project/delete",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpProjectDirReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match storage::delete_project_dir(&req.project_dir) {
                    Ok(()) => (StatusCode::OK, Json(json!({"ok": true}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/project/update_meta",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpProjectMetaReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                if let Some(n) = req.name {
                    p.name = n;
                }
                if let Some(g) = req.default_gap_sec {
                    p.default_gap_sec = g;
                }
                if let Some(r) = req.ripple_edit {
                    p.ripple_edit = r;
                }
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "project": out})))
            }),
        )
        // --- Settings ---
        .route(
            "/api/settings",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let s = st.settings.lock().unwrap().clone();
                (StatusCode::OK, Json(json!({
                    "tts_model": s.tts_model,
                    "default_gap_sec": s.default_gap_sec,
                    "theme": s.theme,
                    "locale": s.locale,
                    "mcp_enabled": s.mcp_enabled,
                    "mcp_port": s.mcp_port,
                    "has_gemini_api_key": !s.api_key.trim().is_empty(),
                    "has_freesound_api_key": !s.freesound_api_key.trim().is_empty(),
                    "update_feed_url": s.update_feed_url
                })))
            })
            .post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSettingsPatchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut s = st.settings.lock().unwrap().clone();
                if let Some(m) = req.tts_model { s.tts_model = m; }
                if let Some(g) = req.default_gap_sec { s.default_gap_sec = g; }
                if let Some(t) = req.theme { s.theme = t; }
                if let Some(l) = req.locale { s.locale = l; }
                if let Some(f) = req.freesound_api_key { s.freesound_api_key = f; }
                if let Some(u) = req.update_feed_url { s.update_feed_url = u; }
                let _ = storage::save_settings(&s);
                *st.settings.lock().unwrap() = s.clone();
                st.emit_settings();
                (StatusCode::OK, Json(json!({"ok": true, "tts_model": s.tts_model, "theme": s.theme, "locale": s.locale})))
            }),
        )
        // --- Voices ---
        .route(
            "/api/voices",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                (StatusCode::OK, Json(json!(st.voices.lock().unwrap().clone())))
            }),
        )
        .route(
            "/api/voices/sync",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let api_key = st.settings.lock().unwrap().api_key.clone();
                match gemini::sync_google_replicated_voices(&api_key).await {
                    Ok(remote) => {
                        let mut guard = st.voices.lock().unwrap();
                        for rv in remote {
                            if !guard.iter().any(|x| x.google_voice_id == rv.google_voice_id) {
                                guard.push(rv);
                            }
                        }
                        let _ = storage::save_custom_voices(&guard);
                        let voices = guard.clone();
                        (StatusCode::OK, Json(json!({"ok": true, "count": voices.len(), "voices": voices})))
                    }
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/voices/create",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpVoiceCreateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let api_key = st.settings.lock().unwrap().api_key.clone();
                let lang = req.language_code.unwrap_or_else(|| "en-US".to_string());
                let voices_dir = storage::app_support_dir().join("voices");
                match gemini::create_replicated_voice(
                    &api_key,
                    &req.display_name,
                    &lang,
                    &req.source_audio_path,
                    &req.consent_audio_path,
                    &voices_dir,
                )
                .await
                {
                    Ok(v) => {
                        let mut voices = st.voices.lock().unwrap();
                        voices.push(v.clone());
                        let _ = storage::save_custom_voices(&voices);
                        (StatusCode::OK, Json(json!({"ok": true, "voice": v})))
                    }
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/voices/audition",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpVoiceAuditionReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let settings = st.settings.lock().unwrap().clone();
                let out_path = storage::app_support_dir()
                    .join("voices")
                    .join(format!("audition_{}.wav", uuid::Uuid::new_v4()));
                let out_str = out_path.to_string_lossy().to_string();
                match gemini::synthesize_line_wav(
                    &settings.api_key,
                    &settings.tts_model,
                    &req.voice_id,
                    &req.sample_text,
                    "natural Taiwanese Mandarin podcast host tone, warm and relaxed",
                    &out_str,
                )
                .await
                {
                    Ok(()) => (StatusCode::OK, Json(json!({"ok": true, "audio_path": out_str}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        // --- Script & Lines ---
        .route(
            "/api/script/import",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpImportReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let mode = req.mode.as_deref().unwrap_or("both");
                let n = storage::parse_raw_script(&mut p, &req.raw_text, mode);
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "imported_lines": n, "project": out})))
            }),
        )
        .route(
            "/api/line/add",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpLineAddReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let fallback_track = p.tracks.iter().find(|t| t.kind == "speaker").cloned();
                let track_id = req
                    .track_id
                    .or_else(|| fallback_track.as_ref().map(|t| t.id.clone()))
                    .unwrap_or_else(|| "track-austin".to_string());
                let speaker_name = req
                    .speaker_name
                    .or_else(|| p.tracks.iter().find(|t| t.id == track_id).map(|t| t.name.clone()))
                    .unwrap_or_else(|| "Host".to_string());
                let line = ScriptLine {
                    id: format!("line-{}", &uuid::Uuid::new_v4().to_string()[..8]),
                    track_id,
                    speaker_name,
                    scene: req.scene.unwrap_or_default(),
                    tts_text: req.tts_text.unwrap_or_else(|| req.display_text.clone()),
                    display_text: req.display_text,
                    style: req.style.unwrap_or_default(),
                    takes: vec![],
                    active_take_id: None,
                };
                p.lines.push(line.clone());
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "line": line})))
            }),
        )
        .route(
            "/api/line/update",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpLineUpdateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                if let Some(line) = p.lines.iter_mut().find(|l| l.id == req.line_id) {
                    if let Some(tid) = req.track_id { line.track_id = tid; }
                    if let Some(sp) = req.speaker_name { line.speaker_name = sp; }
                    if let Some(sc) = req.scene { line.scene = sc; }
                    if let Some(d) = req.display_text { line.display_text = d; }
                    if let Some(t) = req.tts_text { line.tts_text = t; }
                    if let Some(s) = req.style { line.style = s; }
                }
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "project": out})))
            }),
        )
        .route(
            "/api/line/delete",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpLineDeleteReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                p.lines.retain(|l| l.id != req.line_id);
                p.clips.retain(|c| c.line_id.as_deref() != Some(&req.line_id));
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        .route(
            "/api/line/select_take",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSelectTakeReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let mut chosen: Option<AudioTake> = None;
                if let Some(line) = p.lines.iter_mut().find(|l| l.id == req.line_id) {
                    if let Some(tk) = line.takes.iter().find(|t| t.id == req.take_id).cloned() {
                        line.active_take_id = Some(tk.id.clone());
                        chosen = Some(tk);
                    }
                }
                if let Some(tk) = chosen {
                    if let Some(clip) = p.clips.iter_mut().find(|c| c.line_id.as_deref() == Some(&req.line_id)) {
                        clip.file_path = tk.file_path;
                        clip.source_duration_sec = tk.duration_sec;
                        clip.trim_start_sec = 0.0;
                        clip.trim_end_sec = 0.0;
                        clip.peaks = tk.peaks;
                    }
                }
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        // --- Tracks ---
        .route(
            "/api/track/add",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpTrackAddReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let tid = format!("track-{}", uuid::Uuid::new_v4());
                let track = Track {
                    id: tid,
                    name: req.name,
                    kind: req.kind,
                    voice_id: req.voice_id,
                    color: req.color.unwrap_or_else(|| "#10B981".to_string()),
                    volume: 1.0,
                    speed: 1.0,
                    muted: false,
                    solo: false,
                };
                p.tracks.push(track.clone());
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "track": track})))
            }),
        )
        .route(
            "/api/track/update",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpTrackUpdateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                if let Some(tr) = p.tracks.iter_mut().find(|t| t.id == req.track_id) {
                    if let Some(n) = req.name { tr.name = n; }
                    if let Some(v) = req.voice_id { tr.voice_id = Some(v); }
                    if let Some(c) = req.color { tr.color = c; }
                    if let Some(vol) = req.volume { tr.volume = vol.clamp(0.0, 2.0); }
                    if let Some(spd) = req.speed { tr.speed = spd.clamp(0.5, 2.0); }
                    if let Some(m) = req.muted { tr.muted = m; }
                    if let Some(s) = req.solo { tr.solo = s; }
                }
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        .route(
            "/api/track/delete",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpTrackDeleteReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                p.tracks.retain(|t| t.id != req.track_id);
                p.clips.retain(|c| c.track_id != req.track_id);
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        // --- Clips & Timeline ---
        .route(
            "/api/clip/move",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpClipMoveReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let ripple = req.ripple.unwrap_or(p.ripple_edit);
                if let Some(idx) = p.clips.iter().position(|c| c.id == req.clip_id) {
                    let old_start = p.clips[idx].start_sec;
                    let delta = req.start_sec.max(0.0) - old_start;
                    p.clips[idx].start_sec = req.start_sec.max(0.0);
                    if ripple && delta.abs() > 0.0001 {
                        for (i, c) in p.clips.iter_mut().enumerate() {
                            if i != idx && c.line_id.is_some() && c.start_sec > old_start {
                                c.start_sec = (c.start_sec + delta).max(0.0);
                            }
                        }
                    }
                }
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        .route(
            "/api/clip/update",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpClipUpdateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                if let Some(c) = p.clips.iter_mut().find(|c| c.id == req.clip_id) {
                    if let Some(l) = req.label { c.label = l; }
                    if let Some(ts) = req.trim_start_sec { c.trim_start_sec = ts.max(0.0); }
                    if let Some(te) = req.trim_end_sec { c.trim_end_sec = te.max(0.0); }
                    if let Some(g) = req.gain { c.gain = g.clamp(0.0, 2.0); }
                    if let Some(spd) = req.speed { c.speed = spd.clamp(0.5, 2.0); }
                    if let Some(fi) = req.fade_in_sec { c.fade_in_sec = fi.max(0.0); }
                    if let Some(fo) = req.fade_out_sec { c.fade_out_sec = fo.max(0.0); }
                }
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        .route(
            "/api/clip/split",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpClipSplitReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let Some(idx) = p.clips.iter().position(|c| c.id == req.clip_id) else {
                    return (StatusCode::NOT_FOUND, Json(json!({"ok": false, "error": "找不到片段"})));
                };
                let orig = p.clips[idx].clone();
                let eff_dur = (orig.source_duration_sec - orig.trim_start_sec - orig.trim_end_sec).max(0.1);
                let offset = req.split_at_sec - orig.start_sec;
                if offset <= 0.08 || offset >= eff_dur - 0.08 {
                    return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": "切割點太靠近片段頭尾"})));
                }
                let mut left = orig.clone();
                left.trim_end_sec = orig.source_duration_sec - (orig.trim_start_sec + offset);
                left.label = format!("{} (A)", orig.label);

                let mut right = orig.clone();
                right.id = format!("clip-{}", uuid::Uuid::new_v4());
                right.start_sec = req.split_at_sec;
                right.trim_start_sec = orig.trim_start_sec + offset;
                right.label = format!("{} (B)", orig.label);

                p.clips[idx] = left;
                p.clips.insert(idx + 1, right);
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        .route(
            "/api/clip/delete",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpClipDeleteReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                p.clips.retain(|c| c.id != req.clip_id);
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true})))
            }),
        )
        .route(
            "/api/clip/add_local",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpLocalClipReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let audio_dir = PathBuf::from(&p.project_dir).join("audio");
                let _ = std::fs::create_dir_all(&audio_dir);
                let cid = format!("clip-{}", uuid::Uuid::new_v4());
                let dest = audio_dir.join(format!("{cid}.wav"));
                let dest_str = dest.to_string_lossy().to_string();
                let (dur, peaks) = match audio::probe_and_prepare_audio(&req.file_path, &dest_str) {
                    Ok(v) => v,
                    Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                };
                let label = PathBuf::from(&req.file_path)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Audio")
                    .to_string();
                let clip = TimelineClip {
                    id: cid,
                    track_id: req.track_id,
                    line_id: None,
                    label,
                    display_text: String::new(),
                    file_path: dest_str,
                    start_sec: req.start_sec.unwrap_or(0.0).max(0.0),
                    source_duration_sec: dur,
                    trim_start_sec: 0.0,
                    trim_end_sec: 0.0,
                    gain: 0.7,
                    speed: 1.0,
                    fade_in_sec: 0.4,
                    fade_out_sec: 1.0,
                    peaks,
                };
                p.clips.push(clip.clone());
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "clip": clip})))
            }),
        )
        .route(
            "/api/timeline/restagger",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpRestaggerReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let gap = req.gap_sec.unwrap_or(p.default_gap_sec);
                p.default_gap_sec = gap;
                let mut cursor = 0.0_f64;
                let line_order: Vec<String> = p.lines.iter().map(|l| l.id.clone()).collect();
                for lid in line_order {
                    if let Some(clip) = p.clips.iter_mut().find(|c| c.line_id.as_deref() == Some(&lid)) {
                        clip.start_sec = cursor;
                        let eff = (clip.source_duration_sec - clip.trim_start_sec - clip.trim_end_sec).max(0.1);
                        cursor = (cursor + eff + gap).max(0.0);
                    }
                }
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "gap_sec": gap})))
            }),
        )
        // --- TTS & Cost ---
        .route(
            "/api/tts/estimate",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpEstimateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let p = st.project.lock().unwrap();
                let model = st.settings.lock().unwrap().tts_model.clone();
                let target_ids: Vec<String> = req.line_ids.unwrap_or_else(|| {
                    p.lines.iter().filter(|l| l.takes.is_empty()).map(|l| l.id.clone()).collect()
                });
                let total_chars: usize = p
                    .lines
                    .iter()
                    .filter(|l| target_ids.contains(&l.id))
                    .map(|l| l.tts_text.chars().count())
                    .sum();
                let est_seconds = (total_chars as f64 / 4.2).max(1.0);
                let rate_per_min = if model.contains("lite") { 0.015 } else { 0.030 };
                let est_usd = (est_seconds / 60.0) * rate_per_min;
                (StatusCode::OK, Json(json!(CostEstimate {
                    line_count: target_ids.len(),
                    total_chars,
                    est_seconds,
                    est_usd,
                    est_twd: est_usd * 32.5,
                    model,
                })))
            }),
        )
        .route(
            "/api/tts/generate_line",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpGenerateLineReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match run_generate_line(&st, &req.line_id).await {
                    Ok(p) => (StatusCode::OK, Json(json!({"ok": true, "clips": p.clips.len()}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/tts/generate_all",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpGenerateAllReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let only_missing = req.only_missing.unwrap_or(true);
                let ids: Vec<String> = {
                    let p = st.project.lock().unwrap();
                    p.lines
                        .iter()
                        .filter(|l| !only_missing || l.takes.is_empty())
                        .map(|l| l.id.clone())
                        .collect()
                };
                for lid in &ids {
                    if let Err(e) = run_generate_line(&st, lid).await {
                        return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e, "failed_line_id": lid})));
                    }
                }
                let p = st.project.lock().unwrap().clone();
                (StatusCode::OK, Json(json!({"ok": true, "generated_count": ids.len(), "clips": p.clips.len()})))
            }),
        )
        // --- Sound & BGM Library ---
        .route(
            "/api/sounds/builtin",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                (StatusCode::OK, Json(json!(soundlib::ensure_builtin_sounds())))
            }),
        )
        .route(
            "/api/sounds/search_mixkit",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<Value>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let kind = req.get("kind").and_then(|v| v.as_str()).unwrap_or("music");
                let q = req.get("query").and_then(|v| v.as_str()).unwrap_or("");
                match soundlib::search_mixkit_sounds(kind, q).await {
                    Ok(list) => (StatusCode::OK, Json(json!(list))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/sounds/search_archive",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSoundSearchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match soundlib::search_mixkit_sounds("sfx", &req.query).await {
                    Ok(list) => (StatusCode::OK, Json(json!(list))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/sounds/browse_jp",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<Value>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let cat = req.get("category").and_then(|v| v.as_str()).unwrap_or("anime");
                let q = req.get("query").and_then(|v| v.as_str()).unwrap_or("");
                match soundlib::browse_jp_soundeffect_lab(cat, q).await {
                    Ok(list) => (StatusCode::OK, Json(json!(list))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/sounds/search_unminus",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSoundSearchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match soundlib::search_unminus(&req.query).await {
                    Ok(list) => (StatusCode::OK, Json(json!(list))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/sounds/search_openverse",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpOpenverseSearchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let q = req.query.unwrap_or_default();
                let cat = req.category.unwrap_or_else(|| "all".to_string());
                match soundlib::search_openverse(&q, &cat).await {
                    Ok(list) => (StatusCode::OK, Json(json!(list))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/sounds/search_freesound",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSoundSearchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let key = st.settings.lock().unwrap().freesound_api_key.clone();
                match soundlib::search_freesound(&key, &req.query).await {
                    Ok(list) => (StatusCode::OK, Json(json!(list))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/sounds/insert",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSoundInsertReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let local_source = if let Some(lp) = req.asset.local_path.clone() {
                    if PathBuf::from(&lp).exists() {
                        lp
                    } else {
                        match soundlib::materialize_builtin_sound(&req.asset.id) {
                            Ok(p) => p,
                            Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                        }
                    }
                } else if let Some(url) = req.asset.preview_url.clone() {
                    match soundlib::download_sound_to_cache(&req.asset.id, &url).await {
                        Ok(p) => p,
                        Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                    }
                } else {
                    return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": "音效資產缺少路徑或下載網址"})));
                };
                let mut p = st.project.lock().unwrap();
                let audio_dir = PathBuf::from(&p.project_dir).join("audio");
                let _ = std::fs::create_dir_all(&audio_dir);
                let cid = format!("clip-{}", uuid::Uuid::new_v4());
                let dest = audio_dir.join(format!("{cid}.wav"));
                let dest_str = dest.to_string_lossy().to_string();
                let (dur, peaks) = match audio::probe_and_prepare_audio(&local_source, &dest_str) {
                    Ok(v) => v,
                    Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                };
                let clip = TimelineClip {
                    id: cid,
                    track_id: req.track_id,
                    line_id: None,
                    label: req.asset.name,
                    display_text: String::new(),
                    file_path: dest_str,
                    start_sec: req.start_sec.max(0.0),
                    source_duration_sec: dur,
                    trim_start_sec: 0.0,
                    trim_end_sec: 0.0,
                    gain: if req.asset.category == "bgm" { 0.45 } else { 0.85 },
                    speed: 1.0,
                    fade_in_sec: 0.3,
                    fade_out_sec: 0.8,
                    peaks,
                };
                p.clips.push(clip.clone());
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                (StatusCode::OK, Json(json!({"ok": true, "clip": clip})))
            }),
        )
        // --- AI Generated Music (Lyria) ---
        .route(
            "/api/ai_music/list",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                (StatusCode::OK, Json(json!({"ok": true, "assets": soundlib::list_ai_music()})))
            }),
        )
        .route(
            "/api/ai_music/generate",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpAiMusicGenerateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let api_key = st.settings.lock().unwrap().api_key.clone();
                let asset = match run_ai_music_generation(
                    &api_key,
                    req.model.as_deref().unwrap_or("lyria-3-clip-preview"),
                    &req.prompt,
                    req.title.as_deref(),
                    req.instrumental.unwrap_or(true),
                    req.duration_sec,
                )
                .await
                {
                    Ok(a) => a,
                    Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                };

                let mut inserted_clip: Option<TimelineClip> = None;
                if let Some(tid) = req.track_id.filter(|s| !s.trim().is_empty()) {
                    if let Some(lp) = asset.local_path.as_ref() {
                        let pdir = st.project.lock().unwrap().project_dir.clone();
                        let clip_id = format!("clip-{}", &uuid::Uuid::new_v4().to_string()[..8]);
                        let dest_wav = PathBuf::from(&pdir).join("audio").join(format!("{clip_id}.wav"));
                        let _ = std::fs::create_dir_all(dest_wav.parent().unwrap());
                        if let Ok((dur, peaks)) = audio::probe_and_prepare_audio(lp, dest_wav.to_str().unwrap()) {
                            let mut p = st.project.lock().unwrap();
                            let clip = TimelineClip {
                                id: clip_id,
                                track_id: tid,
                                line_id: None,
                                label: asset.name.clone(),
                                display_text: String::new(),
                                file_path: dest_wav.to_string_lossy().to_string(),
                                start_sec: req.start_sec.unwrap_or(0.0).max(0.0),
                                source_duration_sec: dur,
                                trim_start_sec: 0.0,
                                trim_end_sec: 0.0,
                                gain: 0.45,
                                speed: 1.0,
                                fade_in_sec: 0.5,
                                fade_out_sec: 1.0,
                                peaks,
                            };
                            p.clips.push(clip.clone());
                            let _ = storage::save_project(&p);
                            drop(p);
                            st.emit_project();
                            inserted_clip = Some(clip);
                        }
                    }
                }
                (StatusCode::OK, Json(json!({"ok": true, "asset": asset, "clip": inserted_clip})))
            }),
        )
        .route(
            "/api/ai_music/rename",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpAiMusicRenameReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match soundlib::rename_ai_music(&req.id, &req.new_name) {
                    Ok(asset) => (StatusCode::OK, Json(json!({"ok": true, "asset": asset}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/ai_music/delete",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpAiMusicDeleteReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                match soundlib::delete_ai_music(&req.id) {
                    Ok(()) => (StatusCode::OK, Json(json!({"ok": true}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        // --- Export & Updates ---
        .route(
            "/api/export",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<ExportRequest>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let p = st.project.lock().unwrap().clone();
                match audio::export_project(&p, &req) {
                    Ok(res) => (StatusCode::OK, Json(json!({"ok": true, "result": res}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
            }),
        )
        .route(
            "/api/updates/check",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let feed_url = st.settings.lock().unwrap().update_feed_url.clone();
                (StatusCode::OK, Json(json!(run_update_check(&feed_url).await)))
            }),
        )
        .with_state(shared);

    if let Ok(listener) = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await {
        let _ = axum::serve(listener, app).await;
    }
}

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
            let menu = build_native_menu(app.handle())?;
            app.set_menu(menu)?;
            let handle = app.handle().clone();
            app.on_menu_event(move |_app, event| {
                let _ = handle.emit("menu-action", event.id().0.as_str());
            });
            tauri::async_runtime::spawn(async move {
                soundlib::ensure_builtin_sounds();
                start_mcp_http_bridge(bridge_state).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_project,
            update_project,
            list_projects,
            new_project,
            open_project,
            delete_project,
            save_project_as,
            get_settings,
            update_settings,
            test_api_connection,
            check_for_updates,
            open_external_url,
            get_mcp_binary_path,
            list_voices,
            create_voice,
            sync_voices,
            audition_voice,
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
            export_master,
        ])
        .run(tauri::generate_context!())
        .expect("error while running HelioVox");
}
