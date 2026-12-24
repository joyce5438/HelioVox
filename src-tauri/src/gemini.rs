use crate::audio::convert_to_24k_mono_wav;
use crate::models::VoiceProfile;
use base64::Engine;
use serde_json::{json, Value};
use std::path::Path;
#[cfg(target_os = "macos")]
use std::process::Command;

pub fn decode_keychain_secret(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(b64) = trimmed.strip_prefix("go-keyring-base64:") {
        if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) {
            if let Ok(decoded) = String::from_utf8(bytes) {
                return decoded.trim().to_string();
            }
        }
    }
    trimmed.to_string()
}

pub fn detect_keychain_api_key() -> Option<String> {
    if let Ok(k) = std::env::var("GEMINI_API_KEY") {
        let d = decode_keychain_secret(&k);
        if !d.is_empty() {
            return Some(d);
        }
    }
    // Check macOS keychain entry written by gemini-api CLI
    #[cfg(target_os = "macos")]
    for service in ["gemini-api", "GEMINI_API_KEY"] {
        if let Ok(out) = Command::new("security")
            .args(["find-generic-password", "-s", service, "-w"])
            .output()
        {
            if out.status.success() {
                let s = decode_keychain_secret(&String::from_utf8_lossy(&out.stdout));
                if !s.is_empty() {
                    return Some(s);
                }
            }
        }
    }
    None
}

pub async fn test_api_key(api_key: &str) -> Result<String, String> {
    let clean = decode_keychain_secret(api_key);
    if clean.is_empty() {
        return Err("API Key 為空".to_string());
    }
    let client = crate::http::client();
    let resp = client
        .get("https://generativelanguage.googleapis.com/v1beta/voices?pageSize=1")
        .header("x-goog-api-key", &clean)
        .send()
        .await
        .map_err(|e| format!("連線失敗: {e}"))?;
    if resp.status().is_success() {
        Ok("連線成功！API Key 有效，可正常呼叫 Gemini 3.8 Flash TTS".to_string())
    } else {
        let code = resp.status();
        let body = resp.text().await.unwrap_or_default();
        Err(format!("API Key 驗證失敗 ({code}): {body}"))
    }
}

fn detect_tts_language(text: &str) -> &'static str {
    let mut has_han = false;
    let mut has_kana = false;
    let mut has_hangul = false;
    for ch in text.chars() {
        let u = ch as u32;
        if (0x3040..=0x30FF).contains(&u) {
            has_kana = true;
        } else if (0xAC00..=0xD7AF).contains(&u) || (0x1100..=0x11FF).contains(&u) {
            has_hangul = true;
        } else if (0x4E00..=0x9FFF).contains(&u) || (0x3400..=0x4DBF).contains(&u) {
            has_han = true;
        }
    }
    if has_kana {
        "ja-JP"
    } else if has_hangul {
        "ko-KR"
    } else if has_han {
        "zh-TW"
    } else {
        "en-US"
    }
}

pub async fn synthesize_line_wav(
    api_key: &str,
    model: &str,
    voice_id: &str,
    tts_text: &str,
    style: &str,
    out_wav_path: &str,
) -> Result<(), String> {
    let client = crate::http::long_client();
    let tts_clean = crate::seed_tts::sanitize_text_for_gemini(tts_text);
    let lang = detect_tts_language(&tts_clean);
    let style_clean = if style.trim().is_empty() {
        if lang == "zh-TW" {
            "natural Taiwanese Mandarin podcast tone, warm and conversational, no mainland er-hua".to_string()
        } else {
            "natural warm conversational podcast tone".to_string()
        }
    } else if lang == "zh-TW" {
        format!("{}, natural Taiwanese Mandarin podcast tone", style.trim())
    } else {
        style.trim().to_string()
    };

    let payload = json!({
        "model": model,
        "input": [{
            "type": "user_input",
            "content": [{
                "type": "text",
                "text": tts_clean,
                "annotations": [{
                    "type": "speech_metadata",
                    "style": style_clean
                }]
            }]
        }],
        "response_modalities": ["audio"],
        "generation_config": {
            "speech_config": [{
                "voice": voice_id,
                "language": lang
            }]
        }
    });

    let resp = client
        .post("https://generativelanguage.googleapis.com/v1beta/interactions")
        .header("x-goog-api-key", api_key)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Gemini API request failed: {e}"))?;

    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Gemini TTS error ({status}): {body_text}"));
    }

    let v: Value =
        serde_json::from_str(&body_text).map_err(|e| format!("JSON parse error: {e}"))?;

    // Extract base64 audio from interactions response (outputs[].data or steps[].model_output)
    let b64_audio = find_audio_b64(&v)
        .ok_or_else(|| format!("Gemini response contained no audio payload: {}", &body_text[..body_text.len().min(400)]))?;

    let raw_bytes = base64::engine::general_purpose::STANDARD
        .decode(b64_audio)
        .map_err(|e| format!("base64 decode failed: {e}"))?;

    // If raw PCM (no RIFF header), wrap in 24kHz mono 16-bit WAV
    if raw_bytes.len() >= 4 && &raw_bytes[0..4] == b"RIFF" {
        std::fs::write(out_wav_path, &raw_bytes).map_err(|e| format!("write wav failed: {e}"))?;
    } else {
        write_pcm16_wav(out_wav_path, &raw_bytes, 24000)?;
    }
    Ok(())
}

fn find_audio_b64(v: &Value) -> Option<&str> {
    if let Some(arr) = v.get("outputs").and_then(|o| o.as_array()) {
        for item in arr {
            let is_audio = item.get("type").and_then(|t| t.as_str()) == Some("audio")
                || item
                    .get("mime_type")
                    .and_then(|m| m.as_str())
                    .map(|m| m.starts_with("audio/"))
                    .unwrap_or(false);
            if is_audio {
                if let Some(d) = item.get("data").and_then(|d| d.as_str()) {
                    return Some(d);
                }
            }
        }
    }
    if let Some(steps) = v.get("steps").and_then(|s| s.as_array()) {
        for step in steps {
            for content_opt in [
                step.get("content").and_then(|c| c.as_array()),
                step.pointer("/model_output/content").and_then(|c| c.as_array()),
            ] {
                if let Some(content) = content_opt {
                    for item in content {
                        let is_audio = item.get("type").and_then(|t| t.as_str()) == Some("audio")
                            || item
                                .get("mime_type")
                                .and_then(|m| m.as_str())
                                .map(|m| m.starts_with("audio/"))
                                .unwrap_or(false);
                        if is_audio {
                            if let Some(d) = item.get("data").and_then(|d| d.as_str()) {
                                return Some(d);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn probe_media_duration_sec(path: &str) -> Option<f64> {
    let out = crate::audio::hidden_command(crate::audio::ffprobe_bin())
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|d| d.is_finite() && *d > 0.0)
}

pub async fn generate_lyria_music(
    api_key: &str,
    model: &str,
    prompt: &str,
    instrumental: bool,
    target_duration_sec: Option<f64>,
    out_mp3_path: &str,
) -> Result<f64, String> {
    let clean_key = decode_keychain_secret(api_key);
    if clean_key.is_empty() {
        return Err("請先於「偏好設定 → AI 引擎與金鑰」設定 GEMINI_API_KEY".to_string());
    }
    let trimmed_prompt = prompt.trim();
    if trimmed_prompt.is_empty() {
        return Err("請輸入想生成的配樂風格描述（例如：Lo-Fi 咖啡廳鋼琴 90 BPM 無人聲）".to_string());
    }

    let model_id = match model.trim() {
        "lyria-4" => "lyria-4",
        "lyria-3.5" | "lyria-3-pro-preview" => "lyria-3.5",
        _ => "lyria-3-clip-preview",
    };

    let mut final_prompt = trimmed_prompt.to_string();
    let lower = trimmed_prompt.to_lowercase();
    if instrumental
        && !lower.contains("instrumental")
        && !lower.contains("no vocal")
        && !trimmed_prompt.contains("無人聲")
        && !trimmed_prompt.contains("純音樂")
    {
        final_prompt.push_str(". Instrumental only, no vocals.");
    }
    if let Some(sec) = target_duration_sec {
        if sec >= 3.0 && (model_id == "lyria-3.5" || model_id == "lyria-4") {
            final_prompt.push_str(&format!(
                " Target duration: approximately {} seconds.",
                sec.round() as u32
            ));
        }
    }

    let client = crate::http::long_client();

    let payload = json!({
        "model": model_id,
        "input": final_prompt
    });

    let resp = client
        .post("https://generativelanguage.googleapis.com/v1beta/interactions")
        .header("x-goog-api-key", &clean_key)
        .header("Content-Type", "application/json")
        .header("Api-Revision", "2026-05-20")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Lyria API 連線失敗: {e}"))?;

    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Lyria API 錯誤 ({status}): {body_text}"));
    }

    let v: Value =
        serde_json::from_str(&body_text).map_err(|e| format!("Lyria 回應解析失敗: {e}"))?;
    let b64_audio = find_audio_b64(&v).ok_or_else(|| {
        format!(
            "Lyria 回應中未包含音訊資料: {}",
            &body_text[..body_text.len().min(400)]
        )
    })?;

    let raw_bytes = base64::engine::general_purpose::STANDARD
        .decode(b64_audio)
        .map_err(|e| format!("Lyria 音訊解碼失敗: {e}"))?;

    let out_owned = out_mp3_path.to_string();
    tokio::task::spawn_blocking(move || -> Result<f64, String> {
        if let Some(parent) = Path::new(&out_owned).parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let raw_tmp = format!("{out_owned}.raw.mp3");
        std::fs::write(&raw_tmp, &raw_bytes).map_err(|e| format!("寫入暫存音訊失敗: {e}"))?;

        let raw_dur = probe_media_duration_sec(&raw_tmp).unwrap_or(30.0);
        let mut final_dur = raw_dur;

        if let Some(target) = target_duration_sec {
            let clamped = target.clamp(2.0, 300.0);
            if raw_dur > clamped + 0.4 {
                let fade_d = (clamped * 0.14).clamp(0.4, 1.5);
                let fade_st = (clamped - fade_d).max(0.0);
                let af = format!("afade=t=out:st={fade_st:.3}:d={fade_d:.3}");
                let out = crate::audio::hidden_command(crate::audio::ffmpeg_bin())
                    .args([
                        "-y",
                        "-i",
                        &raw_tmp,
                        "-t",
                        &format!("{clamped:.3}"),
                        "-af",
                        &af,
                        "-c:a",
                        "libmp3lame",
                        "-b:a",
                        "192k",
                        &out_owned,
                    ])
                    .output();
                if let Ok(res) = out {
                    if res.status.success() {
                        let _ = std::fs::remove_file(&raw_tmp);
                        final_dur = probe_media_duration_sec(&out_owned).unwrap_or(clamped);
                        return Ok(final_dur);
                    }
                }
            }
        }

        crate::storage::replace_file(Path::new(&raw_tmp), Path::new(&out_owned))
            .or_else(|error| {
                #[cfg(target_os = "windows")]
                { Err(error) }
                #[cfg(not(target_os = "windows"))]
                {
                    let _ = error;
                    std::fs::copy(&raw_tmp, &out_owned)?;
                    let _ = std::fs::remove_file(&raw_tmp);
                    Ok::<(), std::io::Error>(())
                }
            })
            .map_err(|e| format!("儲存 AI 配樂檔案失敗: {e}"))?;

        Ok(final_dur)
    })
    .await
    .map_err(|e| format!("Lyria 轉檔任務異常: {e}"))?
}

fn write_pcm16_wav(path: &str, pcm: &[u8], sample_rate: u32) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer =
        hound::WavWriter::create(path, spec).map_err(|e| format!("wav create error: {e}"))?;
    for chunk in pcm.chunks_exact(2) {
        let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
        writer
            .write_sample(sample)
            .map_err(|e| format!("wav write error: {e}"))?;
    }
    writer.finalize().map_err(|e| format!("wav finalize error: {e}"))
}

pub async fn create_replicated_voice(
    api_key: &str,
    display_name: &str,
    language_code: &str,
    source_path: &str,
    consent_path: &str,
    voices_dir: &Path,
) -> Result<VoiceProfile, String> {
    std::fs::create_dir_all(voices_dir).map_err(|e| e.to_string())?;
    let id = uuid::Uuid::new_v4().to_string();
    let src_wav = voices_dir.join(format!("{id}_source.wav"));
    let con_wav = voices_dir.join(format!("{id}_consent.wav"));

    convert_to_24k_mono_wav(source_path, src_wav.to_str().unwrap())?;
    convert_to_24k_mono_wav(consent_path, con_wav.to_str().unwrap())?;

    let src_b64 = base64::engine::general_purpose::STANDARD
        .encode(std::fs::read(&src_wav).map_err(|e| e.to_string())?);
    let con_b64 = base64::engine::general_purpose::STANDARD
        .encode(std::fs::read(&con_wav).map_err(|e| e.to_string())?);

    let payload = json!({
        "store": true,
        "voice": {
            "model": "gemini-3.8-flash-tts",
            "type": "replicated",
            "display_name": display_name,
            "language_code": language_code,
            "replicated": {
                "source_audio": { "mime_type": "audio/wav", "data": src_b64 },
                "consent_audio": { "mime_type": "audio/wav", "data": con_b64 }
            }
        }
    });

    let client = crate::http::long_client();
    let resp = client
        .post("https://generativelanguage.googleapis.com/v1beta/voices")
        .header("x-goog-api-key", api_key)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("CreateVoice request failed: {e}"))?;

    let status = resp.status();
    let txt = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("CreateVoice error ({status}): {txt}"));
    }
    let v: Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
    let google_id = v
        .get("id")
        .and_then(|s| s.as_str())
        .or_else(|| v.pointer("/voice/id").and_then(|s| s.as_str()))
        .ok_or_else(|| format!("CreateVoice missing id: {txt}"))?
        .to_string();
    let expire_time = v
        .get("expire_time")
        .and_then(|s| s.as_str())
        .map(String::from);

    Ok(VoiceProfile {
        id,
        display_name: display_name.to_string(),
        kind: "replicated".to_string(),
        google_voice_id: google_id,
        language_code: language_code.to_string(),
        source_audio_path: Some(src_wav.to_string_lossy().to_string()),
        consent_audio_path: Some(con_wav.to_string_lossy().to_string()),
        expire_time,
    })
}

pub async fn sync_google_replicated_voices(api_key: &str) -> Result<Vec<VoiceProfile>, String> {
    let client = crate::http::client();
    let resp = client
        .get("https://generativelanguage.googleapis.com/v1beta/voices?type=replicated")
        .header("x-goog-api-key", api_key)
        .send()
        .await
        .map_err(|e| format!("ListVoices failed: {e}"))?;
    let status = resp.status();
    let txt = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("ListVoices error ({status}): {txt}"));
    }
    let v: Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(arr) = v.get("voices").and_then(|a| a.as_array()) {
        for item in arr {
            if let Some(gid) = item.get("id").and_then(|s| s.as_str()) {
                out.push(VoiceProfile {
                    id: gid.to_string(),
                    display_name: item
                        .get("display_name")
                        .and_then(|s| s.as_str())
                        .unwrap_or(gid)
                        .to_string(),
                    kind: "replicated".to_string(),
                    google_voice_id: gid.to_string(),
                    language_code: item
                        .get("language_code")
                        .and_then(|s| s.as_str())
                        .unwrap_or("zh-TW")
                        .to_string(),
                    source_audio_path: None,
                    consent_audio_path: None,
                    expire_time: item
                        .get("expire_time")
                        .and_then(|s| s.as_str())
                        .map(String::from),
                });
            }
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TranslatedLineItem {
    pub id: String,
    pub display_text: String,
    pub tts_text: String,
    #[serde(default)]
    pub style: String,
}

pub async fn translate_script_lines(
    api_key: &str,
    target_language_name: &str,
    target_language_code: &str,
    lines: &[crate::models::ScriptLine],
) -> Result<Vec<TranslatedLineItem>, String> {
    if lines.is_empty() {
        return Ok(Vec::new());
    }
    let clean_key = decode_keychain_secret(api_key);
    if clean_key.is_empty() {
        return Err("請先在偏好設定填入 GEMINI_API_KEY".to_string());
    }

    let items_json: Vec<Value> = lines
        .iter()
        .map(|l| {
            json!({
                "id": l.id,
                "speaker": l.speaker_name,
                "display_text": l.display_text,
                "tts_text": if l.tts_text.trim().is_empty() { &l.display_text } else { &l.tts_text },
                "style": l.style,
            })
        })
        .collect();

    let prompt = format!(
        "You are a professional broadcast podcast script localizer and dubbing translator.\n\
         Translate all script lines below naturally into {target_language_name} ({target_language_code}).\n\
         Rules:\n\
         1. Make the dialogue sound natural, warm, and conversational in {target_language_name} (never stiff or literal).\n\
         2. Keep `display_text` clean for SRT subtitles (NO angle-bracket tags like <chuckle> or <short pause>).\n\
         3. In `tts_text`, STRICTLY preserve any Gemini inline vocal tags such as <chuckle>, <laugh>, <sigh>, <gasp>, <short pause>, <medium pause>, <long pause>, <breath>, <whisper>, etc. at their natural positions.\n\
         4. If `style` is non-empty, adapt it concisely in English for voice delivery in {target_language_name}; if empty, keep it empty.\n\
         5. Return ONLY a JSON array of objects with exact keys: `id`, `display_text`, `tts_text`, `style`, preserving the exact order and `id` of every input item.\n\n\
         Input JSON:\n{}",
        serde_json::to_string_pretty(&items_json).unwrap_or_default()
    );

    let client = crate::http::long_client();
    let url = "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.8-flash:generateContent";
    let body = json!({
        "contents": [{
            "role": "user",
            "parts": [{ "text": prompt }]
        }],
        "generationConfig": {
            "responseMimeType": "application/json",
            "temperature": 0.3
        }
    });

    let resp = client
        .post(url)
        .header("x-goog-api-key", &clean_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Gemini 翻譯請求失敗: {e}"))?;

    let status = resp.status();
    let txt = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!("Gemini 翻譯錯誤 ({status}): {txt}"));
    }

    let root: Value = serde_json::from_str(&txt).map_err(|e| format!("解析翻譯回應失敗: {e}"))?;
    let raw_text = root
        .pointer("/candidates/0/content/parts/0/text")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Gemini 翻譯未回傳內容".to_string())?;

    let trimmed = raw_text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let parsed: Vec<TranslatedLineItem> = serde_json::from_str(trimmed)
        .map_err(|e| format!("翻譯 JSON 格式解析失敗: {e}\n原始回應: {trimmed}"))?;
    Ok(parsed)
}
