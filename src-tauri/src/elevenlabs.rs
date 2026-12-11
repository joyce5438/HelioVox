use crate::models::VoiceProfile;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const ELEVENLABS_API_BASE: &str = "https://api.elevenlabs.io/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElevenLabsVoiceItem {
    pub voice_id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub gender: String,
    pub accent: String,
    pub language: String,
    pub preview_url: Option<String>,
}

/// 12 official ElevenLabs premade voices (usable immediately without waiting for network sync).
pub fn preset_elevenlabs_voices() -> Vec<VoiceProfile> {
    let items: [(&str, &str, &str); 12] = [
        ("EXAVITQu4vr4xnSDxMaL", "Sarah — 溫潤專業敘事（女）", "female"),
        ("21m00Tcm4TlvDq8ikWAM", "Rachel — 自然清晰旁白（女）", "female"),
        ("Xb7hH8MSUJpSbSDYk0k2", "Alice — 自信知性英式（女）", "female"),
        ("cgSgspJ2msm6clMCkdW9", "Jessica — 活潑表現力強（女）", "female"),
        ("XrExE9yKIg1WjnnlVkGX", "Matilda — 溫暖說書人（女）", "female"),
        ("FGY2WhTYpPnrIDTdsKH5", "Laura — 輕快親切對話（女）", "female"),
        ("JBFqnCBsd6RMkjVDRZzb", "George — 沉穩磁性說書（男）", "male"),
        ("pNInz6obpgDQGcFmaJgB", "Adam — 厚實新聞播報（男）", "male"),
        ("onwK4e9ZLuTAKqWW03F9", "Daniel — 權威英式主播（男）", "male"),
        ("iP95p4xoKVk53GoZ742B", "Chris — 隨性自然聊天（男）", "male"),
        ("nPczCjzI2devNBz1zQrb", "Brian — 溫暖深沉紀錄片（男）", "male"),
        ("cjVigY5qzO86Huf0OWal", "Eric — 友善穩重商務（男）", "male"),
    ];
    items
        .iter()
        .map(|(id, display, gender)| VoiceProfile {
            id: format!("elevenlabs_{id}"),
            display_name: display.to_string(),
            kind: format!("elevenlabs_preset_{gender}"),
            google_voice_id: id.to_string(),
            language_code: "multilingual".to_string(),
            source_audio_path: None,
            consent_audio_path: None,
            expire_time: None,
        })
        .collect()
}

/// Snap continuous stability to ElevenLabs v3's 3 discrete modes: 0.0 (Creative), 0.5 (Natural), 1.0 (Robust).
pub fn snap_v3_stability(stability: f64) -> f64 {
    if stability < 0.25 {
        0.0
    } else if stability > 0.75 {
        1.0
    } else {
        0.5
    }
}

fn is_expressive_v3_or_v4(model_id: &str) -> bool {
    let m = model_id.trim();
    m.starts_with("eleven_v3") || m.starts_with("eleven_v4")
}

/// Convert Gemini `<tags>` to ElevenLabs v3/v4 `[bracket]` audio tags, or strip all built-in tags
/// cleanly for v2 / v2.5 models (which do not support inline audio tags and would read them aloud).
pub fn prepare_elevenlabs_text(raw: &str, model_id: &str) -> String {
    if !is_expressive_v3_or_v4(model_id) {
        return crate::custom_tts::plain_text(raw);
    }
    let map: [(&str, &str); 22] = [
        ("<chuckle>", "[chuckles]"),
        ("<laugh>", "[laughs]"),
        ("<giggle>", "[giggles]"),
        ("<snicker>", "[snickers]"),
        ("<cheer>", "[cheers]"),
        ("<short pause>", "[pauses]"),
        ("<medium pause>", "[pauses]"),
        ("<long pause>", "[long pause]"),
        ("<breath>", "[inhales]"),
        ("<heavy breath>", "[deep breath]"),
        ("<exhales>", "[exhales]"),
        ("<sigh>", "[sighs]"),
        ("<phew>", "[sighs in relief]"),
        ("<yawn>", "[yawns]"),
        ("<gasp>", "[gasps]"),
        ("<groan>", "[groans]"),
        ("<sob>", "[sobs]"),
        ("<throat-clearing>", "[clears throat]"),
        ("<cough>", "[coughs]"),
        ("<whispers>", "[whispers]"),
        ("<whisper>", "[whispers]"),
        ("<shout>", "[shouts]"),
    ];
    let mut out = raw.to_string();
    for (from, to) in map {
        out = out.replace(from, to);
    }
    out.trim().to_string()
}

pub fn build_voice_settings_json(
    model_id: &str,
    stability: f64,
    similarity_boost: f64,
    style: f64,
    speed: f64,
) -> Value {
    let clamped_speed = speed.clamp(0.7, 1.2);
    if is_expressive_v3_or_v4(model_id) {
        json!({
            "stability": snap_v3_stability(stability),
            "similarity_boost": similarity_boost.clamp(0.0, 1.0),
            "speed": clamped_speed
        })
    } else {
        json!({
            "stability": stability.clamp(0.0, 1.0),
            "similarity_boost": similarity_boost.clamp(0.0, 1.0),
            "style": style.clamp(0.0, 1.0),
            "speed": clamped_speed,
            "use_speaker_boost": true
        })
    }
}

pub async fn test_elevenlabs_connection(api_key: &str) -> Result<String, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請輸入 ElevenLabs API Key".to_string());
    }
    let resp = crate::http::client()
        .get(format!("{ELEVENLABS_API_BASE}/user"))
        .header("xi-api-key", key)
        .send()
        .await
        .map_err(|e| format!("ElevenLabs 連線失敗：{e}"))?;
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("ElevenLabs 驗證失敗（HTTP {status}），請確認 API Key 是否正確"));
    }
    let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
    let tier = v
        .pointer("/subscription/tier")
        .and_then(Value::as_str)
        .unwrap_or("active");
    let used = v
        .pointer("/subscription/character_count")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let limit = v
        .pointer("/subscription/character_limit")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if limit > 0 {
        let remaining = limit.saturating_sub(used);
        Ok(format!(
            "ElevenLabs 連線成功！（方案：{tier} · 剩餘額度 {remaining} / {limit} 字元）"
        ))
    } else {
        Ok(format!("ElevenLabs 連線成功！（方案：{tier}）"))
    }
}

pub async fn fetch_my_voices(api_key: &str) -> Result<Vec<ElevenLabsVoiceItem>, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Ok(Vec::new());
    }
    let resp = crate::http::client()
        .get(format!("{ELEVENLABS_API_BASE}/voices"))
        .header("xi-api-key", key)
        .send()
        .await
        .map_err(|e| format!("無法取得 ElevenLabs 聲線清單：{e}"))?;
    if !resp.status().is_success() {
        return Err(format!("ElevenLabs 聲線 API 錯誤（HTTP {}）", resp.status()));
    }
    let v: Value = resp
        .json()
        .await
        .map_err(|e| format!("解析 ElevenLabs 聲線清單失敗：{e}"))?;
    let arr = v
        .get("voices")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(arr
        .into_iter()
        .filter_map(|item| {
            let voice_id = item.get("voice_id")?.as_str()?.to_string();
            let name = item.get("name")?.as_str()?.to_string();
            let category = item
                .get("category")
                .and_then(Value::as_str)
                .unwrap_or("premade")
                .to_string();
            let description = item
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let labels = item.get("labels");
            let gender = labels
                .and_then(|l| l.get("gender"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let accent = labels
                .and_then(|l| l.get("accent"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let language = labels
                .and_then(|l| l.get("language"))
                .and_then(Value::as_str)
                .unwrap_or("multilingual")
                .to_string();
            let preview_url = item
                .get("preview_url")
                .and_then(Value::as_str)
                .map(|s| s.to_string());
            Some(ElevenLabsVoiceItem {
                voice_id,
                name,
                category,
                description,
                gender,
                accent,
                language,
                preview_url,
            })
        })
        .collect())
}

pub async fn search_shared_voices(
    api_key: &str,
    search: Option<&str>,
    language: Option<&str>,
    gender: Option<&str>,
    page_size: u32,
) -> Result<Vec<ElevenLabsVoiceItem>, String> {
    let key = api_key.trim();
    let mut params: Vec<(&str, String)> = vec![
        ("page_size", page_size.clamp(5, 50).to_string()),
        ("sort", "trending".to_string()),
    ];
    if let Some(q) = search.map(str::trim).filter(|s| !s.is_empty()) {
        params.push(("search", q.to_string()));
    }
    if let Some(lang) = language.map(str::trim).filter(|s| !s.is_empty() && *s != "all") {
        params.push(("language", lang.to_string()));
    }
    if let Some(g) = gender.map(str::trim).filter(|s| !s.is_empty() && *s != "all") {
        params.push(("gender", g.to_string()));
    }
    let mut req = crate::http::client()
        .get(format!("{ELEVENLABS_API_BASE}/shared-voices"))
        .query(&params);
    if !key.is_empty() {
        req = req.header("xi-api-key", key);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("搜尋 ElevenLabs 社群聲線庫失敗：{e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "ElevenLabs 社群聲線庫錯誤（HTTP {}），請先填入 ElevenLabs API Key",
            resp.status()
        ));
    }
    let v: Value = resp
        .json()
        .await
        .map_err(|e| format!("解析 ElevenLabs 社群聲線失敗：{e}"))?;
    let arr = v
        .get("voices")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(arr
        .into_iter()
        .filter_map(|item| {
            let voice_id = item.get("voice_id")?.as_str()?.to_string();
            let name = item.get("name")?.as_str()?.to_string();
            let category = item
                .get("category")
                .and_then(Value::as_str)
                .unwrap_or("shared")
                .to_string();
            let description = item
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let gender = item
                .get("gender")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let accent = item
                .get("accent")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let language = item
                .get("language")
                .and_then(Value::as_str)
                .unwrap_or("multilingual")
                .to_string();
            let preview_url = item
                .get("preview_url")
                .and_then(Value::as_str)
                .map(|s| s.to_string());
            Some(ElevenLabsVoiceItem {
                voice_id,
                name,
                category,
                description,
                gender,
                accent,
                language,
                preview_url,
            })
        })
        .collect())
}

pub async fn synthesize_elevenlabs_wav(
    api_key: &str,
    model_id: &str,
    voice_id: &str,
    text: &str,
    stability: f64,
    similarity_boost: f64,
    style: f64,
    speed: f64,
    out_wav_path: &str,
) -> Result<(), String> {
    synthesize_elevenlabs_wav_at(
        ELEVENLABS_API_BASE,
        api_key,
        model_id,
        voice_id,
        text,
        stability,
        similarity_boost,
        style,
        speed,
        out_wav_path,
    )
    .await
}

async fn synthesize_elevenlabs_wav_at(
    api_base: &str,
    api_key: &str,
    model_id: &str,
    voice_id: &str,
    text: &str,
    stability: f64,
    similarity_boost: f64,
    style: f64,
    speed: f64,
    out_wav_path: &str,
) -> Result<(), String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請先於偏好設定填入 ElevenLabs API Key".to_string());
    }
    let clean_voice = voice_id.trim();
    if clean_voice.is_empty() {
        return Err("請為此軌道選擇 ElevenLabs 聲線".to_string());
    }
    let clean_model = if model_id.trim().is_empty() {
        "eleven_v3"
    } else {
        model_id.trim()
    };
    let prepared_text = prepare_elevenlabs_text(text, clean_model);
    if prepared_text.is_empty() {
        return Err("台詞文字為空，無法合成語音".to_string());
    }

    let url = format!(
        "{}/text-to-speech/{clean_voice}?output_format=mp3_44100_128",
        api_base.trim_end_matches('/')
    );
    let voice_settings =
        build_voice_settings_json(clean_model, stability, similarity_boost, style, speed);
    let payload = json!({
        "text": prepared_text,
        "model_id": clean_model,
        "voice_settings": voice_settings
    });

    let resp = crate::http::long_client()
        .post(&url)
        .header("xi-api-key", key)
        .header("Accept", "audio/mpeg")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("ElevenLabs API 連線失敗：{e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        let detail = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| {
                v.pointer("/detail/message")
                    .or_else(|| v.get("detail"))
                    .and_then(Value::as_str)
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| body.chars().take(240).collect());
        return Err(format!("ElevenLabs 合成失敗（HTTP {status}）：{detail}"));
    }

    let audio_bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("讀取 ElevenLabs 音訊失敗：{e}"))?;
    if audio_bytes.len() < 64 {
        return Err("ElevenLabs 未回傳有效音訊資料".to_string());
    }

    let out_owned = out_wav_path.to_string();
    let bytes_vec = audio_bytes.to_vec();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        if let Some(parent) = std::path::Path::new(&out_owned).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let tmp_mp3 = format!("{out_owned}.el_raw.mp3");
        std::fs::write(&tmp_mp3, &bytes_vec).map_err(|e| e.to_string())?;
        let ff = crate::audio::hidden_command(crate::audio::ffmpeg_bin())
            .args([
                "-y",
                "-i",
                &tmp_mp3,
                "-ar",
                "24000",
                "-ac",
                "1",
                "-c:a",
                "pcm_s16le",
                &out_owned,
            ])
            .output()
            .map_err(|e| format!("ffmpeg 轉換 ElevenLabs 音訊失敗：{e}"))?;
        let _ = std::fs::remove_file(&tmp_mp3);
        if !ff.status.success() {
            return Err(format!(
                "ffmpeg 轉檔失敗：{}",
                String::from_utf8_lossy(&ff.stderr)
            ));
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("ElevenLabs 轉檔任務異常：{e}"))?
}

/// Generate AI music via ElevenLabs official `POST /v1/music` REST API (shares `xi-api-key`).
pub async fn generate_elevenlabs_music(
    api_key: &str,
    model_id: &str,
    prompt: &str,
    instrumental: bool,
    target_duration_sec: Option<f64>,
    out_mp3_path: &str,
) -> Result<f64, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請先於「偏好設定 → TTS 引擎與 API」填入 ElevenLabs API Key".to_string());
    }
    let clean_prompt = prompt.trim();
    if clean_prompt.is_empty() {
        return Err("請輸入想生成的配樂風格描述".to_string());
    }
    let api_model = match model_id.trim() {
        "elevenlabs_music_v1" | "music_v1" => "music_v1",
        _ => "music_v2",
    };
    let dur_sec = target_duration_sec.unwrap_or(30.0).clamp(3.0, 240.0);
    let music_length_ms = (dur_sec * 1000.0).round() as u64;

    let payload = json!({
        "prompt": clean_prompt,
        "music_length_ms": music_length_ms,
        "force_instrumental": instrumental,
        "model_id": api_model
    });

    let resp = crate::http::long_client()
        .post(format!("{ELEVENLABS_API_BASE}/music"))
        .header("xi-api-key", key)
        .header("Accept", "audio/mpeg")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("ElevenLabs Music API 連線失敗：{e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        let detail = serde_json::from_str::<Value>(&body)
            .ok()
            .and_then(|v| {
                v.pointer("/detail/message")
                    .or_else(|| v.get("detail"))
                    .and_then(Value::as_str)
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| body.chars().take(240).collect());
        return Err(format!("ElevenLabs Music 生成失敗（HTTP {status}）：{detail}"));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("讀取 ElevenLabs Music 音訊失敗：{e}"))?;
    if bytes.len() < 128 {
        return Err("ElevenLabs Music 未回傳有效音訊資料".to_string());
    }

    let out_owned = out_mp3_path.to_string();
    let bytes_vec = bytes.to_vec();
    tokio::task::spawn_blocking(move || -> Result<f64, String> {
        if let Some(parent) = std::path::Path::new(&out_owned).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&out_owned, &bytes_vec).map_err(|e| format!("寫入音樂檔失敗：{e}"))?;
        let probed = crate::audio::hidden_command(crate::audio::ffprobe_bin())
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "default=noprint_wrappers=1:nokey=1",
                &out_owned,
            ])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<f64>().ok())
            .filter(|d| d.is_finite() && *d > 0.0);
        Ok(probed.unwrap_or(dur_sec))
    })
    .await
    .map_err(|e| format!("ElevenLabs Music 儲存任務異常：{e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v3_snaps_stability_and_translates_tags_while_v2_strips_tags() {
        assert_eq!(snap_v3_stability(0.1), 0.0);
        assert_eq!(snap_v3_stability(0.5), 0.5);
        assert_eq!(snap_v3_stability(0.9), 1.0);

        let v3_txt = prepare_elevenlabs_text("<whispers>悄悄說 <laugh>", "eleven_v3");
        assert_eq!(v3_txt, "[whispers]悄悄說 [laughs]");

        let v2_txt = prepare_elevenlabs_text("<whispers>悄悄說 [laughs]", "eleven_multilingual_v2");
        assert_eq!(v2_txt, "悄悄說");

        let v3_cfg = build_voice_settings_json("eleven_v3", 0.35, 0.8, 0.5, 1.05);
        assert_eq!(v3_cfg["stability"], 0.5);
        assert!(v3_cfg.get("style").is_none());

        let v2_cfg = build_voice_settings_json("eleven_multilingual_v2", 0.35, 0.8, 0.4, 1.05);
        assert_eq!(v2_cfg["stability"], 0.35);
        assert_eq!(v2_cfg["style"], 0.4);
        assert_eq!(v2_cfg["use_speaker_boost"], true);
    }

    #[tokio::test]
    async fn elevenlabs_mock_server_verifies_headers_and_wav_output() {
        use axum::{http::HeaderMap, routing::post, Json, Router};
        use std::sync::{Arc, Mutex};

        let mut wav = Vec::new();
        {
            let mut writer = hound::WavWriter::new(
                std::io::Cursor::new(&mut wav),
                hound::WavSpec {
                    channels: 2,
                    sample_rate: 44_100,
                    bits_per_sample: 16,
                    sample_format: hound::SampleFormat::Int,
                },
            )
            .unwrap();
            for _ in 0..4410 {
                writer.write_sample(800i16).unwrap();
                writer.write_sample(-800i16).unwrap();
            }
            writer.finalize().unwrap();
        }

        let captured = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
        let captured_post = Arc::clone(&captured);

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = Router::new().route(
            "/text-to-speech/{voice_id}",
            post(move |headers: HeaderMap, Json(body): Json<Value>| {
                let captured_post = Arc::clone(&captured_post);
                let wav = wav.clone();
                async move {
                    let key = headers
                        .get("xi-api-key")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    captured_post.lock().unwrap().push((key, body));
                    wav
                }
            }),
        );
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let out = std::env::temp_dir().join(format!("hvox_el_{}.wav", uuid::Uuid::new_v4()));
        synthesize_elevenlabs_wav_at(
            &format!("http://{addr}"),
            "sk_el_test",
            "eleven_v3",
            "EXAVITQu4vr4xnSDxMaL",
            "<sigh>你好 ElevenLabs",
            0.2,
            0.75,
            0.4,
            1.0,
            &out.to_string_lossy(),
        )
        .await
        .unwrap();

        let spec = hound::WavReader::open(&out).unwrap().spec();
        assert_eq!(spec.sample_rate, 24_000);
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.bits_per_sample, 16);

        let sent = captured.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, "sk_el_test");
        assert_eq!(sent[0].1["model_id"], "eleven_v3");
        assert_eq!(sent[0].1["text"], "[sighs]你好 ElevenLabs");
        assert_eq!(sent[0].1["voice_settings"]["stability"], 0.0);

        server.abort();
        let _ = std::fs::remove_file(out);
    }
}
