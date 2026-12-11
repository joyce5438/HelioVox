use crate::models::{
    AppSettings, CostEstimate, Project, ProjectSummary, ScriptLine, TimelineClip, Track,
    VoiceProfile,
};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Replace a file, preserving the previous destination if replacement fails.
pub fn replace_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(not(target_os = "windows"))]
    { std::fs::rename(src, dst) }
    #[cfg(target_os = "windows")]
    {
        match std::fs::rename(src, dst) {
            Ok(()) => Ok(()),
            Err(error) if !dst.exists() => Err(error),
            Err(_) => {
                let backup = dst.with_file_name(format!(".{}.{}.bak", dst.file_name().unwrap_or_default().to_string_lossy(), uuid::Uuid::new_v4()));
                std::fs::rename(dst, &backup)?;
                match std::fs::rename(src, dst) {
                    Ok(()) => { let _ = std::fs::remove_file(backup); Ok(()) }
                    Err(error) => {
                        std::fs::rename(&backup, dst).map_err(|restore| std::io::Error::new(restore.kind(), format!("replacement failed: {error}; backup restore failed: {restore}; backup: {}", backup.display())))?;
                        Err(error)
                    }
                }
            }
        }
    }
}

/// Crash-safe atomic file write: writes to a unique sibling `.tmp` file, flushes to disk,
/// then atomically renames over `path` so a crash or power loss can never truncate JSON data.
pub fn atomic_write(path: &Path, contents: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("data");
    let tmp_path = path.with_file_name(format!(
        ".{}.{}.tmp",
        file_name,
        &uuid::Uuid::new_v4().to_string()[..8]
    ));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp_path)?;
        f.write_all(contents)?;
        let _ = f.sync_all();
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e.to_string());
    }
    if let Err(e) = replace_file(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e.to_string());
    }
    Ok(())
}

pub fn app_support_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(std::env::temp_dir);
    let dir = base.join("HelioVox");
    let _ = std::fs::create_dir_all(dir.join("voices"));
    let _ = std::fs::create_dir_all(dir.join("projects"));
    dir
}

pub fn settings_path() -> PathBuf {
    app_support_dir().join("settings.json")
}

pub fn voices_path() -> PathBuf {
    app_support_dir().join("voices").join("voices.json")
}

pub fn load_settings() -> AppSettings {
    let mut s: AppSettings = std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|txt| serde_json::from_str(&txt).ok())
        .unwrap_or_default();
    if s.api_key.starts_with("go-keyring-base64:") {
        s.api_key = crate::gemini::decode_keychain_secret(&s.api_key);
        let _ = save_settings(&s);
    }
    if s.api_key.trim().is_empty() {
        if let Some(k) = crate::gemini::detect_keychain_api_key() {
            s.api_key = k;
            let _ = save_settings(&s);
        }
    }
    s
}

pub fn save_settings(s: &AppSettings) -> Result<(), String> {
    let txt = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    atomic_write(&settings_path(), txt.as_bytes())
}

pub fn prebuilt_voices() -> Vec<VoiceProfile> {
    let items = [
        ("Zephyr", "Zephyr — 明亮活潑"),
        ("Puck", "Puck — 自然開朗"),
        ("Charon", "Charon — 沉穩知性"),
        ("Kore", "Kore — 堅定清晰"),
        ("Fenrir", "Fenrir — 熱情充沛"),
        ("Leda", "Leda — 年輕輕快"),
        ("Orus", "Orus — 理性穩重"),
        ("Aoede", "Aoede — 柔和自然"),
        ("Callirrhoe", "Callirrhoe — 隨性輕鬆"),
        ("Autonoe", "Autonoe — 明朗爽快"),
        ("Enceladus", "Enceladus — 氣音感性"),
        ("Iapetus", "Iapetus — 咬字清晰"),
        ("Umbriel", "Umbriel — 從容自在"),
        ("Algieba", "Algieba — 滑順流暢"),
        ("Despina", "Despina — 溫潤流暢"),
        ("Erinome", "Erinome — 乾淨俐落"),
        ("Algenib", "Algenib — 沙啞磁性"),
        ("Rasalgethi", "Rasalgethi — 資訊解說"),
        ("Laomedeia", "Laomedeia — 樂觀上揚"),
        ("Achernar", "Achernar — 輕柔細膩"),
        ("Alnilam", "Alnilam — 堅定有力"),
        ("Schedar", "Schedar — 平穩均勻"),
        ("Gacrux", "Gacrux — 成熟穩健"),
        ("Pulcherrima", "Pulcherrima — 直接明快"),
        ("Achird", "Achird — 友善親切"),
        ("Zubenelgenubi", "Zubenelgenubi — 輕鬆口語"),
        ("Vindemiatrix", "Vindemiatrix — 溫和優雅"),
        ("Sadachbia", "Sadachbia — 生動活潑"),
        ("Sadaltager", "Sadaltager — 博學沉穩"),
        ("Sulafat", "Sulafat — 溫暖包覆"),
    ];
    items
        .iter()
        .map(|(id, name)| VoiceProfile {
            id: format!("prebuilt_{id}"),
            display_name: name.to_string(),
            kind: "prebuilt".to_string(),
            google_voice_id: id.to_string(),
            language_code: "zh-TW".to_string(),
            source_audio_path: None,
            consent_audio_path: None,
            expire_time: None,
        })
        .collect()
}

pub fn load_voices() -> Vec<VoiceProfile> {
    let mut list = prebuilt_voices();
    if let Ok(txt) = std::fs::read_to_string(voices_path()) {
        if let Ok(custom) = serde_json::from_str::<Vec<VoiceProfile>>(&txt) {
            for v in custom {
                if !list.iter().any(|x| x.google_voice_id == v.google_voice_id) {
                    list.push(v);
                }
            }
        }
    }
    list
}

pub fn save_custom_voices(voices: &[VoiceProfile]) -> Result<(), String> {
    let custom: Vec<&VoiceProfile> = voices.iter().filter(|v| v.kind != "prebuilt").collect();
    let txt = serde_json::to_string_pretty(&custom).map_err(|e| e.to_string())?;
    std::fs::write(voices_path(), txt).map_err(|e| e.to_string())
}

pub fn default_project() -> Project {
    let id = "default-podcast".to_string();
    let proj_dir = app_support_dir().join("projects").join(&id);
    let _ = std::fs::create_dir_all(proj_dir.join("audio"));

    let t1_id = "track-austin".to_string();
    let t2_id = "track-mia".to_string();
    let t3_id = "track-bgm".to_string();

    let proj_file = proj_dir.join("project.json");
    if let Ok(txt) = std::fs::read_to_string(&proj_file) {
        if let Ok(p) = serde_json::from_str::<Project>(&txt) {
            return p;
        }
    }

    let sample_lines = vec![
        (
            &t1_id,
            "Austin",
            "場次 1｜開場寒暄",
            "歡迎收聽！大家好，我是主持人 Austin。今天跟我一起聊天的，是我的好朋友 Mia。她在韓國生活過一段時間，每次跟她聊吃的，我手機裡都會默默多出好多想去吃的店。",
            "歡迎收聽！大家好，我是主持人 Austin。今天跟我一起聊天的，是我的好朋友 Mia。<short pause> 她在韓國生活過一段時間，每次跟她聊吃的，我手機裡都會默默多出好多想去吃的店。",
            "溫暖、輕鬆微笑的 Podcast 主持人，語速自然",
        ),
        (
            &t2_id,
            "Mia",
            "場次 1｜開場寒暄",
            "哈囉大家好，我是 Mia。欸 Austin，你上次說要去吃的那幾間，到底去過了沒啊？",
            "哈囉大家好，我是 Mia。<chuckle> 欸 Austin，你上次說要去吃的那幾間，到底去過了沒啊？",
            "親切、帶點笑意地打招呼",
        ),
        (
            &t1_id,
            "Austin",
            "場次 1｜開場寒暄",
            "還沒啦，我待吃清單真的太長了，根本排不完。",
            "<chuckle> 還沒啦，我待吃清單真的太長了，根本排不完。",
            "有點不好意思地笑著承認",
        ),
        (
            &t2_id,
            "Mia",
            "場次 1｜開場寒暄",
            "好喔，那今天再幫你多加幾間！",
            "好喔，那今天再幫你多加幾間！",
            "爽朗、調皮地笑",
        ),
        (
            &t1_id,
            "Austin",
            "場次 2｜韓國吃雞記憶",
            "欸，說到韓國吃雞，大家腦海應該馬上都有畫面吧？炸雞送來，盒子一打開，旁邊放著冰啤酒，幾個人坐著邊吃邊聊。可是我一直很好奇，韓國人到底是從什麼時候開始，這麼喜歡吃雞的啊？",
            "<breath> 欸，說到韓國吃雞，大家腦海應該馬上都有畫面吧？<short pause> 詐雞送來，盒子一打開，旁邊放著冰啤酒，幾個人坐著邊吃邊聊。可是我一直很好奇，韓國人到底是從什麼時候開始，這麼喜歡吃雞的啊？",
            "語調微轉入正題，帶著好奇與畫面感",
        ),
        (
            &t2_id,
            "Mia",
            "場次 2｜韓國吃雞記憶",
            "那我先反問你喔，你剛剛說的「吃雞」，你腦中浮現的是一塊一塊的炸雞，還是一整隻雞？",
            "那我先反問你喔，你剛剛說的「吃雞」，你腦中浮現的是一塊一塊的詐雞，還是一整隻雞？",
            "輕快反問，帶一點引導感",
        ),
    ];

    let lines: Vec<ScriptLine> = sample_lines
        .into_iter()
        .enumerate()
        .map(|(i, (tid, spk, scene, disp, tts, style))| ScriptLine {
            id: format!("line-{}", i + 1),
            track_id: tid.clone(),
            speaker_name: spk.to_string(),
            scene: scene.to_string(),
            display_text: disp.to_string(),
            tts_text: tts.to_string(),
            style: style.to_string(),
            takes: Vec::new(),
            active_take_id: None,
        })
        .collect();

    let p = Project {
        id,
        name: "EP01｜韓國吃雞記憶（Austin & Mia）".to_string(),
        project_dir: proj_dir.to_string_lossy().to_string(),
        default_gap_sec: 0.25,
        ripple_edit: true,
        tracks: vec![
            Track {
                id: t1_id,
                name: "Austin".to_string(),
                kind: "speaker".to_string(),
                voice_id: Some("Puck".to_string()),
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color: "#F59E0B".to_string(),
                volume: 1.0,
                speed: 1.0,
                muted: false,
                solo: false,
            },
            Track {
                id: t2_id,
                name: "Mia".to_string(),
                kind: "speaker".to_string(),
                voice_id: Some("Kore".to_string()),
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color: "#EC4899".to_string(),
                volume: 1.0,
                speed: 1.0,
                muted: false,
                solo: false,
            },
            Track {
                id: t3_id,
                name: "BGM / 片頭音樂".to_string(),
                kind: "bgm".to_string(),
                voice_id: None,
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color: "#0EA5E9".to_string(),
                volume: 0.35,
                speed: 1.0,
                muted: false,
                solo: false,
            },
        ],
        lines,
        clips: Vec::new(),
        cover_image_path: None,
        meta_title: None,
        meta_artist: None,
        meta_album: None,
        meta_album_artist: None,
        meta_genre: None,
        meta_year: None,
        meta_track: None,
        meta_comment: None,
    };
    let _ = save_project(&p);
    p
}

pub fn save_project(project: &Project) -> Result<(), String> {
    let dir = PathBuf::from(&project.project_dir);
    std::fs::create_dir_all(dir.join("audio")).map_err(|e| e.to_string())?;
    let txt = serde_json::to_string_pretty(project).map_err(|e| e.to_string())?;
    atomic_write(&dir.join("project.json"), txt.as_bytes())
}

fn default_speed_one() -> f64 {
    1.0
}

#[derive(serde::Deserialize)]
struct ClipDurationLite {
    #[serde(default)]
    start_sec: f64,
    #[serde(default)]
    source_duration_sec: f64,
    #[serde(default)]
    trim_start_sec: f64,
    #[serde(default)]
    trim_end_sec: f64,
    #[serde(default = "default_speed_one")]
    speed: f64,
}

#[derive(serde::Deserialize)]
struct ProjectMetaLite {
    id: String,
    name: String,
    project_dir: String,
    #[serde(default)]
    lines: Vec<serde::de::IgnoredAny>,
    #[serde(default)]
    clips: Vec<ClipDurationLite>,
}

pub fn list_projects() -> Vec<ProjectSummary> {
    let root = app_support_dir().join("projects");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&root) {
        for entry in entries.flatten() {
            let pfile = entry.path().join("project.json");
            if let Ok(txt) = std::fs::read_to_string(&pfile) {
                if let Ok(p) = serde_json::from_str::<ProjectMetaLite>(&txt) {
                    let updated_at = std::fs::metadata(&pfile)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    let duration_sec = p
                        .clips
                        .iter()
                        .map(|c| {
                            let spd = if c.speed > 0.05 { c.speed } else { 1.0 };
                            let eff = ((c.source_duration_sec - c.trim_start_sec - c.trim_end_sec)
                                .max(0.0))
                                / spd;
                            c.start_sec + eff
                        })
                        .fold(0.0_f64, f64::max);
                    out.push(ProjectSummary {
                        id: p.id,
                        name: p.name,
                        project_dir: p.project_dir,
                        line_count: p.lines.len(),
                        clip_count: p.clips.len(),
                        updated_at,
                        duration_sec,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.name.cmp(&b.name)));
    out
}

pub fn create_blank_project(name: &str) -> Result<Project, String> {
    let id = format!("proj-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    let proj_dir = app_support_dir().join("projects").join(&id);
    std::fs::create_dir_all(proj_dir.join("audio")).map_err(|e| e.to_string())?;
    let t1 = format!("track-{}", &uuid::Uuid::new_v4().to_string()[..6]);
    let t2 = format!("track-{}", &uuid::Uuid::new_v4().to_string()[..6]);
    let t3 = format!("track-{}", &uuid::Uuid::new_v4().to_string()[..6]);
    let locale = load_settings().locale;
    let is_zh = locale.starts_with("zh");
    let (host_a, guest_b, bgm_name, scene_1, untitled) = if is_zh {
        ("主持人 A", "來賓 B", "BGM / 音效", "場次 1", "未命名節目專案")
    } else if locale == "ja" {
        ("ホスト A", "ゲスト B", "BGM / 効果音", "シーン 1", "無題プロジェクト")
    } else if locale == "ko" {
        ("진행자 A", "게스트 B", "BGM / 효과음", "장면 1", "제목 없는 프로젝트")
    } else if locale == "es" {
        ("Presentador A", "Invitado B", "BGM / SFX", "Escena 1", "Proyecto sin título")
    } else if locale == "fr" {
        ("Animateur A", "Invité B", "BGM / SFX", "Scène 1", "Projet sans titre")
    } else {
        ("Host A", "Guest B", "BGM / SFX", "Scene 1", "Untitled Podcast")
    };

    let p = Project {
        id,
        name: if name.trim().is_empty() {
            untitled.to_string()
        } else {
            name.trim().to_string()
        },
        project_dir: proj_dir.to_string_lossy().to_string(),
        default_gap_sec: 0.25,
        ripple_edit: true,
        tracks: vec![
            Track {
                id: t1.clone(),
                name: host_a.to_string(),
                kind: "speaker".to_string(),
                voice_id: Some("Puck".to_string()),
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color: "#F59E0B".to_string(),
                volume: 1.0,
                speed: 1.0,
                muted: false,
                solo: false,
            },
            Track {
                id: t2,
                name: guest_b.to_string(),
                kind: "speaker".to_string(),
                voice_id: Some("Kore".to_string()),
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color: "#EC4899".to_string(),
                volume: 1.0,
                speed: 1.0,
                muted: false,
                solo: false,
            },
            Track {
                id: t3,
                name: bgm_name.to_string(),
                kind: "bgm".to_string(),
                voice_id: None,
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color: "#0EA5E9".to_string(),
                volume: 0.35,
                speed: 1.0,
                muted: false,
                solo: false,
            },
        ],
        lines: vec![ScriptLine {
            id: format!("line-{}", &uuid::Uuid::new_v4().to_string()[..6]),
            track_id: t1,
            speaker_name: host_a.to_string(),
            scene: scene_1.to_string(),
            display_text: String::new(),
            tts_text: String::new(),
            style: String::new(),
            takes: Vec::new(),
            active_take_id: None,
        }],
        clips: Vec::new(),
        cover_image_path: None,
        meta_title: None,
        meta_artist: None,
        meta_album: None,
        meta_album_artist: None,
        meta_genre: None,
        meta_year: None,
        meta_track: None,
        meta_comment: None,
    };
    save_project(&p)?;
    Ok(p)
}

pub fn load_project_from_dir(dir: &str) -> Result<Project, String> {
    let pfile = PathBuf::from(dir).join("project.json");
    let txt = std::fs::read_to_string(&pfile)
        .map_err(|e| format!("找不到專案檔 project.json: {e}"))?;
    let mut p: Project = serde_json::from_str(&txt).map_err(|e| format!("專案檔格式錯誤: {e}"))?;
    p.project_dir = dir.to_string();
    Ok(p)
}

pub fn rename_project_dir(dir: &str, new_name: &str) -> Result<String, String> {
    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        return Err("專案名稱不可為空".to_string());
    }
    let target = PathBuf::from(dir).canonicalize().map_err(|e| e.to_string())?;
    let root = app_support_dir().join("projects").canonicalize().map_err(|e| e.to_string())?;
    if !target.starts_with(&root) || target == root {
        return Err("僅允許重新命名 HelioVox 專案資料夾內的專案".to_string());
    }
    let mut p = load_project_from_dir(dir)?;
    p.name = trimmed.to_string();
    save_project(&p)?;
    Ok(p.name)
}

pub fn delete_project_dir(dir: &str) -> Result<(), String> {
    let target = PathBuf::from(dir);
    let root = app_support_dir().join("projects");
    if !target.starts_with(&root) {
        return Err("僅允許刪除 HelioVox 專案資料夾內的專案".to_string());
    }
    if target.exists() {
        std::fs::remove_dir_all(&target).map_err(|e| format!("刪除失敗: {e}"))?;
    }
    Ok(())
}

pub fn split_clip_at(project: &mut Project, clip_id: &str, split_at_sec: f64) -> Result<(), String> {
    let idx = project
        .clips
        .iter()
        .position(|c| c.id == clip_id)
        .ok_or_else(|| "找不到選中的片段".to_string())?;
    let orig = project.clips[idx].clone();
    let track_speed = project
        .tracks
        .iter()
        .find(|t| t.id == orig.track_id)
        .map(|t| t.speed)
        .unwrap_or(1.0);
    let eff_speed = (orig.speed * track_speed).clamp(0.5, 2.0);
    let raw_dur = (orig.source_duration_sec - orig.trim_start_sec - orig.trim_end_sec).max(0.05);
    let eff_dur = (raw_dur / eff_speed).max(0.05);
    let local_offset = split_at_sec - orig.start_sec;
    if local_offset <= 0.1 || local_offset >= eff_dur - 0.1 {
        return Err("請將紅色播放頭移到選中片段的中間位置再按切割 (Cmd+B)".to_string());
    }

    let split_source_pos = orig.trim_start_sec + local_offset * eff_speed;
    let ratio = (local_offset / eff_dur).clamp(0.05, 0.95);
    let peak_split = ((orig.peaks.len() as f64) * ratio).round() as usize;
    let peak_split = peak_split.clamp(1, orig.peaks.len().saturating_sub(1).max(1));

    let left_clip = TimelineClip {
        trim_end_sec: (orig.source_duration_sec - split_source_pos).max(0.0),
        fade_out_sec: 0.02,
        peaks: orig.peaks[..peak_split].to_vec(),
        ..orig.clone()
    };
    let right_clip = TimelineClip {
        id: format!("clip-{}", &uuid::Uuid::new_v4().to_string()[..8]),
        line_id: None, // detached right half
        label: format!("{} (B)", orig.label),
        start_sec: split_at_sec,
        trim_start_sec: split_source_pos,
        fade_in_sec: 0.02,
        peaks: orig.peaks[peak_split..].to_vec(),
        ..orig
    };

    project.clips[idx] = left_clip;
    project.clips.insert(idx + 1, right_clip);
    Ok(())
}

/// Strictly stagger voice clips across their assigned speaker tracks in script order!
/// Preserves non-line clips (like BGM/SFX) untouched.
pub fn restagger_voice_clips(project: &mut Project) {
    let gap = project.default_gap_sec;
    let mut cursor = 0.0_f64;

    // Keep existing manual gain/fade/trim for matching line_ids
    let old_clips: std::collections::HashMap<String, TimelineClip> = project
        .clips
        .iter()
        .filter_map(|c| c.line_id.clone().map(|lid| (lid, c.clone())))
        .collect();

    let mut new_clips: Vec<TimelineClip> = project
        .clips
        .iter()
        .filter(|c| c.line_id.is_none())
        .cloned()
        .collect();

    for (idx, line) in project.lines.iter().enumerate() {
        let active_take = line
            .active_take_id
            .as_ref()
            .and_then(|aid| line.takes.iter().find(|t| &t.id == aid))
            .or_else(|| line.takes.last());

        if let Some(take) = active_take {
            let prev = old_clips.get(&line.id);
            let trim_start = prev.map(|c| c.trim_start_sec).unwrap_or(0.0);
            let trim_end = prev.map(|c| c.trim_end_sec).unwrap_or(0.0);
            let clip_spd = prev.map(|c| c.speed).unwrap_or(1.0);
            let track_spd = project
                .tracks
                .iter()
                .find(|t| t.id == line.track_id)
                .map(|t| t.speed)
                .unwrap_or(1.0);
            let eff_spd = (clip_spd * track_spd).clamp(0.5, 2.0);
            let raw_dur = (take.duration_sec - trim_start - trim_end).max(0.05);
            let eff_dur = (raw_dur / eff_spd).max(0.05);

            new_clips.push(TimelineClip {
                id: prev
                    .map(|c| c.id.clone())
                    .unwrap_or_else(|| format!("clip-{}", line.id)),
                track_id: line.track_id.clone(),
                line_id: Some(line.id.clone()),
                label: format!("#{} {}", idx + 1, line.speaker_name),
                display_text: line.display_text.clone(),
                file_path: take.file_path.clone(),
                start_sec: cursor,
                source_duration_sec: take.duration_sec,
                trim_start_sec: trim_start,
                trim_end_sec: trim_end,
                gain: prev.map(|c| c.gain).unwrap_or(1.0),
                speed: clip_spd,
                fade_in_sec: prev.map(|c| c.fade_in_sec).unwrap_or(0.02),
                fade_out_sec: prev.map(|c| c.fade_out_sec).unwrap_or(0.03),
                peaks: take.peaks.clone(),
            });
            cursor += eff_dur + gap;
        }
    }

    project.clips = new_clips;
}

pub fn parse_raw_script(project: &mut Project, raw_text: &str, mode: &str) -> usize {
    let mut parsed_rows: Vec<(String, String, String, String)> = Vec::new();
    for raw in raw_text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('>') || trimmed == "---" {
            continue;
        }
        let split_pos = trimmed.find('：').or_else(|| trimmed.find(':'));
        let Some(pos) = split_pos else {
            continue;
        };
        let spk_raw = trimmed[..pos].trim().trim_matches('*').trim();
        let rest_start = pos + if trimmed[pos..].starts_with('：') { '：'.len_utf8() } else { 1 };
        let body = trimmed[rest_start..].trim();
        if body.is_empty() {
            continue;
        }

        let mut speaker_name = spk_raw.to_string();
        let mut style = String::new();
        if let Some(b_idx) = spk_raw.find('[') {
            speaker_name = spk_raw[..b_idx].trim().trim_matches('*').trim().to_string();
            let s_raw = spk_raw[b_idx..].trim_matches(|c| c == '[' || c == ']' || c == '`');
            style = s_raw
                .trim_start_matches("語氣：")
                .trim_start_matches("語氣:")
                .trim()
                .to_string();
        }
        if speaker_name.is_empty() {
            continue;
        }
        parsed_rows.push((speaker_name, style, strip_inline_tags(body), body.to_string()));
    }

    if parsed_rows.is_empty() {
        return 0;
    }

    // Mode "tts_only": update existing lines' tts_text in order (preserving SRT display_text!)
    if mode == "tts_only" && !project.lines.is_empty() {
        let mut updated = 0;
        for (idx, (_, style, _, body)) in parsed_rows.into_iter().enumerate() {
            if let Some(line) = project.lines.get_mut(idx) {
                line.tts_text = body;
                if !style.is_empty() {
                    line.style = style;
                }
                updated += 1;
            }
        }
        return updated;
    }

    // Mode "display_only": update existing lines' display_text in order (preserving tts_text!)
    if mode == "display_only" && !project.lines.is_empty() {
        let mut updated = 0;
        for (idx, (_, _, clean, _)) in parsed_rows.into_iter().enumerate() {
            if let Some(line) = project.lines.get_mut(idx) {
                line.display_text = clean;
                updated += 1;
            }
        }
        return updated;
    }

    let mut parsed_lines = Vec::new();
    for (i, (speaker_name, style, display_clean, body)) in parsed_rows.into_iter().enumerate() {
        let track_id = if let Some(t) = project
            .tracks
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(&speaker_name))
        {
            t.id.clone()
        } else {
            let colors = ["#F59E0B", "#EC4899", "#10B981", "#8B5CF6", "#F97316"];
            let tid = format!("track-{}", uuid::Uuid::new_v4());
            let color = colors[project.tracks.len() % colors.len()].to_string();
            project.tracks.push(Track {
                id: tid.clone(),
                name: speaker_name.clone(),
                kind: "speaker".to_string(),
                voice_id: Some("Kore".to_string()),
                seed_voice_id: None,
                fish_voice_id: None,
                elevenlabs_voice_id: None,
                custom_voice_id: None,
                tts_provider: None,
                color,
                volume: 1.0,
                speed: 1.0,
                muted: false,
                solo: false,
            });
            tid
        };

        let scene_num = i / 6 + 1;
        parsed_lines.push(ScriptLine {
            id: format!("line-{}", uuid::Uuid::new_v4()),
            track_id,
            speaker_name,
            scene: format!("場次 {scene_num}"),
            display_text: display_clean,
            tts_text: body,
            style,
            takes: Vec::new(),
            active_take_id: None,
        });
    }
    let count = parsed_lines.len();
    project.lines = parsed_lines;
    project.clips.retain(|c| c.line_id.is_none());
    count
}

fn strip_inline_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn estimate_cost(lines: &[&ScriptLine], model: &str) -> CostEstimate {
    let total_chars: usize = lines.iter().map(|l| l.tts_text.chars().count()).sum();
    // ~4.2 Mandarin chars/sec
    let est_seconds = (total_chars as f64 / 4.2).max(1.0);
    // 25 audio tokens/sec; $9/1M for flash-tts, $6/1M for flash-lite-tts
    let rate_per_m = if model.contains("lite") { 6.0 } else { 9.0 };
    let est_usd = (est_seconds * 25.0 / 1_000_000.0) * rate_per_m;
    CostEstimate {
        line_count: lines.len(),
        total_chars,
        est_seconds,
        est_usd,
        est_twd: est_usd * 32.0,
        model: model.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_file_overwrites_existing_destination() {
        let dir = std::env::temp_dir().join(format!("hvox_replace_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("new");
        let dst = dir.join("old");
        std::fs::write(&src, "new").unwrap();
        std::fs::write(&dst, "old").unwrap();
        replace_file(&src, &dst).unwrap();
        assert_eq!(std::fs::read_to_string(&dst).unwrap(), "new");
        assert!(!src.exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn atomic_write_replaces_file_without_leaving_tmp() {
        let dir = std::env::temp_dir().join(format!("hvox_atomic_{}", uuid::Uuid::new_v4()));
        let target = dir.join("project.json");
        atomic_write(&target, br#"{"v":1}"#).unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), r#"{"v":1}"#);
        atomic_write(&target, br#"{"v":2}"#).unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), r#"{"v":2}"#);
        let entries: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .collect();
        assert_eq!(entries.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn project_meta_lite_skips_peaks_and_matches_counts() {
        let json = r#"{
            "id": "proj-1",
            "name": "Demo",
            "project_dir": "/tmp/proj-1",
            "lines": [
                {"id": "l1", "takes": [{"peaks": [0.1, 0.2, 0.3]}]},
                {"id": "l2", "takes": []}
            ],
            "clips": [
                {
                    "id": "c1",
                    "start_sec": 1.0,
                    "source_duration_sec": 10.0,
                    "trim_start_sec": 1.0,
                    "trim_end_sec": 1.0,
                    "speed": 2.0,
                    "peaks": [0.5, 0.6, 0.7]
                }
            ]
        }"#;
        let meta: ProjectMetaLite = serde_json::from_str(json).unwrap();
        assert_eq!(meta.id, "proj-1");
        assert_eq!(meta.lines.len(), 2);
        assert_eq!(meta.clips.len(), 1);
        let c = &meta.clips[0];
        let end = c.start_sec + ((c.source_duration_sec - c.trim_start_sec - c.trim_end_sec) / c.speed);
        assert!((end - 5.0).abs() < 1e-6);
    }
}
