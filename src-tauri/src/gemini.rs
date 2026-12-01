use crate::audio::convert_to_24k_mono_wav;
use crate::models::VoiceProfile;
use base64::Engine;
use serde_json::{json, Value};
use std::path::Path;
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
    let client = reqwest::Client::new();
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

pub async fn synthesize_line_wav(
    api_key: &str,
    model: &str,
    voice_id: &str,
    tts_text: &str,
    style: &str,
    out_wav_path: &str,
) -> Result<(), String> {
    let client = reqwest::Client::new();
    let style_clean = if style.trim().is_empty() {
        "natural Taiwanese Mandarin podcast tone, warm and conversational, no mainland er-hua".to_string()
    } else {
        format!("{}, natural Taiwanese Mandarin podcast tone", style.trim())
    };

    let payload = json!({
        "model": model,
        "input": [{
            "type": "user_input",
            "content": [{
                "type": "text",
                "text": tts_text,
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
                "language": "zh-TW"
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
            if item.get("type").and_then(|t| t.as_str()) == Some("audio") {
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
                        if item.get("type").and_then(|t| t.as_str()) == Some("audio") {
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

    let client = reqwest::Client::new();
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
    let client = reqwest::Client::new();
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
