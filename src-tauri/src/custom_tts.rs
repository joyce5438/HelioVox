//! Explicit OpenAI-compatible speech adapter. The user supplies the API root;
//! no server probing, process launch, package installation, or endpoint guessing.
use crate::models::{AppSettings, CustomEngine, CustomVoice};
use base64::Engine as _;
use reqwest::{RequestBuilder, Url};
use serde_json::{json, Value};

pub fn resolve<'a>(settings: &'a AppSettings, provider: &str) -> Result<&'a CustomEngine, String> {
    let id = provider
        .strip_prefix("custom:")
        .filter(|id| !id.is_empty())
        .ok_or_else(|| "Invalid custom engine provider; expected custom:<id>".to_string())?;
    settings.custom_engines.iter().find(|engine| engine.id == id)
        .ok_or_else(|| format!("Custom engine '{id}' is missing. Restore it in Preferences or choose another engine."))
}

/// Validate before dispatch so a typo or a removed engine never falls through to Gemini.
pub fn validate_provider(settings: &AppSettings, provider: &str) -> Result<(), String> {
    match provider {
        "gemini" | "seed" | "fish" | "elevenlabs" => Ok(()),
        custom if custom.starts_with("custom:") => resolve(settings, custom).map(|_| ()),
        _ => Err(format!(
            "Unknown TTS provider '{provider}'. Choose an engine in Preferences."
        )),
    }
}

pub fn endpoint(engine: &CustomEngine, path: &str) -> Result<Url, String> {
    let mut url = Url::parse(engine.base_url.trim())
        .map_err(|_| "Enter a valid custom engine API root URL".to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(
            "Custom engine API root must be an HTTP(S) URL without credentials, query, or fragment"
                .into(),
        );
    }
    let mut base_path = url.path().trim_end_matches('/');
    for suffix in ["/audio/speech", "/audio/voices", "/models"] {
        if let Some(stripped) = base_path.strip_suffix(suffix) {
            base_path = stripped.trim_end_matches('/');
            break;
        }
    }
    url.set_path(&format!("{base_path}/{path}"));
    Ok(url)
}

pub fn qwen_endpoint(engine: &CustomEngine) -> Result<Url, String> {
    let mut url = Url::parse(engine.base_url.trim())
        .map_err(|_| "請輸入有效的 Qwen DashScope API 網址".to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(
            "Qwen DashScope API 網址必須是有效的 HTTP(S) 網址（不可含帳密、查詢參數或 #）".into(),
        );
    }
    let mut base_path = url.path().trim_end_matches('/');
    for suffix in [
        "/services/aigc/multimodal-generation/generation",
        "/audio/speech",
    ] {
        if let Some(stripped) = base_path.strip_suffix(suffix) {
            base_path = stripped.trim_end_matches('/');
            break;
        }
    }
    if base_path.is_empty() {
        base_path = "/api/v1";
    }
    url.set_path(&format!(
        "{base_path}/services/aigc/multimodal-generation/generation"
    ));
    Ok(url)
}

async fn qwen_request_audio_json(
    engine: &CustomEngine,
    voice: &str,
    text: &str,
) -> Result<Value, String> {
    if engine.api_key.trim().is_empty() {
        return Err("請填入阿里雲 DashScope API Key（國際站或中國站）".into());
    }
    if engine.model.trim().is_empty() {
        return Err("請填入 Qwen TTS 模型名稱（例如 qwen3-tts-flash）".into());
    }
    if voice.trim().is_empty() {
        return Err("請為此軌道選擇 Qwen TTS 聲線（例如 Cherry）".into());
    }
    let input = plain_text(text);
    if input.is_empty() {
        return Err("移除語氣標籤後文字為空，無法合成語音".into());
    }
    let url = qwen_endpoint(engine)?;
    let resp = authorize(crate::http::long_client().post(url), engine)
        .json(&json!({
            "model": engine.model.trim(),
            "input": {
                "text": input,
                "voice": voice.trim(),
                "language_type": "Auto"
            }
        }))
        .send()
        .await
        .map_err(|e| format!("無法連線至 Qwen DashScope API：{e}"))?;

    let status = resp.status();
    let body_text = resp.text().await.unwrap_or_default();
    let parsed: Value = serde_json::from_str(&body_text).unwrap_or(Value::Null);
    if !status.is_success() {
        let code = parsed.get("code").and_then(Value::as_str).unwrap_or("");
        let msg = parsed.get("message").and_then(Value::as_str).unwrap_or("");
        if status.as_u16() == 401 || code.eq_ignore_ascii_case("InvalidApiKey") {
            return Err(format!(
                "Qwen DashScope 驗證失敗（HTTP {status}）。請確認 API Key 與區域節點（國際站新加坡 dashscope-intl.aliyuncs.com 或中國站北京 dashscope.aliyuncs.com）是否一致。"
            ));
        }
        if !code.is_empty() || !msg.is_empty() {
            return Err(format!("Qwen DashScope 錯誤（HTTP {status} · {code}）：{msg}"));
        }
        return Err(format!("Qwen DashScope 回傳錯誤 HTTP {status}，請檢查 API Key、區域節點與模型名稱。"));
    }
    Ok(parsed)
}

async fn synthesize_qwen_wav(
    engine: &CustomEngine,
    voice: &str,
    text: &str,
    output: &str,
) -> Result<(), String> {
    let parsed = qwen_request_audio_json(engine, voice, text).await?;
    let audio_obj = parsed
        .pointer("/output/audio")
        .ok_or_else(|| "Qwen DashScope 回應中缺少 output.audio 欄位".to_string())?;

    let raw_bytes: Vec<u8> = if let Some(url) = audio_obj
        .get("url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
    {
        let dl = crate::http::long_client()
            .get(url)
            .send()
            .await
            .map_err(|e| format!("下載 Qwen 生成音訊失敗：{e}"))?;
        if !dl.status().is_success() {
            return Err(format!("下載 Qwen 生成音訊失敗（HTTP {}）", dl.status()));
        }
        dl.bytes()
            .await
            .map_err(|e| format!("讀取 Qwen 音訊位元組失敗：{e}"))?
            .to_vec()
    } else if let Some(b64) = audio_obj
        .get("data")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        base64::engine::general_purpose::STANDARD
            .decode(b64)
            .map_err(|e| format!("解碼 Qwen Base64 音訊失敗：{e}"))?
    } else {
        return Err("Qwen DashScope 回應未包含有效的音訊 URL 或音訊資料".into());
    };

    if raw_bytes.is_empty() {
        return Err("Qwen DashScope 回傳空白音訊".into());
    }

    let out_owned = output.to_string();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let output_path = std::path::Path::new(&out_owned);
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let source = output_path.with_file_name(format!("qwen-source-{}.wav", uuid::Uuid::new_v4()));
        std::fs::write(&source, &raw_bytes).map_err(|e| e.to_string())?;
        let result = crate::audio::convert_to_24k_mono_wav(&source.to_string_lossy(), &out_owned);
        let _ = std::fs::remove_file(source);
        if result.is_err() {
            let _ = std::fs::remove_file(&out_owned);
        }
        result
    })
    .await
    .map_err(|e| format!("Qwen 音訊轉檔任務異常：{e}"))?
}

fn authorize(request: RequestBuilder, engine: &CustomEngine) -> RequestBuilder {
    if engine.api_key.trim().is_empty() {
        request
    } else {
        request.bearer_auth(engine.api_key.trim())
    }
}

async fn successful(response: reqwest::Response) -> Result<reqwest::Response, String> {
    let status = response.status();
    if !status.is_success() {
        // Do not echo a server body, which may contain credentials or proxy details.
        return Err(format!("Custom engine returned HTTP {status}. Check its API root, API key, model, and server logs."));
    }
    Ok(response)
}

/// GET /models for OpenAI-compatible servers, or a live synthesis ping for Qwen DashScope.
pub async fn test_connection(engine: &CustomEngine) -> Result<String, String> {
    if engine.template == "qwen" {
        let voice = engine
            .voices
            .first()
            .map(|v| v.id.as_str())
            .filter(|v| !v.trim().is_empty())
            .unwrap_or("Cherry");
        let parsed = qwen_request_audio_json(engine, voice, "Hi").await?;
        let has_url = parsed
            .pointer("/output/audio/url")
            .and_then(Value::as_str)
            .is_some_and(|u| u.starts_with("http://") || u.starts_with("https://"));
        let has_data = parsed
            .pointer("/output/audio/data")
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());
        if !has_url && !has_data {
            return Err("Qwen DashScope 回應成功但未包含音訊資料，請確認模型名稱為 qwen3-tts-flash".into());
        }
        return Ok("已連線至 Qwen TTS Flash（DashScope）並通過語音合成驗證！".into());
    }
    let response = authorize(crate::http::client().get(endpoint(engine, "models")?), engine)
        .send().await.map_err(|_| "Cannot connect to custom engine /models; check the API root and whether the server is running".to_string())?;
    let value: Value = successful(response)
        .await?
        .json()
        .await
        .map_err(|_| "Custom engine /models did not return JSON".to_string())?;
    if !value.get("data").is_some_and(Value::is_array) {
        return Err("Custom engine /models must return an OpenAI-compatible data array".into());
    }
    Ok("Connected to /models. Speech generation and the selected model still require a successful audition.".into())
}

/// Kokoro-FastAPI documents GET /v1/audio/voices. Other engines use manual IDs.
pub async fn discover_voices(engine: &CustomEngine) -> Result<Vec<CustomVoice>, String> {
    if engine.template != "kokoro" {
        return Err("Voice discovery is available for Kokoro only. Enter voice IDs manually for this engine.".into());
    }
    let response = authorize(
        crate::http::client().get(endpoint(engine, "audio/voices")?),
        engine,
    )
    .send()
    .await
    .map_err(|_| "Cannot connect to custom engine /audio/voices".to_string())?;
    let value: Value = successful(response)
        .await?
        .json()
        .await
        .map_err(|_| "Custom engine /audio/voices did not return JSON".to_string())?;
    parse_kokoro_voices(&value)
}

fn parse_kokoro_voices(value: &Value) -> Result<Vec<CustomVoice>, String> {
    value
        .get("voices")
        .and_then(Value::as_array)
        .ok_or_else(|| "Kokoro /audio/voices must return a voices array".to_string())?
        .iter()
        .map(|item| {
            let id = item
                .as_str()
                .filter(|id| !id.trim().is_empty())
                .ok_or_else(|| "Kokoro voices must be nonempty voice ID strings".to_string())?;
            Ok(CustomVoice {
                id: id.to_string(),
                name: id.to_string(),
            })
        })
        .collect()
}

/// Strip only recognized built-in vocal directions; preserve arbitrary brackets,
/// XML-like text, mathematical comparisons, and the original stored script.
pub fn plain_text(input: &str) -> String {
    let tags = [
        "<chuckle>",
        "<laugh>",
        "<giggle>",
        "<snicker>",
        "<cheer>",
        "<short pause>",
        "<medium pause>",
        "<long pause>",
        "<breath>",
        "<heavy breath>",
        "<exhales>",
        "<sigh>",
        "<phew>",
        "<yawn>",
        "<gasp>",
        "<tsk>",
        "<pff>",
        "<groan>",
        "<grunt>",
        "<cry>",
        "<cough>",
        "<throat clearing>",
        "<sniff>",
        "<sneeze>",
        "<whisper>",
        "<shout>",
        "<snort>",
        "<argh>",
        "<sob>",
        "<throat-clearing>",
        "<whispers>",
        "[laughs]",
        "[chuckles]",
        "[giggles]",
        "[excited]",
        "[inhales]",
        "[inhales deeply]",
        "[exhales]",
        "[sighs]",
        "[exhales sharply]",
        "[yawns]",
        "[gasps]",
        "[clicks tongue]",
        "[scoffs]",
        "[groans]",
        "[sobs]",
        "[clears throat]",
        "[coughs]",
        "[sneezes]",
        "[whispering]",
        "[shouting]",
        // Additional built-in Seed/Fish emotion, delivery, and vocal directions.
        "[happy]",
        "[bored]",
        "[sad]",
        "[distressed]",
        "[angry]",
        "[nervous]",
        "[fearful]",
        "[panicked]",
        "[surprised]",
        "[disgusted]",
        "[curious]",
        "[puzzled]",
        "[confident]",
        "[serious]",
        "[commanding]",
        "[pleading]",
        "[reassuring]",
        "[sarcastic]",
        "[laughing]",
        "[crying]",
        "[disappointed]",
        "[hopeless]",
        "[desperate]",
        "[frustrated]",
        "[worried]",
        "[embarrassed]",
        "[guilty]",
        "[thoughtful]",
        "[sympathetic]",
        "[indifferent]",
        "[very low pitch]",
        "[low pitch]",
        "[high pitch]",
        "[very high pitch]",
        "[very slow]",
        "[slow]",
        "[fast]",
        "[very fast]",
        "[hurried]",
        "[stammering]",
        "[very quiet]",
        "[quiet]",
        "[loud]",
        "[very loud]",
        "[soft]",
        "[muttering]",
        "[weak]",
        "[tired]",
        "[in pain]",
        "[panting]",
        "[trembling]",
        "[laughing hysterically]",
        "[whimpers]",
        "[cries]",
        "[wails]",
        "[pants]",
        "[wheezing]",
        "[screams]",
        "[grunts]",
        "[sniffs]",
        "[smacks lips]",
        "[swallows]",
    ];
    let mut output = input.to_string();
    for tag in tags {
        output = output.replace(tag, " ");
    }
    output.trim().to_string()
}

fn speech_request(
    engine: &CustomEngine,
    voice: &str,
    text: &str,
) -> Result<RequestBuilder, String> {
    if engine.model.trim().is_empty() {
        return Err("Enter a model ID for the custom engine".into());
    }
    if voice.trim().is_empty() {
        return Err("Choose a custom engine voice ID for this track".into());
    }
    let input = plain_text(text);
    if input.is_empty() {
        return Err("Custom engine speech text is empty after removing vocal directions".into());
    }
    Ok(authorize(crate::http::long_client().post(endpoint(engine, "audio/speech")?), engine)
        .json(&json!({"model":engine.model.trim(), "voice":voice.trim(), "input":input, "response_format":"wav"})))
}

pub async fn synthesize_wav(
    engine: &CustomEngine,
    voice: &str,
    text: &str,
    output: &str,
) -> Result<(), String> {
    if engine.template == "qwen" {
        return synthesize_qwen_wav(engine, voice, text, output).await;
    }
    let response = speech_request(engine, voice, text)?
        .send()
        .await
        .map_err(|_| {
            "Custom engine speech request failed; check the server and API root".to_string()
        })?;
    let bytes = successful(response)
        .await?
        .bytes()
        .await
        .map_err(|_| "Could not read custom engine audio response".to_string())?;
    if bytes.is_empty() {
        return Err("Custom engine returned empty audio".into());
    }
    let out_owned = output.to_string();
    let bytes_vec = bytes.to_vec();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let output_path = std::path::Path::new(&out_owned);
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let source = output_path.with_file_name(format!("custom-source-{}.wav", uuid::Uuid::new_v4()));
        std::fs::write(&source, &bytes_vec).map_err(|e| e.to_string())?;
        let result = crate::audio::convert_to_24k_mono_wav(&source.to_string_lossy(), &out_owned);
        let _ = std::fs::remove_file(source);
        if result.is_err() {
            let _ = std::fs::remove_file(&out_owned);
        }
        result
    })
    .await
    .map_err(|e| format!("Custom engine conversion task failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    fn engine() -> CustomEngine {
        CustomEngine {
            id: "local".into(),
            name: "My Kokoro".into(),
            template: "kokoro".into(),
            location: "local".into(),
            base_url: "http://localhost:8880/v1/".into(),
            api_key: String::new(),
            model: "kokoro".into(),
            voices: vec![],
            favorite_voice_ids: vec![],
        }
    }
    #[test]
    fn api_root_and_request_contract() {
        let mut engine = engine();
        engine.api_key = "secret".into();
        let request = speech_request(&engine, "af_heart", "hello <laugh> world")
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(
            request.url().as_str(),
            "http://localhost:8880/v1/audio/speech"
        );
        assert_eq!(request.method(), reqwest::Method::POST);
        assert_eq!(request.headers()["authorization"], "Bearer secret");
        let body: Value =
            serde_json::from_slice(request.body().unwrap().as_bytes().unwrap()).unwrap();
        assert_eq!(
            body,
            json!({"model":"kokoro","voice":"af_heart","input":"hello   world","response_format":"wav"})
        );
        engine.api_key.clear();
        assert!(!speech_request(&engine, "af_heart", "Hi")
            .unwrap()
            .build()
            .unwrap()
            .headers()
            .contains_key("authorization"));
        engine.base_url = "http://localhost:8880/v1/audio/speech".into();
        assert_eq!(
            endpoint(&engine, "audio/speech").unwrap().as_str(),
            "http://localhost:8880/v1/audio/speech"
        );
        assert_eq!(
            endpoint(&engine, "models").unwrap().as_str(),
            "http://localhost:8880/v1/models"
        );
        engine.base_url = "file:///tmp/engine".into();
        assert!(endpoint(&engine, "models").is_err());
        engine.base_url = "https://user:secret@example.com/v1".into();
        assert!(endpoint(&engine, "models").is_err());
    }
    #[test]
    fn markup_preserves_unrecognized_content() {
        let input = "<whisper>Hello [laughs] <vendor> [chapter 2] 3 < 5 > 2 <sniff>";
        assert_eq!(plain_text(input), "Hello   <vendor> [chapter 2] 3 < 5 > 2");
        assert_eq!(
            input,
            "<whisper>Hello [laughs] <vendor> [chapter 2] 3 < 5 > 2 <sniff>"
        );
        assert_eq!(
            plain_text("[happy][very slow][laughing hysterically]Hello [chapter 2]"),
            "Hello [chapter 2]"
        );
    }
    #[test]
    fn deleted_custom_engine_never_resolves_to_builtin() {
        let mut settings = AppSettings::default();
        settings.custom_engines.push(engine());
        assert_eq!(resolve(&settings, "custom:local").unwrap().model, "kokoro");
        assert!(resolve(&settings, "custom:missing")
            .unwrap_err()
            .contains("missing"));
        assert!(resolve(&settings, "custom:").is_err());
        assert!(resolve(&settings, "gemini").is_err());
        assert!(validate_provider(&settings, "gemini").is_ok());
        assert!(validate_provider(&settings, "typo").is_err());
        assert!(speech_request(&engine(), "", "Hi").is_err());
    }
    #[test]
    fn discovery_uses_documented_voice_shape() {
        let voices = parse_kokoro_voices(&json!({"voices":["af_heart","am_adam"]})).unwrap();
        assert_eq!(voices[0].id, "af_heart");
        assert_eq!(voices[1].name, "am_adam");
        assert!(parse_kokoro_voices(&json!({"data":[]})).is_err());
        assert!(parse_kokoro_voices(&json!({"voices":[42]})).is_err());
    }
    #[test]
    fn old_settings_and_tracks_deserialize() {
        let mut value = serde_json::to_value(AppSettings::default()).unwrap();
        value.as_object_mut().unwrap().remove("custom_engines");
        assert!(serde_json::from_value::<AppSettings>(value)
            .unwrap()
            .custom_engines
            .is_empty());
        let track: crate::models::Track = serde_json::from_value(json!({"id":"t","name":"Speaker","kind":"speaker","voice_id":null,"color":"red","volume":1.0,"muted":false,"solo":false})).unwrap();
        assert!(track.custom_voice_id.is_none());
    }
    #[tokio::test]
    async fn mock_server_checks_discovery_generation_normalization_and_routing() {
        use axum::{
            routing::{get, post},
            Json, Router,
        };
        use std::sync::{Arc, Mutex};
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = hound::WavWriter::new(
                &mut cursor,
                hound::WavSpec {
                    channels: 2,
                    sample_rate: 48_000,
                    bits_per_sample: 16,
                    sample_format: hound::SampleFormat::Int,
                },
            )
            .unwrap();
            for i in 0..9_600 {
                writer
                    .write_sample(((i as f32 / 10.0).sin() * 8_000.0) as i16)
                    .unwrap();
            }
            writer.finalize().unwrap();
        }
        let wav = cursor.into_inner();
        let requests = Arc::new(Mutex::new(Vec::<Value>::new()));
        let captured = requests.clone();
        let app = Router::new()
            .route(
                "/v1/models",
                get(|| async { Json(json!({"data":[{"id":"kokoro"}]})) }),
            )
            .route(
                "/v1/audio/voices",
                get(|| async { Json(json!({"voices":["af_heart"]})) }),
            )
            .route(
                "/v1/audio/speech",
                post(
                    move |headers: axum::http::HeaderMap, Json(body): Json<Value>| {
                        let authorized = headers
                            .get("authorization")
                            .is_some_and(|value| value == "Bearer local-test-key");
                        captured.lock().unwrap().push(body.clone());
                        let wav = wav.clone();
                        async move {
                            use axum::http::StatusCode;
                            let (status, bytes) = if !authorized {
                                (StatusCode::UNAUTHORIZED, vec![])
                            } else if body["input"] == "error" {
                                (StatusCode::BAD_REQUEST, b"private-server-error".to_vec())
                            } else if body["input"] == "malformed" {
                                (StatusCode::OK, b"not audio".to_vec())
                            } else {
                                (StatusCode::OK, wav)
                            };
                            (status, [("content-type", "audio/wav")], bytes)
                        }
                    },
                ),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let mut engine = engine();
        engine.base_url = format!("http://{address}/v1");
        engine.api_key = "local-test-key".into();
        assert!(test_connection(&engine)
            .await
            .unwrap()
            .contains("Connected"));
        assert_eq!(discover_voices(&engine).await.unwrap()[0].id, "af_heart");
        let mut manual_engine = engine.clone();
        manual_engine.template = "mlx".into();
        assert!(discover_voices(&manual_engine)
            .await
            .unwrap_err()
            .contains("manually"));
        let directory =
            std::env::temp_dir().join(format!("heliovox-custom-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(directory.join("audio")).unwrap();
        let project: crate::models::Project = serde_json::from_value(json!({
            "id":"test","name":"test","project_dir":directory.to_string_lossy(),
            "default_gap_sec":0.25,"ripple_edit":false,"clips":[],
            "tracks":[{"id":"t","name":"Speaker","kind":"speaker","voice_id":"Kore",
                "custom_voice_id":"af_heart","tts_provider":"custom:local","color":"red","volume":1.0,"muted":false,"solo":false}],
            "lines":[{"id":"line","track_id":"t","speaker_name":"Speaker","scene":"","display_text":"Hello",
                "tts_text":"[happy]Hello <laugh>","style":"warm","takes":[],"active_take_id":null}]
        })).unwrap();
        let failure_output = directory.join("failed.wav").to_string_lossy().to_string();
        let http_error = synthesize_wav(&engine, "af_heart", "error", &failure_output)
            .await
            .unwrap_err();
        assert!(http_error.contains("400"));
        assert!(!http_error.contains("private-server-error"));
        assert!(
            synthesize_wav(&engine, "af_heart", "malformed", &failure_output)
                .await
                .is_err()
        );
        assert!(!std::path::Path::new(&failure_output).exists());
        requests.lock().unwrap().clear();
        let mut settings = AppSettings::default();
        settings.custom_engines.push(engine);
        let shared = crate::SharedState {
            project: Arc::new(Mutex::new(project)),
            settings: Arc::new(Mutex::new(settings)),
            voices: Arc::new(Mutex::new(vec![])),
            app_handle: Arc::new(Mutex::new(None)),
        };
        // No Gemini key exists: success proves the custom route bypasses Gemini credentials.
        let generated = crate::run_generate_line(&shared, "line").await.unwrap();
        let take = &generated.lines[0].takes[0];
        assert_eq!(take.engine.as_deref(), Some("custom:local"));
        assert_eq!(take.tts_text_used, "[happy]Hello <laugh>");
        assert_eq!(generated.lines[0].tts_text, "[happy]Hello <laugh>");
        let spec = hound::WavReader::open(&take.file_path).unwrap().spec();
        assert_eq!(spec.sample_rate, 24_000);
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.bits_per_sample, 16);
        let sent = requests.lock().unwrap()[0].clone();
        assert_eq!(sent["voice"], "af_heart");
        assert_eq!(sent["input"], "Hello");
        shared.settings.lock().unwrap().custom_engines.clear();
        let error = crate::run_generate_line(&shared, "line").await.unwrap_err();
        assert!(error.contains("missing"));
        let error = crate::run_audition_voice(&shared, "af_heart", "Hi", Some("custom:local"))
            .await
            .unwrap_err();
        assert!(error.contains("missing"));
        assert_eq!(requests.lock().unwrap().len(), 1);
        shared.project.lock().unwrap().tracks[0].tts_provider = Some("typo".into());
        assert!(crate::run_generate_line(&shared, "line")
            .await
            .unwrap_err()
            .contains("Unknown TTS provider"));
        assert!(
            crate::run_audition_voice(&shared, "Kore", "Hi", Some("typo"))
                .await
                .unwrap_err()
                .contains("Unknown TTS provider")
        );
        server.abort();
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn qwen_endpoint_normalizes_base_and_full_urls() {
        let mut e = engine();
        e.template = "qwen".into();
        e.base_url = "https://dashscope-intl.aliyuncs.com/api/v1".into();
        assert_eq!(
            qwen_endpoint(&e).unwrap().as_str(),
            "https://dashscope-intl.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation"
        );
        e.base_url = "https://dashscope.aliyuncs.com".into();
        assert_eq!(
            qwen_endpoint(&e).unwrap().as_str(),
            "https://dashscope.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation"
        );
        e.base_url =
            "https://dashscope-intl.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation"
                .into();
        assert_eq!(
            qwen_endpoint(&e).unwrap().as_str(),
            "https://dashscope-intl.aliyuncs.com/api/v1/services/aigc/multimodal-generation/generation"
        );
    }

    #[tokio::test]
    async fn qwen_dashscope_mock_server_verifies_contract_and_wav_download() {
        use axum::{routing::{get, post}, Json, Router};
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
                writer.write_sample(1000i16).unwrap();
                writer.write_sample(-1000i16).unwrap();
            }
            writer.finalize().unwrap();
        }
        let wav_for_get = wav.clone();
        let captured = Arc::new(Mutex::new(Vec::<Value>::new()));
        let captured_post = Arc::clone(&captured);

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let oss_url = format!("http://{addr}/oss/result.wav");

        let app = Router::new()
            .route(
                "/api/v1/services/aigc/multimodal-generation/generation",
                post(move |Json(body): Json<Value>| {
                    let captured_post = Arc::clone(&captured_post);
                    let oss_url = oss_url.clone();
                    async move {
                        captured_post.lock().unwrap().push(body);
                        Json(json!({
                            "output": {
                                "finish_reason": "stop",
                                "audio": {
                                    "url": oss_url,
                                    "data": ""
                                }
                            },
                            "request_id": "req-test-1"
                        }))
                    }
                }),
            )
            .route(
                "/oss/result.wav",
                get(move || {
                    let wav_for_get = wav_for_get.clone();
                    async move { wav_for_get }
                }),
            );
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let mut e = engine();
        e.id = "qwen-1".into();
        e.name = "Qwen TTS Flash".into();
        e.template = "qwen".into();
        e.location = "cloud".into();
        e.base_url = format!("http://{addr}/api/v1");
        e.api_key = "sk-test-dashscope".into();
        e.model = "qwen3-tts-flash".into();
        e.voices = vec![CustomVoice {
            id: "Cherry".into(),
            name: "Cherry".into(),
        }];

        let msg = test_connection(&e).await.unwrap();
        assert!(msg.contains("Qwen TTS Flash"));

        let out = std::env::temp_dir().join(format!("hvox_qwen_{}.wav", uuid::Uuid::new_v4()));
        synthesize_wav(&e, "Cherry", "<laugh>你好世界", &out.to_string_lossy())
            .await
            .unwrap();
        let spec = hound::WavReader::open(&out).unwrap().spec();
        assert_eq!(spec.sample_rate, 24_000);
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.bits_per_sample, 16);

        let sent = captured.lock().unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[1]["model"], "qwen3-tts-flash");
        assert_eq!(sent[1]["input"]["voice"], "Cherry");
        assert_eq!(sent[1]["input"]["text"], "你好世界");
        assert_eq!(sent[1]["input"]["language_type"], "Auto");

        server.abort();
        let _ = std::fs::remove_file(out);
    }
}
