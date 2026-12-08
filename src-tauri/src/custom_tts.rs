//! Explicit OpenAI-compatible speech adapter. The user supplies the API root;
//! no server probing, process launch, package installation, or endpoint guessing.
use crate::models::{AppSettings, CustomEngine, CustomVoice};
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
        "gemini" | "seed" | "fish" => Ok(()),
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

/// GET /models is an explicit, read-only connection check, not a synthesis test.
pub async fn test_connection(engine: &CustomEngine) -> Result<String, String> {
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
}
