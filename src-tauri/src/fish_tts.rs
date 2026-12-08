use crate::models::VoiceProfile;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishCatalogVoice {
    pub id: String,
    pub title: String,
    pub description: String,
    pub languages: Vec<String>,
    pub tags: Vec<String>,
    pub task_count: u64,
    pub like_count: u64,
    pub is_self: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishCatalogPage {
    pub total: u64,
    pub page_number: u32,
    pub page_size: u32,
    pub items: Vec<FishCatalogVoice>,
}

pub fn prebuilt_fish_voices() -> Vec<VoiceProfile> {
    let items = [
        ("default", "S3 Pro Default", "multi"),
        ("933563129e564b19a115bedd57b7406a", "Sarah (Fish)", "en"),
        ("e58b0d7efca34eb38d5c4985e378abcb", "Gentle Narrator (ZH)", "zh"),
        ("802e3bc2b27e49c2995d23ef70e6ac89", "Energetic Male", "en"),
        ("7f92f8afb8ec43bf81429cc1c9199cb1", "AD Host (ZH)", "zh"),
        ("54e3a85ac9594ffa83264b8a494b901b", "SpongeBob Style", "en"),
    ];
    items
        .iter()
        .map(|(id, name, lang)| VoiceProfile {
            id: format!("fish_{id}"),
            display_name: name.to_string(),
            kind: "fish_prebuilt".to_string(),
            google_voice_id: id.to_string(),
            language_code: lang.to_string(),
            source_audio_path: None,
            consent_audio_path: None,
            expire_time: None,
        })
        .collect()
}

pub async fn search_fish_catalog(
    api_key: &str,
    page_number: u32,
    page_size: u32,
    sort_by: &str,
    self_only: bool,
    title_query: Option<&str>,
    language: Option<&str>,
    tag: Option<&str>,
) -> Result<FishCatalogPage, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請先於偏好設定填入 Fish Audio API Key".to_string());
    }
    let page = page_number.max(1);
    let size = page_size.clamp(1, 50);
    let sort = if sort_by.trim().is_empty() {
        if self_only { "created_at" } else { "task_count" }
    } else {
        sort_by.trim()
    };

    let mut url = format!(
        "https://api.fish.audio/model?page_number={page}&page_size={size}&sort_by={}",
        urlencoding_simple(sort)
    );
    if self_only {
        url.push_str("&self=true");
    }
    if let Some(q) = title_query {
        let qt = q.trim();
        if !qt.is_empty() {
            url.push_str("&title=");
            url.push_str(&urlencoding_simple(qt));
        }
    }
    if let Some(lang) = language {
        let lt = lang.trim();
        if !lt.is_empty() && lt != "all" {
            url.push_str("&language=");
            url.push_str(&urlencoding_simple(lt));
        }
    }
    if let Some(tg) = tag {
        let tt = tg.trim();
        if !tt.is_empty() && tt != "all" {
            url.push_str("&tag=");
            url.push_str(&urlencoding_simple(tt));
        }
    }

    let client = crate::http::long_client();
    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {key}"))
        .send()
        .await
        .map_err(|e| format!("Fish Audio 聲線庫查詢失敗: {e}"))?;

    let status = resp.status();
    let txt = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(format!(
            "Fish Audio API 錯誤 ({status}): {}",
            &txt[..txt.len().min(300)]
        ));
    }
    let v: Value = serde_json::from_str(&txt).map_err(|e| format!("JSON 解析失敗: {e}"))?;
    let total = v.get("total").and_then(|x| x.as_u64()).unwrap_or(0);
    let arr = v
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();

    let mut items = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(mid) = item.get("_id").and_then(|s| s.as_str()) else {
            continue;
        };
        let title = item
            .get("title")
            .and_then(|s| s.as_str())
            .unwrap_or(mid)
            .trim()
            .to_string();
        let description = item
            .get("description")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .trim()
            .chars()
            .take(120)
            .collect::<String>();
        let languages = item
            .get("languages")
            .and_then(|a| a.as_array())
            .map(|xs| {
                xs.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .take(4)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let tags = item
            .get("tags")
            .and_then(|a| a.as_array())
            .map(|xs| {
                xs.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .take(5)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let task_count = item.get("task_count").and_then(|x| x.as_u64()).unwrap_or(0);
        let like_count = item.get("like_count").and_then(|x| x.as_u64()).unwrap_or(0);
        items.push(FishCatalogVoice {
            id: mid.to_string(),
            title,
            description,
            languages,
            tags,
            task_count,
            like_count,
            is_self: self_only,
        });
    }

    Ok(FishCatalogPage {
        total,
        page_number: page,
        page_size: size,
        items,
    })
}

fn urlencoding_simple(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub async fn synthesize_fish_wav(
    api_key: &str,
    model: &str,
    reference_id: &str,
    tts_text: &str,
    out_wav_path: &str,
) -> Result<(), String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請先於偏好設定填入 Fish Audio API Key".to_string());
    }
    let clean_text = crate::seed_tts::sanitize_text_for_seed(tts_text);
    if clean_text.is_empty() {
        return Err("台詞內容為空".to_string());
    }
    let eff_model = if model.trim().is_empty() {
        "s3-pro-free"
    } else {
        model.trim()
    };

    let mut body = json!({
        "text": clean_text,
        "format": "wav",
        "normalize": true
    });
    let ref_id = reference_id.trim();
    if !ref_id.is_empty() && ref_id != "default" {
        body["reference_id"] = json!(ref_id);
    }

    let client = crate::http::long_client();
    let resp = client
        .post("https://api.fish.audio/v1/tts")
        .header("Authorization", format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .header("model", eff_model)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Fish Audio 連線失敗: {e}"))?;

    let status = resp.status();
    if !status.is_success() {
        let err_txt = resp.text().await.unwrap_or_default();
        return Err(format!(
            "Fish Audio API 錯誤 ({status}): {}",
            &err_txt[..err_txt.len().min(360)]
        ));
    }

    let wav_bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("讀取 Fish Audio 音訊失敗: {e}"))?;
    if wav_bytes.len() < 64 {
        return Err("Fish Audio 未回傳有效音訊資料".to_string());
    }

    let out_owned = out_wav_path.to_string();
    let wav_vec = wav_bytes.to_vec();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        if let Some(parent) = std::path::Path::new(&out_owned).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let tmp_in = format!("{out_owned}.fish_raw.wav");
        std::fs::write(&tmp_in, &wav_vec).map_err(|e| e.to_string())?;

        let ff = Command::new(crate::audio::ffmpeg_bin())
            .args([
                "-y",
                "-i",
                &tmp_in,
                "-ar",
                "24000",
                "-ac",
                "1",
                "-c:a",
                "pcm_s16le",
                &out_owned,
            ])
            .output()
            .map_err(|e| format!("ffmpeg 轉換 Fish Audio 音訊失敗: {e}"))?;
        let _ = std::fs::remove_file(&tmp_in);
        if !ff.status.success() {
            return Err(format!(
                "ffmpeg 轉換失敗: {}",
                String::from_utf8_lossy(&ff.stderr)
            ));
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("Fish Audio 轉檔任務異常: {e}"))?
}

pub async fn test_fish_connection(api_key: &str, model: &str) -> Result<String, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("請輸入 Fish Audio API Key".to_string());
    }
    let client = crate::http::long_client();
    let resp = client
        .get("https://api.fish.audio/model?page_size=1&sort_by=task_count")
        .header("Authorization", format!("Bearer {key}"))
        .send()
        .await
        .map_err(|e| format!("連線失敗: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        let txt = resp.text().await.unwrap_or_default();
        return Err(format!("驗證失敗 ({status}): {}", &txt[..txt.len().min(200)]));
    }
    let eff_model = if model.trim().is_empty() {
        "s3-pro-free"
    } else {
        model.trim()
    };
    Ok(format!("Fish Audio 連線成功 ({eff_model})"))
}
