use crate::audio;
use crate::gemini;
use crate::models::{
    AudioTake, CostEstimate, CustomEngine, ExportRequest, ScriptLine, SoundAsset, TimelineClip, Track,
};
use crate::soundlib;
use crate::storage;
use crate::{
    run_ai_music_generation, run_audition_voice, run_generate_line, run_update_check, SharedState, APP_VERSION,
};
use axum::extract::{Query, State as AxumState};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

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

// Return usable definitions without exposing secrets. Omitted keys in a subsequent
// array update preserve the existing secret by stable engine ID; an explicit empty
// api_key clears it. This makes settings GET → edit → UPDATE round trips safe.
fn custom_engine_summaries(engines: &[CustomEngine]) -> Vec<Value> {
    engines.iter().map(|engine| {
        let mut value = serde_json::to_value(engine).expect("custom engine serialization");
        let object = value.as_object_mut().unwrap();
        object.remove("api_key");
        object.insert("has_api_key".into(), json!(!engine.api_key.trim().is_empty()));
        value
    }).collect()
}

fn custom_engine_update(mut values: Vec<Value>, existing: &[CustomEngine]) -> Result<Vec<CustomEngine>, String> {
    for value in &mut values {
        let object = value.as_object_mut().ok_or("Custom engine must be an object")?;
        if !object.contains_key("api_key") {
            let key = object.get("id").and_then(Value::as_str)
                .and_then(|id| existing.iter().find(|engine| engine.id == id))
                .map(|engine| engine.api_key.as_str()).unwrap_or("");
            object.insert("api_key".into(), json!(key));
        }
    }
    serde_json::from_value(json!(values)).map_err(|_| "Invalid custom engine definition".to_string())
}

#[derive(Deserialize)]
struct McpSettingsPatchReq {
    tts_provider: Option<String>,
    custom_engines: Option<Vec<Value>>,
    tts_model: Option<String>,
    seed_region: Option<String>,
    seed_resource_id: Option<String>,
    fish_model: Option<String>,
    elevenlabs_model: Option<String>,
    elevenlabs_stability: Option<f64>,
    elevenlabs_similarity: Option<f64>,
    elevenlabs_style: Option<f64>,
    elevenlabs_speed: Option<f64>,
    pronunciation_rules: Option<Vec<crate::models::PronunciationRule>>,
    default_gap_sec: Option<f64>,
    theme: Option<String>,
    locale: Option<String>,
    freesound_api_key: Option<String>,
    update_feed_url: Option<String>,
}

#[derive(Deserialize)]
struct McpVoiceListQuery {
    provider: Option<String>,
}

#[derive(Deserialize)]
struct McpFishSearchReq {
    query: Option<String>,
    language: Option<String>,
    tag: Option<String>,
    self_only: Option<bool>,
    page_number: Option<u32>,
    page_size: Option<u32>,
    sort_by: Option<String>,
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
    seed_voice_id: Option<String>,
    fish_voice_id: Option<String>,
    elevenlabs_voice_id: Option<String>,
    tts_provider: Option<String>,
    custom_voice_id: Option<String>,
    color: Option<String>,
}

#[derive(Deserialize)]
struct McpTrackUpdateReq {
    track_id: String,
    name: Option<String>,
    voice_id: Option<String>,
    seed_voice_id: Option<String>,
    fish_voice_id: Option<String>,
    elevenlabs_voice_id: Option<String>,
    tts_provider: Option<String>,
    custom_voice_id: Option<String>,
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
    provider: Option<String>,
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

#[derive(Deserialize)]
struct McpAutoDuckReq {
    duck_gain: Option<f64>,
    normal_gain: Option<f64>,
    fade_sec: Option<f64>,
    merge_gap_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpTrimSilenceReq {
    clip_id: Option<String>,
    threshold_db: Option<f64>,
    pad_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpPlaybackReq {
    action: String, // "play" | "pause" | "stop" | "seek"
    sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpTrackReorderReq {
    track_ids: Option<Vec<String>>,
    track_id: Option<String>,
    to_index: Option<usize>,
}

#[derive(Deserialize)]
struct McpLineReorderReq {
    line_ids: Option<Vec<String>>,
    line_id: Option<String>,
    to_index: Option<usize>,
}

#[derive(Deserialize)]
struct McpClipDuplicateReq {
    clip_id: String,
    target_track_id: Option<String>,
    start_sec: Option<f64>,
}

#[derive(Deserialize)]
struct McpFavoritesReq {
    action: Option<String>, // "list" | "add" | "remove"
    asset: Option<SoundAsset>,
    asset_id: Option<String>,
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

pub async fn start_mcp_http_bridge(shared: SharedState) {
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
                    "tts_provider": s.tts_provider,
                    "seed_region": s.seed_region,
                    "seed_resource_id": s.seed_resource_id,
                    "fish_model": s.fish_model,
                    "custom_engines": custom_engine_summaries(&s.custom_engines),
                    "default_gap_sec": s.default_gap_sec,
                    "theme": s.theme,
                    "locale": s.locale,
                    "mcp_enabled": s.mcp_enabled,
                    "mcp_port": s.mcp_port,
                    "has_gemini_api_key": !s.api_key.trim().is_empty(),
                    "has_seed_api_key": !s.seed_api_key.trim().is_empty(),
                    "has_fish_api_key": !s.fish_api_key.trim().is_empty(),
                    "has_elevenlabs_api_key": !s.elevenlabs_api_key.trim().is_empty(),
                    "elevenlabs_model": s.elevenlabs_model,
                    "pronunciation_rules": s.pronunciation_rules,
                    "has_freesound_api_key": !s.freesound_api_key.trim().is_empty(),
                    "update_feed_url": s.update_feed_url
                })))
            })
            .post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpSettingsPatchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut s = st.settings.lock().unwrap().clone();
                if let Some(values) = req.custom_engines {
                    match custom_engine_update(values, &s.custom_engines) {
                        Ok(engines) => s.custom_engines = engines,
                        Err(error) => return (StatusCode::BAD_REQUEST, Json(json!({"ok":false,"error":error}))),
                    }
                }
                if let Some(provider) = req.tts_provider {
                    if let Err(error) = crate::custom_tts::validate_provider(&s, &provider) {
                        return (StatusCode::BAD_REQUEST, Json(json!({"ok":false,"error":error})));
                    }
                    s.tts_provider = provider;
                }
                if let Some(m) = req.tts_model { s.tts_model = m; }
                if let Some(r) = req.seed_region { s.seed_region = r; }
                if let Some(rid) = req.seed_resource_id { s.seed_resource_id = rid; }
                if let Some(fm) = req.fish_model { s.fish_model = fm; }
                if let Some(em) = req.elevenlabs_model { s.elevenlabs_model = em; }
                if let Some(es) = req.elevenlabs_stability { s.elevenlabs_stability = es.clamp(0.0, 1.0); }
                if let Some(esim) = req.elevenlabs_similarity { s.elevenlabs_similarity = esim.clamp(0.0, 1.0); }
                if let Some(esty) = req.elevenlabs_style { s.elevenlabs_style = esty.clamp(0.0, 1.0); }
                if let Some(espd) = req.elevenlabs_speed { s.elevenlabs_speed = espd.clamp(0.7, 1.2); }
                if let Some(pr) = req.pronunciation_rules { s.pronunciation_rules = pr; }
                if let Some(g) = req.default_gap_sec { s.default_gap_sec = g; }
                if let Some(t) = req.theme { s.theme = t; }
                if let Some(l) = req.locale { s.locale = l; }
                if let Some(f) = req.freesound_api_key { s.freesound_api_key = f; }
                if let Some(u) = req.update_feed_url { s.update_feed_url = u; }
                let _ = storage::save_settings(&s);
                *st.settings.lock().unwrap() = s.clone();
                st.emit_settings();
                (StatusCode::OK, Json(json!({
                    "ok": true,
                    "tts_provider": s.tts_provider,
                    "tts_model": s.tts_model,
                    "seed_region": s.seed_region,
                    "fish_model": s.fish_model,
                    "theme": s.theme,
                    "locale": s.locale
                })))
            }),
        )
        // --- Voices ---
        .route(
            "/api/voices",
            get(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Query(q): Query<McpVoiceListQuery>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let prov = q.provider.as_deref().unwrap_or("gemini");
                let settings = st.settings.lock().unwrap().clone();
                let seed_list = {
                    let mut list = crate::seed_tts::prebuilt_seed_voices();
                    for v in &settings.seed_custom_voices {
                        if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
                            list.insert(0, v.clone());
                        }
                    }
                    list
                };
                let fish_list = {
                    let mut list = crate::fish_tts::prebuilt_fish_voices();
                    for v in &settings.fish_custom_voices {
                        if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
                            list.insert(0, v.clone());
                        }
                    }
                    list
                };
                let elevenlabs_list = {
                    let mut list = crate::elevenlabs::preset_elevenlabs_voices();
                    for v in &settings.elevenlabs_custom_voices {
                        if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
                            list.insert(0, v.clone());
                        }
                    }
                    list
                };
                match prov {
                    "seed" => (StatusCode::OK, Json(json!(seed_list))),
                    "fish" => (StatusCode::OK, Json(json!(fish_list))),
                    "elevenlabs" => (StatusCode::OK, Json(json!(elevenlabs_list))),
                    "all" => (StatusCode::OK, Json(json!({
                        "gemini": st.voices.lock().unwrap().clone(),
                        "seed": seed_list,
                        "fish": fish_list,
                        "elevenlabs": elevenlabs_list,
                        "custom": custom_engine_summaries(&settings.custom_engines),
                    }))),
                    p if p.starts_with("custom:") => {
                        match crate::custom_tts::resolve(&settings, p) {
                            Ok(eng) => (StatusCode::OK, Json(json!(eng.voices))),
                            Err(err) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": err}))),
                        }
                    }
                    _ => (StatusCode::OK, Json(json!(st.voices.lock().unwrap().clone()))),
                }
            }),
        )
        .route(
            "/api/voices/fish/search",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpFishSearchReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let api_key = st.settings.lock().unwrap().fish_api_key.clone();
                match crate::fish_tts::search_fish_catalog(
                    &api_key,
                    req.page_number.unwrap_or(1),
                    req.page_size.unwrap_or(20),
                    req.sort_by.as_deref().unwrap_or("task_count"),
                    req.self_only.unwrap_or(false),
                    req.query.as_deref(),
                    req.language.as_deref(),
                    req.tag.as_deref(),
                )
                .await
                {
                    Ok(page) => (StatusCode::OK, Json(json!({"ok": true, "page": page}))),
                    Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": e}))),
                }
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
                match run_audition_voice(&st, &req.voice_id, &req.sample_text, req.provider.as_deref()).await {
                    Ok(out_str) => (StatusCode::OK, Json(json!({"ok": true, "audio_path": out_str}))),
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
                    seed_voice_id: req.seed_voice_id,
                    fish_voice_id: req.fish_voice_id,
                    elevenlabs_voice_id: req.elevenlabs_voice_id,
                    custom_voice_id: req.custom_voice_id,
                    tts_provider: req.tts_provider,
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
                    if let Some(v) = req.seed_voice_id { tr.seed_voice_id = Some(v); }
                    if let Some(v) = req.fish_voice_id { tr.fish_voice_id = Some(v); }
                    if let Some(v) = req.elevenlabs_voice_id { tr.elevenlabs_voice_id = Some(v); }
                    if let Some(v) = req.tts_provider { tr.tts_provider = Some(v); }
                    if let Some(v) = req.custom_voice_id { tr.custom_voice_id = Some(v); }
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
                let outcome = crate::run_generate_all_lines(&st, only_missing).await;
                let failure_items: Vec<Value> = outcome
                    .failures
                    .iter()
                    .map(|(lid, err)| json!({"line_id": lid, "error": err}))
                    .collect();
                if outcome.succeeded == 0 && !outcome.failures.is_empty() {
                    return (
                        StatusCode::BAD_REQUEST,
                        Json(json!({
                            "ok": false,
                            "generated_count": 0,
                            "failed_count": outcome.failures.len(),
                            "failures": failure_items,
                            "error": outcome.failures[0].1
                        })),
                    );
                }
                (
                    StatusCode::OK,
                    Json(json!({
                        "ok": outcome.failures.is_empty(),
                        "generated_count": outcome.succeeded,
                        "total_targeted": outcome.total_targeted,
                        "failed_count": outcome.failures.len(),
                        "failures": failure_items,
                        "clips": outcome.project.clips.len()
                    })),
                )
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
                st.emit_ai_activity(&format!("Inserted Sound · {}", clip.label), Some(&clip.id));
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
                let (api_key, el_key) = {
                    let s = st.settings.lock().unwrap();
                    (s.api_key.clone(), s.elevenlabs_api_key.clone())
                };
                let asset = match run_ai_music_generation(
                    &api_key,
                    &el_key,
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
                            st.emit_ai_activity(&format!("Generated Lyria BGM · {}", asset.name), Some(&clip.id));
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
        // --- v1.5.1 Pro DAW & Playback Controls ---
        .route(
            "/api/timeline/auto_duck",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpAutoDuckReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let count = audio::apply_auto_ducking(
                    &mut p,
                    req.duck_gain.unwrap_or(0.22),
                    req.normal_gain.unwrap_or(0.65),
                    req.fade_sec.unwrap_or(0.35),
                    req.merge_gap_sec.unwrap_or(0.9),
                );
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                st.emit_ai_activity(&format!("Auto-Ducked BGM ({count} segments)"), None);
                (StatusCode::OK, Json(json!({"ok": true, "ducked_segments": count, "project": out})))
            }),
        )
        .route(
            "/api/clip/trim_silence",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpTrimSilenceReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let thresh = req.threshold_db.unwrap_or(-38.0);
                let pad = req.pad_sec.unwrap_or(0.05);
                let mut p = st.project.lock().unwrap();
                let speaker_ids: std::collections::HashSet<String> = p
                    .tracks
                    .iter()
                    .filter(|t| t.kind == "speaker")
                    .map(|t| t.id.clone())
                    .collect();
                let mut trimmed = 0_usize;
                for c in &mut p.clips {
                    let should_trim = match &req.clip_id {
                        Some(cid) => c.id == *cid,
                        None => speaker_ids.contains(&c.track_id),
                    };
                    if !should_trim {
                        continue;
                    }
                    if let Ok((ts, te)) = audio::detect_clip_silence_trim(&c.file_path, thresh, pad) {
                        c.trim_start_sec = ts;
                        c.trim_end_sec = te;
                        trimmed += 1;
                    }
                }
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                st.emit_ai_activity(&format!("Trimmed Silence ({trimmed} clips)"), req.clip_id.as_deref());
                (StatusCode::OK, Json(json!({"ok": true, "trimmed_clips": trimmed, "project": out})))
            }),
        )
        .route(
            "/api/playback/control",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpPlaybackReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                st.emit_playback(&req.action, req.sec);
                st.emit_ai_activity(&format!("Playback · {}", req.action), None);
                (StatusCode::OK, Json(json!({"ok": true, "action": req.action, "sec": req.sec})))
            }),
        )
        .route(
            "/api/track/reorder",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpTrackReorderReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                if let Some(ids) = req.track_ids {
                    let mut reordered = Vec::with_capacity(p.tracks.len());
                    for id in &ids {
                        if let Some(tr) = p.tracks.iter().find(|t| &t.id == id) {
                            reordered.push(tr.clone());
                        }
                    }
                    for tr in &p.tracks {
                        if !reordered.iter().any(|x| x.id == tr.id) {
                            reordered.push(tr.clone());
                        }
                    }
                    p.tracks = reordered;
                } else if let (Some(tid), Some(to_idx)) = (req.track_id, req.to_index) {
                    if let Some(from) = p.tracks.iter().position(|t| t.id == tid) {
                        let item = p.tracks.remove(from);
                        let target = to_idx.min(p.tracks.len());
                        p.tracks.insert(target, item);
                    }
                }
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                st.emit_ai_activity("Reordered Tracks", None);
                (StatusCode::OK, Json(json!({"ok": true, "tracks": out.tracks})))
            }),
        )
        .route(
            "/api/line/reorder",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpLineReorderReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                if let Some(ids) = req.line_ids {
                    let mut reordered = Vec::with_capacity(p.lines.len());
                    for id in &ids {
                        if let Some(ln) = p.lines.iter().find(|l| &l.id == id) {
                            reordered.push(ln.clone());
                        }
                    }
                    for ln in &p.lines {
                        if !reordered.iter().any(|x| x.id == ln.id) {
                            reordered.push(ln.clone());
                        }
                    }
                    p.lines = reordered;
                } else if let (Some(lid), Some(to_idx)) = (req.line_id, req.to_index) {
                    if let Some(from) = p.lines.iter().position(|l| l.id == lid) {
                        let item = p.lines.remove(from);
                        let target = to_idx.min(p.lines.len());
                        p.lines.insert(target, item);
                    }
                }
                let _ = storage::save_project(&p);
                let out = p.clone();
                drop(p);
                st.emit_project();
                st.emit_ai_activity("Reordered Script Lines", None);
                (StatusCode::OK, Json(json!({"ok": true, "lines": out.lines})))
            }),
        )
        .route(
            "/api/clip/duplicate",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpClipDuplicateReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let mut p = st.project.lock().unwrap();
                let Some(orig) = p.clips.iter().find(|c| c.id == req.clip_id).cloned() else {
                    return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": "Clip not found"})));
                };
                let eff_dur = ((orig.source_duration_sec - orig.trim_start_sec - orig.trim_end_sec).max(0.05))
                    / orig.speed.clamp(0.5, 2.0);
                let mut dup = orig.clone();
                dup.id = format!("clip-dup-{}", &uuid::Uuid::new_v4().to_string()[..8]);
                dup.line_id = None;
                if let Some(tid) = req.target_track_id.filter(|s| !s.trim().is_empty()) {
                    dup.track_id = tid;
                }
                dup.start_sec = req.start_sec.unwrap_or(orig.start_sec + eff_dur + 0.1).max(0.0);
                p.clips.push(dup.clone());
                let _ = storage::save_project(&p);
                drop(p);
                st.emit_project();
                st.emit_ai_activity(&format!("Duplicated Clip · {}", dup.label), Some(&dup.id));
                (StatusCode::OK, Json(json!({"ok": true, "clip": dup})))
            }),
        )
        .route(
            "/api/sounds/favorites",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(req): Json<McpFavoritesReq>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let action = req.action.as_deref().unwrap_or("list");
                let mut s = st.settings.lock().unwrap();
                match action {
                    "add" => {
                        if let Some(asset) = req.asset {
                            if !s.favorite_sounds.iter().any(|x| x.id == asset.id) {
                                s.favorite_sounds.insert(0, asset);
                                let _ = storage::save_settings(&s);
                            }
                        }
                    }
                    "remove" => {
                        if let Some(id) = req.asset_id {
                            s.favorite_sounds.retain(|x| x.id != id);
                            let _ = storage::save_settings(&s);
                        }
                    }
                    _ => {}
                }
                let list = s.favorite_sounds.clone();
                (StatusCode::OK, Json(json!({"ok": true, "favorites": list})))
            }),
        )
        // --- Project Multi-Language Translation ---
        .route(
            "/api/project/translate",
            post(|AxumState(st): AxumState<SharedState>, headers: HeaderMap, Json(body): Json<Value>| async move {
                if let Err(e) = check_mcp_access(&st, &headers) {
                    return e;
                }
                let project_dir = body.get("project_dir").and_then(|v| v.as_str()).map(String::from);
                let target_language_code = body
                    .get("target_language_code")
                    .and_then(|v| v.as_str())
                    .unwrap_or("en-US")
                    .to_string();
                let target_language_name = body
                    .get("target_language_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("English (US)")
                    .to_string();
                let new_name = body.get("new_name").and_then(|v| v.as_str()).map(String::from);
                let keep_bgm_sfx = body.get("keep_bgm_sfx").and_then(|v| v.as_bool()).unwrap_or(true);
                let auto_generate_tts = body
                    .get("auto_generate_tts")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                match crate::translate_project_core(
                    &st,
                    project_dir,
                    target_language_code.clone(),
                    target_language_name.clone(),
                    new_name,
                    keep_bgm_sfx,
                    auto_generate_tts,
                )
                .await
                {
                    Ok(proj) => {
                        st.emit_ai_activity(
                            &format!("Translated Project → {target_language_name}"),
                            None,
                        );
                        (StatusCode::OK, Json(json!({"ok": true, "project": proj})))
                    }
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
                if !matches!(req.voice_enhance.as_str(), "off" | "broadcast" | "ai_denoise") {
                    return (StatusCode::BAD_REQUEST, Json(json!({"ok": false, "error": "Invalid voice_enhance"})));
                }
                let p = st.project.lock().unwrap().clone();
                let res = tokio::task::spawn_blocking(move || audio::export_project(&p, &req))
                    .await
                    .map_err(|e| format!("Export task failed: {e}"))
                    .and_then(|r| r);
                match res {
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


#[cfg(test)]
mod custom_engine_settings_tests {
    use super::*;
    #[test]
    fn summaries_hide_keys_and_array_roundtrip_preserves_or_clears_them() {
        let existing: Vec<CustomEngine> = serde_json::from_value(json!([{
            "id":"stable", "name":"Engine", "template":"custom", "location":"cloud",
            "base_url":"https://example.com/v1", "api_key":"test-secret", "model":"tts",
            "voices":[{"id":"voice", "name":"Voice"}], "favorite_voice_ids":["voice"]
        }])).unwrap();
        let mut summaries = custom_engine_summaries(&existing);
        assert!(summaries[0].get("api_key").is_none());
        assert_eq!(summaries[0]["has_api_key"],true);
        summaries[0]["name"] = json!("Renamed");
        let updated = custom_engine_update(summaries.clone(), &existing).unwrap();
        assert_eq!(updated[0].api_key,"test-secret");
        assert_eq!(updated[0].name,"Renamed");
        assert_eq!(updated[0].favorite_voice_ids,vec!["voice"]);
        summaries[0]["api_key"] = json!("");
        assert!(custom_engine_update(summaries, &existing).unwrap()[0].api_key.is_empty());
        assert!(custom_engine_update(vec![], &existing).unwrap().is_empty());
        assert!(custom_engine_update(vec![json!(42)], &existing).is_err());
    }
}
