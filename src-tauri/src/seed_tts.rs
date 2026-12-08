use crate::models::VoiceProfile;
use base64::Engine;
use serde_json::{json, Value};
use std::process::Command;

pub fn prebuilt_seed_voices() -> Vec<VoiceProfile> {
    let items = [
        // Seed TTS 2.0 / 3.0 Universal Multilingual & Role Voices (uranus_bigtts)
        ("zh_female_vv_uranus_bigtts", "Vivi"),
        ("multi_female_sarah_v3_uranus_bigtts", "Sarah"),
        ("multi_male_alex_v3_uranus_bigtts", "Alex"),
        ("zh_female_xiaohe_uranus_bigtts", "Xiaohe"),
        ("zh_male_taocheng_uranus_bigtts", "Xiaotian"),
        ("zh_male_m191_uranus_bigtts", "Yunzhou"),
        ("zh_male_liufei_uranus_bigtts", "Felix"),
        ("zh_female_sophie_uranus_bigtts", "Sophie 2.0"),
        ("zh_female_qingxinnvsheng_uranus_bigtts", "Celeste"),
        ("zh_female_cancan_uranus_bigtts", "Cancan"),
        ("zh_female_sajiaoxuemei_uranus_bigtts", "Xuemei"),
        ("zh_female_tianmeixiaoyuan_uranus_bigtts", "Xiaoyuan"),
        ("zh_female_tianmeitaozi_uranus_bigtts", "Peach"),
        ("zh_female_shuangkuaisisi_uranus_bigtts", "Sisi 2.0"),
        ("zh_female_linjianvhai_uranus_bigtts", "Linjia"),
        ("zh_female_peiqi_uranus_bigtts", "Peppa"),
        ("zh_male_shaonianzixin_uranus_bigtts", "Brayan"),
        ("zh_male_ruyayichen_uranus_bigtts", "Yichen"),
        ("en_female_stokie_uranus_bigtts", "Stokie"),
        ("en_female_dacey_uranus_bigtts", "Dacey 2.0"),
        ("en_male_tim_uranus_bigtts", "Tim"),
        ("en_female_allison_uranus_bigtts", "Allison"),
        ("en_female_brittney_uranus_bigtts", "Brittney"),
        ("en_female_authoritative-british_uranus_bigtts", "Victoria"),
        // Seed TTS 1.0 Emotional, English & Multilingual Voices (mars/moon/wvae_bigtts)
        ("en_female_candice_emo_v2_mars_bigtts", "Candice"),
        ("en_female_skye_emo_v2_mars_bigtts", "Serena"),
        ("en_male_glen_emo_v2_mars_bigtts", "Glen"),
        ("en_male_sylus_emo_v2_mars_bigtts", "Sylus"),
        ("en_male_corey_emo_v2_mars_bigtts", "Corey"),
        ("en_female_nadia_tips_emo_v2_mars_bigtts", "Nadia"),
        ("en_female_lauren_moon_bigtts", "Lauren"),
        ("en_male_campaign_jamal_moon_bigtts", "Jamal"),
        ("en_male_smith_mars_bigtts", "Smith"),
        ("zh_female_shuangkuaisisi_moon_bigtts", "Sisi"),
        ("zh_male_wennuanahu_moon_bigtts", "Ahu"),
        ("zh_male_jingqiangkun_moon_bigtts", "Kun"),
        ("multi_female_sophie_conversation_moon_bigtts", "Sophie"),
        ("multi_female_maomao_conversation_wvae_bigtts", "Maomao"),
        ("multi_male_wanqudashu_moon_bigtts", "Wanqu"),
        ("en_female_dacey_conversation_wvae_bigtts", "Dacey"),
    ];
    items
        .iter()
        .map(|(id, name)| VoiceProfile {
            id: format!("seed_{id}"),
            display_name: name.to_string(),
            kind: "seed_prebuilt".to_string(),
            google_voice_id: id.to_string(),
            language_code: "multi".to_string(),
            source_audio_path: None,
            consent_audio_path: None,
            expire_time: None,
        })
        .collect()
}

/// Convert ALL 25 official Gemini `<tag>` inline tags into exact Seed TTS 3.0 `[tag]` equivalents and strip unknown `<...>`.
pub fn sanitize_text_for_seed(input: &str) -> String {
    let mut s = input.to_string();
    let pairs = [
        ("<chuckle>", "[chuckles]"),
        ("<laugh>", "[laughs]"),
        ("<giggle>", "[giggles]"),
        ("<snicker>", "[chuckles]"),
        ("<cheer>", "[excited]"),
        ("<short pause>", " "),
        ("<medium pause>", " ... "),
        ("<long pause>", " ... "),
        ("<breath>", "[inhales]"),
        ("<heavy breath>", "[inhales deeply]"),
        ("<exhales>", "[exhales]"),
        ("<sigh>", "[sighs]"),
        ("<phew>", "[exhales sharply]"),
        ("<yawn>", "[yawns]"),
        ("<gasp>", "[gasps]"),
        ("<tsk>", "[clicks tongue]"),
        ("<pff>", "[scoffs]"),
        ("<groan>", "[groans]"),
        ("<snort>", "[scoffs]"),
        ("<argh>", "[frustrated]"),
        ("<sob>", "[sobs]"),
        ("<throat-clearing>", "[clears throat]"),
        ("<cough>", "[coughs]"),
        ("<sneeze>", "[sneezes]"),
        ("<whispers>", "[whispering]"),
        ("<whisper>", "[whispering]"),
        ("<shout>", "[shouting]"),
    ];
    for (from, to) in pairs {
        s = s.replace(from, to);
    }
    // Strip any remaining <...> angle-bracket tags so Seed never reads them aloud
    let mut out = String::with_capacity(s.len());
    let mut in_angle = false;
    for ch in s.chars() {
        if ch == '<' {
            in_angle = true;
        } else if ch == '>' && in_angle {
            in_angle = false;
        } else if !in_angle {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

/// Convert Seed `[tag]` inline tags into Gemini `<tag>` equivalents and strip unknown `[...]`.
pub fn sanitize_text_for_gemini(input: &str) -> String {
    let mut s = input.to_string();
    let pairs = [
        ("[laughs]", "<laugh>"),
        ("[chuckles]", "<chuckle>"),
        ("[giggles]", "<giggle>"),
        ("[sighs]", "<sigh>"),
        ("[gasps]", "<gasp>"),
        ("[whispering]", "<whispers>"),
        ("[shouting]", "<shout>"),
        ("[inhales]", "<breath>"),
        ("[inhales deeply]", "<heavy breath>"),
        ("[exhales]", "<exhales>"),
        ("[exhales sharply]", "<phew>"),
        ("[yawns]", "<yawn>"),
        ("[clicks tongue]", "<tsk>"),
        ("[scoffs]", "<pff>"),
        ("[groans]", "<groan>"),
        ("[sobs]", "<sob>"),
        ("[clears throat]", "<throat-clearing>"),
        ("[coughs]", "<cough>"),
        ("[sneezes]", "<sneeze>"),
    ];
    for (from, to) in pairs {
        s = s.replace(from, to);
    }
    let mut out = String::with_capacity(s.len());
    let mut in_bracket = false;
    for ch in s.chars() {
        if ch == '[' {
            in_bracket = true;
        } else if ch == ']' && in_bracket {
            in_bracket = false;
        } else if !in_bracket {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

fn seed_endpoint(region: &str) -> &'static str {
    if region.eq_ignore_ascii_case("volcengine") {
        "https://openspeech.bytedance.com/api/v3/tts/unidirectional"
    } else {
        "https://voice.ap-southeast-1.bytepluses.com/api/v3/tts/unidirectional"
    }
}

pub async fn synthesize_seed_wav(
    api_key: &str,
    app_id: &str,
    region: &str,
    resource_id: &str,
    speaker: &str,
    tts_text: &str,
    context_text: &str,
    out_wav_path: &str,
) -> Result<(), String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請先在偏好設定填入 Seed TTS 3.0 API Key".to_string());
    }
    let res_id = if resource_id.trim().is_empty() {
        "seed-tts-3.0"
    } else {
        resource_id.trim()
    };
    let clean_text = sanitize_text_for_seed(tts_text);
    if clean_text.is_empty() {
        return Err("台詞內容為空".to_string());
    }

    let mut req_params = json!({
        "text": clean_text,
        "speaker": speaker,
        "audio_params": {
            "format": "mp3",
            "sample_rate": 24000,
            "speech_rate": 0,
            "loudness_rate": 0
        }
    });
    if !context_text.trim().is_empty() {
        req_params["additions"] = json!(json!({
            "context_texts": [context_text.trim()]
        })
        .to_string());
    }

    let payload = json!({
        "user": { "uid": "heliovox-studio" },
        "req_params": req_params
    });

    let effective_res_id = if speaker.ends_with("_moon_bigtts")
        || speaker.ends_with("_mars_bigtts")
        || speaker.ends_with("_wvae_bigtts")
    {
        "seed-tts-1.0"
    } else {
        res_id
    };

    let client = crate::http::long_client();
    let req_id = uuid::Uuid::new_v4().to_string();
    let mut rb = client
        .post(seed_endpoint(region))
        .header("Content-Type", "application/json")
        .header("X-Api-Resource-Id", effective_res_id)
        .header("X-Api-Request-Id", &req_id);

    if !app_id.trim().is_empty() {
        rb = rb
            .header("X-Api-App-Id", app_id.trim())
            .header("X-Api-Access-Key", key);
    } else {
        rb = rb.header("X-Api-Key", key);
    }

    let resp = rb
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Seed TTS 連線失敗: {e}"))?;

    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Seed TTS API 錯誤 ({status}): {}", &body_text[..body_text.len().min(360)]));
    }

    // Parse NDJSON / chunked JSON lines and concatenate base64 audio payloads
    let mut mp3_bytes: Vec<u8> = Vec::new();
    let mut last_err: Option<String> = None;
    for raw_line in body_text.lines() {
        let line = raw_line.trim().trim_start_matches("data:").trim();
        if line.is_empty() || line == "[DONE]" {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            if let Some(code) = v.get("code").and_then(|c| c.as_i64()) {
                if code != 0 && code != 20000000 {
                    let msg = v
                        .get("message")
                        .and_then(|m| m.as_str())
                        .unwrap_or("Unknown Seed TTS error");
                    last_err = Some(format!("Seed TTS 錯誤 ({code}): {msg}"));
                }
            }
            if let Some(b64) = v.get("data").and_then(|d| d.as_str()) {
                if !b64.is_empty() {
                    if let Ok(chunk) = base64::engine::general_purpose::STANDARD.decode(b64) {
                        mp3_bytes.extend_from_slice(&chunk);
                    }
                }
            }
        }
    }

    if mp3_bytes.is_empty() {
        return Err(last_err.unwrap_or_else(|| {
            format!(
                "Seed TTS 未回傳音訊資料: {}",
                &body_text[..body_text.len().min(300)]
            )
        }));
    }

    let out_owned = out_wav_path.to_string();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let tmp_mp3 = format!("{out_owned}.seed.mp3");
        std::fs::write(&tmp_mp3, &mp3_bytes).map_err(|e| format!("寫入暫存 MP3 失敗: {e}"))?;
        let status_ff = Command::new(crate::audio::ffmpeg_bin())
            .args(["-y", "-i", &tmp_mp3, "-ar", "24000", "-ac", "1", "-c:a", "pcm_s16le", &out_owned])
            .output()
            .map_err(|e| format!("FFmpeg 轉檔失敗: {e}"))?;
        let _ = std::fs::remove_file(&tmp_mp3);
        if !status_ff.status.success() {
            return Err(format!(
                "FFmpeg 轉檔 WAV 失敗: {}",
                String::from_utf8_lossy(&status_ff.stderr)
            ));
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("Seed TTS 轉檔任務異常: {e}"))?
}

pub async fn test_seed_connection(
    api_key: &str,
    app_id: &str,
    region: &str,
    resource_id: &str,
) -> Result<String, String> {
    let tmp = std::env::temp_dir().join(format!("hvox_seed_test_{}.wav", uuid::Uuid::new_v4()));
    let tmp_str = tmp.to_string_lossy().to_string();
    let res = synthesize_seed_wav(
        api_key,
        app_id,
        region,
        resource_id,
        "zh_female_vv_uranus_bigtts",
        "Hello, HelioVox.",
        "",
        &tmp_str,
    )
    .await;
    let _ = std::fs::remove_file(&tmp);
    res.map(|_| "連線成功！Seed TTS 3.0 API Key 驗證通過".to_string())
}
