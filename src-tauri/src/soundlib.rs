use crate::models::SoundAsset;
use crate::storage::app_support_dir;
use serde_json::Value;
use std::f32::consts::PI;
use std::path::PathBuf;

pub fn sounds_dir() -> PathBuf {
    let dir = app_support_dir().join("sounds_v2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

struct BuiltinSpec {
    id: &'static str,
    name: &'static str,
    category: &'static str, // "broadcast" | "transition" | "ui_sfx" | "bgm" | "ambience"
    duration_sec: f64,
    recipe: &'static str,
    root_hz: f32,
    param: f32,
}

const BUILTIN_SPECS: &[BuiltinSpec] = &[
    // ===== 1. 廣播開場／片尾 (broadcast — 10) =====
    BuiltinSpec { id: "b-01", name: "向日葵暖陽開播片頭 (Sunflower Intro)", category: "broadcast", duration_sec: 4.5, recipe: "chord_arp", root_hz: 261.63, param: 1.0 },
    BuiltinSpec { id: "b-02", name: "新聞快報識別音 (News Bulletin)", category: "broadcast", duration_sec: 3.2, recipe: "news_ident", root_hz: 440.0, param: 1.0 },
    BuiltinSpec { id: "b-03", name: "Y2K 電台調頻開場 (FM Radio Tune-In)", category: "broadcast", duration_sec: 3.8, recipe: "radio_tune", root_hz: 329.63, param: 1.0 },
    BuiltinSpec { id: "b-04", name: "晨間清新木琴開場 (Morning Chime)", category: "broadcast", duration_sec: 4.0, recipe: "chord_arp", root_hz: 293.66, param: 1.2 },
    BuiltinSpec { id: "b-05", name: "科技評論脈動片頭 (Tech Pulse Intro)", category: "broadcast", duration_sec: 4.2, recipe: "synth_pulse", root_hz: 220.0, param: 1.5 },
    BuiltinSpec { id: "b-06", name: "深夜談話溫暖開場 (Late Night Warm)", category: "broadcast", duration_sec: 5.0, recipe: "warm_pad", root_hz: 196.0, param: 0.9 },
    BuiltinSpec { id: "b-07", name: "商業簡報專業進場 (Executive Ident)", category: "broadcast", duration_sec: 3.6, recipe: "chord_arp", root_hz: 349.23, param: 0.95 },
    BuiltinSpec { id: "b-08", name: "懸疑紀錄片揭幕音 (Mystery Reveal)", category: "broadcast", duration_sec: 4.8, recipe: "dark_swell", root_hz: 130.81, param: 1.0 },
    BuiltinSpec { id: "b-09", name: "溫暖爵士片尾淡出 (Warm Jazz Outro)", category: "broadcast", duration_sec: 5.2, recipe: "warm_pad", root_hz: 246.94, param: 1.1 },
    BuiltinSpec { id: "b-10", name: "輕快收尾標誌鈴 (Bright Sign-Off)", category: "broadcast", duration_sec: 3.0, recipe: "chord_arp", root_hz: 392.0, param: 1.3 },

    // ===== 2. 過場與轉場 (transition — 12) =====
    BuiltinSpec { id: "t-01", name: "絲滑氣流轉場 (Silky Air Whoosh)", category: "transition", duration_sec: 1.3, recipe: "whoosh", root_hz: 520.0, param: 1.0 },
    BuiltinSpec { id: "t-02", name: "快速切鏡刷聲 (Fast Whip Swoop)", category: "transition", duration_sec: 0.8, recipe: "whoosh", root_hz: 900.0, param: 1.6 },
    BuiltinSpec { id: "t-03", name: "深沉低頻過場 (Deep Sub Whoosh)", category: "transition", duration_sec: 1.8, recipe: "whoosh", root_hz: 240.0, param: 0.7 },
    BuiltinSpec { id: "t-04", name: "柔和反轉吸氣感 (Reverse Swell)", category: "transition", duration_sec: 1.6, recipe: "reverse_swell", root_hz: 440.0, param: 1.0 },
    BuiltinSpec { id: "t-05", name: "木琴上升章節過場 (Marimba Rise)", category: "transition", duration_sec: 1.5, recipe: "rising_bells", root_hz: 523.25, param: 1.0 },
    BuiltinSpec { id: "t-06", name: "豎琴夢幻滑音 (Dreamy Harp Gliss)", category: "transition", duration_sec: 2.2, recipe: "rising_bells", root_hz: 392.0, param: 1.4 },
    BuiltinSpec { id: "t-07", name: "復古收音機換台 (Radio Static Switch)", category: "transition", duration_sec: 1.1, recipe: "radio_tune", root_hz: 600.0, param: 1.8 },
    BuiltinSpec { id: "t-08", name: "老電視雪花切場 (VHS Tape Glitch)", category: "transition", duration_sec: 0.9, recipe: "glitch_burst", root_hz: 320.0, param: 1.2 },
    BuiltinSpec { id: "t-09", name: "玻璃風鈴清脆過場 (Glass Wind Chime)", category: "transition", duration_sec: 2.0, recipe: "rising_bells", root_hz: 880.0, param: 1.1 },
    BuiltinSpec { id: "t-10", name: "低音重擊轉場 (Cinematic Impact Drop)", category: "transition", duration_sec: 2.4, recipe: "dark_swell", root_hz: 95.0, param: 1.5 },
    BuiltinSpec { id: "t-11", name: "輕快氣泡切換 (Bubble Pop Sweep)", category: "transition", duration_sec: 0.9, recipe: "pop_sequence", root_hz: 480.0, param: 1.2 },
    BuiltinSpec { id: "t-12", name: "三連音節奏過場 (Triplet Stinger)", category: "transition", duration_sec: 1.4, recipe: "news_ident", root_hz: 587.33, param: 1.3 },

    // ===== 3. 綜藝與提示音效 (ui_sfx — 16) =====
    BuiltinSpec { id: "s-01", name: "正確答對叮咚 (Correct Ding-Dong)", category: "ui_sfx", duration_sec: 1.2, recipe: "ding_dong", root_hz: 659.25, param: 1.0 },
    BuiltinSpec { id: "s-02", name: "錯誤扣分蜂鳴 (Wrong Answer Buzzer)", category: "ui_sfx", duration_sec: 0.9, recipe: "buzzer", root_hz: 145.0, param: 1.0 },
    BuiltinSpec { id: "s-03", name: "靈感閃現叮一聲 (Idea Sparkle Ping)", category: "ui_sfx", duration_sec: 1.4, recipe: "sparkle", root_hz: 1046.5, param: 1.0 },
    BuiltinSpec { id: "s-04", name: "重點強調氣泡音 (Focus Pop)", category: "ui_sfx", duration_sec: 0.45, recipe: "pop_single", root_hz: 520.0, param: 1.0 },
    BuiltinSpec { id: "s-05", name: "柔和訊息通知鈴 (Soft Notify Chime)", category: "ui_sfx", duration_sec: 1.0, recipe: "ding_dong", root_hz: 783.99, param: 1.2 },
    BuiltinSpec { id: "s-06", name: "清脆按鍵確認音 (UI Click Confirm)", category: "ui_sfx", duration_sec: 0.35, recipe: "pop_single", root_hz: 880.0, param: 1.5 },
    BuiltinSpec { id: "s-07", name: "打字機快速連打 (Typewriter Burst)", category: "ui_sfx", duration_sec: 1.8, recipe: "click_train", root_hz: 1200.0, param: 1.0 },
    BuiltinSpec { id: "s-08", name: "時鐘滴答倒數 4 秒 (Clock Tick-Tock)", category: "ui_sfx", duration_sec: 4.0, recipe: "clock_tick", root_hz: 900.0, param: 1.0 },
    BuiltinSpec { id: "s-09", name: "心跳緊張低鼓 (Heartbeat Tension)", category: "ui_sfx", duration_sec: 3.2, recipe: "heartbeat", root_hz: 62.0, param: 1.0 },
    BuiltinSpec { id: "s-10", name: "疑問上升滑音 (Question Huh? Slide)", category: "ui_sfx", duration_sec: 0.8, recipe: "pitch_slide", root_hz: 320.0, param: 1.6 },
    BuiltinSpec { id: "s-11", name: "尷尬烏鴉滑落音 (Fail Slide Down)", category: "ui_sfx", duration_sec: 1.1, recipe: "pitch_slide", root_hz: 520.0, param: 0.5 },
    BuiltinSpec { id: "s-12", name: "成功升級歡呼號角 (Level Up Fanfare)", category: "ui_sfx", duration_sec: 2.1, recipe: "chord_arp", root_hz: 523.25, param: 1.5 },
    BuiltinSpec { id: "s-13", name: "倒數 3-2-1 開始嗶聲 (3-2-1 Go Beeps)", category: "ui_sfx", duration_sec: 3.2, recipe: "countdown", root_hz: 660.0, param: 1.0 },
    BuiltinSpec { id: "s-14", name: "節目消音嗶聲 1kHz (Censor Bleep)", category: "ui_sfx", duration_sec: 0.75, recipe: "bleep", root_hz: 1000.0, param: 1.0 },
    BuiltinSpec { id: "s-15", name: "收銀機叮噹入帳 (Cash Register Ping)", category: "ui_sfx", duration_sec: 1.3, recipe: "sparkle", root_hz: 1318.5, param: 1.3 },
    BuiltinSpec { id: "s-16", name: "戲劇性重音頓點 (Dramatic Sting)", category: "ui_sfx", duration_sec: 1.9, recipe: "dark_swell", root_hz: 164.81, param: 1.4 },

    // ===== 4. 背景音樂 BGM (bgm — 14) =====
    BuiltinSpec { id: "m-01", name: "咖啡廳 Lo-Fi 溫暖墊樂 (Cafe Lo-Fi Bed)", category: "bgm", duration_sec: 16.0, recipe: "lofi_bed", root_hz: 220.0, param: 1.0 },
    BuiltinSpec { id: "m-02", name: "深夜爵士電鋼琴 (Midnight Rhodes)", category: "bgm", duration_sec: 16.0, recipe: "lofi_bed", root_hz: 196.0, param: 0.85 },
    BuiltinSpec { id: "m-03", name: "晨間陽光原聲撥弦 (Morning Acoustic)", category: "bgm", duration_sec: 16.0, recipe: "bright_arp_bed", root_hz: 261.63, param: 1.0 },
    BuiltinSpec { id: "m-04", name: "科技新聞理性脈動 (Tech Analysis Pulse)", category: "bgm", duration_sec: 16.0, recipe: "synth_pulse", root_hz: 174.61, param: 1.1 },
    BuiltinSpec { id: "m-05", name: "輕快 Vlog 旅遊節奏 (Upbeat Vlog Loop)", category: "bgm", duration_sec: 16.0, recipe: "bright_arp_bed", root_hz: 293.66, param: 1.2 },
    BuiltinSpec { id: "m-06", name: "專注閱讀柔和氛圍墊 (Deep Focus Pad)", category: "bgm", duration_sec: 18.0, recipe: "warm_pad", root_hz: 164.81, param: 0.7 },
    BuiltinSpec { id: "m-07", name: "溫暖故事弦樂襯底 (Storytelling Strings)", category: "bgm", duration_sec: 18.0, recipe: "warm_pad", root_hz: 220.0, param: 0.85 },
    BuiltinSpec { id: "m-08", name: "懸疑調查低頻底樂 (True Crime Tension)", category: "bgm", duration_sec: 16.0, recipe: "dark_swell", root_hz: 110.0, param: 0.9 },
    BuiltinSpec { id: "m-09", name: "Y2K 復古合成波 (Retro Y2K Synthwave)", category: "bgm", duration_sec: 16.0, recipe: "synth_pulse", root_hz: 246.94, param: 1.3 },
    BuiltinSpec { id: "m-10", name: "商業訪談穩重節拍 (Business Talk Bed)", category: "bgm", duration_sec: 16.0, recipe: "lofi_bed", root_hz: 246.94, param: 1.05 },
    BuiltinSpec { id: "m-11", name: "日系治癒電鋼琴 (Japanese Chill Keys)", category: "bgm", duration_sec: 16.0, recipe: "lofi_bed", root_hz: 261.63, param: 0.9 },
    BuiltinSpec { id: "m-12", name: "海邊微風輕鬆吉他 (Coastal Breeze)", category: "bgm", duration_sec: 16.0, recipe: "bright_arp_bed", root_hz: 220.0, param: 0.9 },
    BuiltinSpec { id: "m-13", name: "知識說書沉穩背景 (Explainer Minimal)", category: "bgm", duration_sec: 16.0, recipe: "synth_pulse", root_hz: 196.0, param: 0.85 },
    BuiltinSpec { id: "m-14", name: "溫馨結尾感謝曲 (Heartfelt Outro Bed)", category: "bgm", duration_sec: 14.0, recipe: "warm_pad", root_hz: 261.63, param: 1.0 },

    // ===== 5. 環境氛圍 (ambience — 12) =====
    BuiltinSpec { id: "a-01", name: "午後窗邊細雨聲 (Soft Window Rain)", category: "ambience", duration_sec: 12.0, recipe: "pink_noise", root_hz: 900.0, param: 0.7 },
    BuiltinSpec { id: "a-02", name: "滂沱大雨雷鳴遠景 (Heavy Rain Ambience)", category: "ambience", duration_sec: 12.0, recipe: "pink_noise", root_hz: 520.0, param: 1.1 },
    BuiltinSpec { id: "a-03", name: "海浪規律拍岸聲 (Ocean Waves Loop)", category: "ambience", duration_sec: 14.0, recipe: "ocean_waves", root_hz: 400.0, param: 1.0 },
    BuiltinSpec { id: "a-04", name: "深夜壁爐木柴劈啪 (Cozy Fireplace)", category: "ambience", duration_sec: 12.0, recipe: "crackle_warm", root_hz: 260.0, param: 1.0 },
    BuiltinSpec { id: "a-05", name: "黑膠唱片復古底噪 (Vinyl Crackle)", category: "ambience", duration_sec: 12.0, recipe: "crackle_warm", root_hz: 1400.0, param: 0.6 },
    BuiltinSpec { id: "a-06", name: "咖啡館溫暖背景氣息 (Cafe Room Tone)", category: "ambience", duration_sec: 12.0, recipe: "brown_noise", root_hz: 320.0, param: 0.8 },
    BuiltinSpec { id: "a-07", name: "圖書館靜謐空間感 (Quiet Room Tone)", category: "ambience", duration_sec: 10.0, recipe: "brown_noise", root_hz: 220.0, param: 0.35 },
    BuiltinSpec { id: "a-08", name: "飛機客艙柔和低鳴 (Airplane Cabin Hum)", category: "ambience", duration_sec: 12.0, recipe: "brown_noise", root_hz: 150.0, param: 0.9 },
    BuiltinSpec { id: "a-09", name: "森林微風吹拂樹梢 (Forest Wind)", category: "ambience", duration_sec: 12.0, recipe: "ocean_waves", root_hz: 680.0, param: 0.7 },
    BuiltinSpec { id: "a-10", name: "城市深夜遠方車流 (Night City Hum)", category: "ambience", duration_sec: 12.0, recipe: "brown_noise", root_hz: 190.0, param: 0.75 },
    BuiltinSpec { id: "a-11", name: "清晨林間微弱鳥鳴 (Morning Forest Birds)", category: "ambience", duration_sec: 10.0, recipe: "bird_chirps", root_hz: 2200.0, param: 1.0 },
    BuiltinSpec { id: "a-12", name: "復古電台靜電白噪 (Analog Broadcast Hiss)", category: "ambience", duration_sec: 10.0, recipe: "pink_noise", root_hz: 1600.0, param: 0.45 },
];

fn write_wav_f32(path: &PathBuf, sample_rate: u32, samples: &[f32]) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec).map_err(|e| e.to_string())?;
    for &s in samples {
        let clamped = s.clamp(-0.98, 0.98);
        writer
            .write_sample((clamped * 32767.0) as i16)
            .map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())
}

fn synth_spec(spec: &BuiltinSpec) -> Vec<f32> {
    let sr = 44100_u32;
    let total = (sr as f64 * spec.duration_sec) as usize;
    let mut out = vec![0.0_f32; total];
    let mut seed: u32 = spec.id.bytes().fold(0x1357_9BDF_u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let mut next_rand = || -> f32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0
    };
    let mut lp = 0.0_f32;
    let mut lp2 = 0.0_f32;
    let f0 = spec.root_hz;
    let p = spec.param;

    for (i, slot) in out.iter_mut().enumerate() {
        let t = i as f32 / sr as f32;
        let dur = spec.duration_sec as f32;
        let norm = (t / dur).clamp(0.0, 1.0);
        let fade = (t / 0.04).min(1.0) * ((dur - t) / 0.12).clamp(0.0, 1.0);

        let val = match spec.recipe {
            "chord_arp" => {
                let notes = [f0, f0 * 1.25, f0 * 1.5, f0 * 1.875, f0 * 2.0];
                let mut sum = 0.0;
                for (k, &freq) in notes.iter().enumerate() {
                    let onset = k as f32 * 0.16 / p;
                    if t >= onset {
                        let lt = t - onset;
                        let env = (-lt * 1.4).exp() * (lt / 0.015).min(1.0);
                        sum += ((2.0 * PI * freq * lt).sin() + 0.35 * (4.0 * PI * freq * lt).sin()) * env * 0.24;
                    }
                }
                sum
            }
            "news_ident" => {
                let notes = [f0, f0 * 1.25, f0 * 1.5, f0 * 2.0];
                let step = (t * 4.5 * p) as usize;
                let freq = notes[step % notes.len()];
                let lt = (t * 4.5 * p).fract() / (4.5 * p);
                let env = (-lt * 7.0).exp();
                ((2.0 * PI * freq * t).sin() + 0.4 * (6.0 * PI * freq * t).sin()) * env * 0.42
            }
            "radio_tune" => {
                let n = next_rand();
                let sweep = f0 + 900.0 * (norm * PI * 2.0).sin().abs();
                let carrier = (2.0 * PI * sweep * t).sin() * 0.18;
                let static_env = (1.0 - norm * 0.6) * 0.22;
                (n * static_env + carrier) * fade
            }
            "synth_pulse" => {
                let prog = [1.0_f32, 1.122, 1.25, 0.89];
                let bar = ((t * 0.5) as usize) % prog.len();
                let base = f0 * prog[bar];
                let pulse = ((t * 4.0 * p).fract() < 0.5) as i32 as f32 * 0.3 + 0.7;
                let bass = (2.0 * PI * (base * 0.5) * t).sin() * 0.25;
                let arp = (2.0 * PI * base * (1.0 + ((t * 4.0) as usize % 3) as f32 * 0.25) * t).sin() * 0.16 * pulse;
                (bass + arp) * fade
            }
            "warm_pad" => {
                let chord = [f0, f0 * 1.25, f0 * 1.5, f0 * 1.875];
                let lfo = 0.85 + 0.15 * (2.0 * PI * 0.35 * t).sin();
                let sum: f32 = chord.iter().map(|&fr| (2.0 * PI * fr * t).sin()).sum();
                (sum * 0.14 * lfo) * (t / 0.6).min(1.0) * ((dur - t) / 1.0).clamp(0.0, 1.0)
            }
            "dark_swell" => {
                let env = (norm * PI).sin();
                let sub = (2.0 * PI * f0 * t).sin() * 0.42;
                let fifth = (2.0 * PI * (f0 * 1.498) * t).sin() * 0.22;
                let grit = next_rand() * 0.05;
                (sub + fifth + grit) * env
            }
            "whoosh" => {
                let env = (norm * PI).sin().powf(1.4);
                let n = next_rand();
                let alpha = ((f0 * (0.4 + env * 1.8)) / sr as f32).clamp(0.01, 0.45);
                lp += alpha * (n - lp);
                (lp * 0.95 + (2.0 * PI * f0 * 0.35 * t).sin() * 0.12) * env
            }
            "reverse_swell" => {
                let env = norm.powf(2.4);
                let tone = (2.0 * PI * f0 * (0.7 + norm * 0.6) * t).sin() * 0.35;
                let n = next_rand() * 0.12;
                (tone + n) * env * ((dur - t) / 0.04).clamp(0.0, 1.0)
            }
            "rising_bells" => {
                let notes = [1.0, 1.122, 1.25, 1.5, 1.68, 2.0];
                let mut sum = 0.0;
                for (k, &m) in notes.iter().enumerate() {
                    let onset = (k as f32 / notes.len() as f32) * (dur * 0.65);
                    if t >= onset {
                        let lt = t - onset;
                        let env = (-lt * 3.8).exp();
                        sum += (2.0 * PI * (f0 * m) * lt).sin() * env * 0.25;
                    }
                }
                sum
            }
            "glitch_burst" => {
                let gate = if ((t * 28.0 * p) as usize) % 3 == 0 { 1.0 } else { 0.15 };
                let sq = if (2.0 * PI * f0 * (1.0 + norm) * t).sin() > 0.0 { 0.25 } else { -0.25 };
                (sq + next_rand() * 0.35) * gate * fade
            }
            "pop_sequence" => {
                let mut sum = 0.0;
                for k in 0..3 {
                    let onset = k as f32 * 0.22;
                    if t >= onset {
                        let lt = t - onset;
                        let env = (-lt * 16.0).exp();
                        let fr = f0 * (1.0 + k as f32 * 0.25) * (1.0 + lt * 3.0);
                        sum += (2.0 * PI * fr * lt).sin() * env * 0.45;
                    }
                }
                sum
            }
            "ding_dong" => {
                let mut sum = 0.0;
                let e1 = (-t * 4.5).exp();
                sum += (2.0 * PI * f0 * t).sin() * e1 * 0.45;
                if t >= 0.28 {
                    let lt = t - 0.28;
                    let e2 = (-lt * 3.2).exp();
                    sum += (2.0 * PI * (f0 * 1.25) * lt).sin() * e2 * 0.45;
                }
                sum
            }
            "buzzer" => {
                let saw = ((t * f0).fract() * 2.0 - 1.0) * 0.35;
                let saw2 = ((t * (f0 * 1.06)).fract() * 2.0 - 1.0) * 0.3;
                (saw + saw2) * fade
            }
            "sparkle" => {
                let e = (-t * 3.6).exp();
                ((2.0 * PI * f0 * t).sin() + 0.5 * (2.0 * PI * (f0 * 1.5) * t).sin() + 0.35 * (2.0 * PI * (f0 * 2.0) * t).sin()) * e * 0.32
            }
            "pop_single" => {
                let env = (-t * 22.0).exp();
                let fr = f0 * (1.0 + t * 5.0);
                (2.0 * PI * fr * t).sin() * env * 0.65
            }
            "click_train" => {
                let phase = (t * 9.5).fract();
                if phase < 0.08 {
                    let lt = phase / 9.5;
                    next_rand() * (-lt * 80.0).exp() * 0.6
                } else {
                    0.0
                }
            }
            "clock_tick" => {
                let phase = (t * 2.0).fract();
                if phase < 0.04 {
                    let lt = phase / 2.0;
                    let hi = if ((t * 2.0) as usize) % 2 == 0 { f0 } else { f0 * 0.78 };
                    (2.0 * PI * hi * lt).sin() * (-lt * 90.0).exp() * 0.65
                } else {
                    0.0
                }
            }
            "heartbeat" => {
                let beat = t % 0.85;
                let b1 = if beat < 0.16 { (2.0 * PI * f0 * beat).sin() * (-beat * 18.0).exp() } else { 0.0 };
                let b2 = if beat >= 0.22 && beat < 0.38 {
                    let lt = beat - 0.22;
                    (2.0 * PI * (f0 * 1.15) * lt).sin() * (-lt * 20.0).exp() * 0.75
                } else {
                    0.0
                };
                (b1 + b2) * 0.75
            }
            "pitch_slide" => {
                let fr = f0 * (1.0 + (p - 1.0) * norm);
                (2.0 * PI * fr * t).sin() * fade * 0.45
            }
            "countdown" => {
                let sec = t.floor() as usize;
                let lt = t.fract();
                let fr = if sec >= 3 { f0 * 1.5 } else { f0 };
                let env = if lt < 0.18 { (-lt * 8.0).exp() } else { 0.0 };
                (2.0 * PI * fr * lt).sin() * env * 0.55
            }
            "bleep" => (2.0 * PI * f0 * t).sin() * 0.42 * fade,
            "lofi_bed" => {
                let chords: &[[f32; 3]] = &[
                    [1.0, 1.25, 1.5],
                    [0.89, 1.122, 1.335],
                    [0.75, 1.0, 1.25],
                    [0.84, 1.059, 1.25],
                ];
                let bar = ((t / 2.0) as usize) % chords.len();
                let c = chords[bar];
                let wobble = 1.0 + 0.002 * (2.0 * PI * 0.4 * t).sin();
                let keys: f32 = c.iter().map(|&m| (2.0 * PI * (f0 * m * wobble) * t).sin()).sum::<f32>() * 0.11;
                let beat = (t * 1.5 * p).fract();
                let kick = if beat < 0.12 { (2.0 * PI * 68.0 * beat).sin() * (-beat * 22.0).exp() * 0.24 } else { 0.0 };
                let vinyl = next_rand() * 0.012;
                (keys + kick + vinyl) * (t / 0.6).min(1.0) * ((dur - t) / 1.2).clamp(0.0, 1.0)
            }
            "bright_arp_bed" => {
                let pattern = [1.0, 1.25, 1.5, 2.0, 1.5, 1.25, 1.122, 1.5];
                let step = (t * 4.0 * p) as usize;
                let lt = (t * 4.0 * p).fract() / (4.0 * p);
                let fr = f0 * pattern[step % pattern.len()];
                let pluck = (2.0 * PI * fr * lt).sin() * (-lt * 5.5).exp() * 0.24;
                let bass = (2.0 * PI * (f0 * 0.5) * t).sin() * 0.12;
                (pluck + bass) * (t / 0.5).min(1.0) * ((dur - t) / 1.2).clamp(0.0, 1.0)
            }
            "pink_noise" => {
                let n = next_rand();
                let alpha = (f0 / sr as f32).clamp(0.02, 0.35);
                lp += alpha * (n - lp);
                lp2 += (alpha * 0.5) * (lp - lp2);
                (lp2 * 0.45 * p) * (t / 0.8).min(1.0) * ((dur - t) / 1.0).clamp(0.0, 1.0)
            }
            "brown_noise" => {
                let n = next_rand();
                lp = (lp + 0.02 * n).clamp(-1.0, 1.0);
                let alpha = (f0 / sr as f32).clamp(0.005, 0.12);
                lp2 += alpha * (lp - lp2);
                (lp2 * 0.55 * p) * (t / 0.8).min(1.0) * ((dur - t) / 1.0).clamp(0.0, 1.0)
            }
            "ocean_waves" => {
                let swell = 0.35 + 0.65 * (0.5 + 0.5 * (2.0 * PI * 0.16 * t).sin());
                let n = next_rand();
                lp += 0.06 * (n - lp);
                (lp * 0.42 * swell * p) * (t / 1.0).min(1.0) * ((dur - t) / 1.2).clamp(0.0, 1.0)
            }
            "crackle_warm" => {
                let n = next_rand();
                lp += 0.03 * (n - lp);
                let pop = if next_rand() > 0.996 { next_rand() * 0.38 } else { 0.0 };
                (lp * 0.28 + pop) * p * (t / 0.6).min(1.0) * ((dur - t) / 0.8).clamp(0.0, 1.0)
            }
            "bird_chirps" => {
                let n = next_rand();
                lp += 0.02 * (n - lp);
                let slot_t = t % 1.7;
                let chirp = if slot_t < 0.22 {
                    let fr = f0 + 900.0 * (slot_t * 24.0).sin();
                    (2.0 * PI * fr * slot_t).sin() * (slot_t * PI / 0.22).sin() * 0.16
                } else {
                    0.0
                };
                (lp * 0.16 + chirp) * (t / 0.6).min(1.0) * ((dur - t) / 0.8).clamp(0.0, 1.0)
            }
            _ => (2.0 * PI * f0 * t).sin() * 0.3 * fade,
        };
        *slot = val;
    }
    out
}

/// Fast catalog listing of all 64 built-in sounds (synthesizes WAV lazily on demand).
pub fn ensure_builtin_sounds() -> Vec<SoundAsset> {
    let dir = sounds_dir();
    BUILTIN_SPECS
        .iter()
        .map(|s| {
            let p = dir.join(format!("{}.wav", s.id));
            SoundAsset {
                id: s.id.to_string(),
                name: s.name.to_string(),
                category: s.category.to_string(),
                duration_sec: s.duration_sec,
                license: "CC0 內建免版稅".to_string(),
                author: "HelioVox Studio".to_string(),
                local_path: Some(p.to_string_lossy().to_string()),
                preview_url: None,
            }
        })
        .collect()
}

/// Ensures a built-in sound's WAV exists on disk (synthesizes in ~15ms if first access).
pub fn materialize_builtin_sound(asset_id: &str) -> Result<String, String> {
    let dir = sounds_dir();
    let path = dir.join(format!("{asset_id}.wav"));
    if path.exists() {
        return Ok(path.to_string_lossy().to_string());
    }
    let spec = BUILTIN_SPECS
        .iter()
        .find(|s| s.id == asset_id)
        .ok_or_else(|| format!("找不到內建音效 {asset_id}"))?;
    let samples = synth_spec(spec);
    write_wav_f32(&path, 44100, &samples)?;
    Ok(path.to_string_lossy().to_string())
}

/// Browse & filter Japan's #1 free commercial-use SFX library: 効果音ラボ (soundeffect-lab.info) — ZERO API KEY!
pub async fn browse_jp_soundeffect_lab(category: &str, query: &str) -> Result<Vec<SoundAsset>, String> {
    let valid_cat = match category {
        "anime" | "button" | "life" | "environment" | "battle" | "voice" => category,
        _ => "anime",
    };
    let page_url = format!("https://soundeffect-lab.info/sound/{valid_cat}/");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;

    let html = client
        .get(&page_url)
        .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
        .send()
        .await
        .map_err(|e| format!("無法連線至日本効果音ラボ: {e}"))?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    let q_lower = query.trim().to_lowercase();
    let mut out = Vec::new();
    let mut rest = html.as_str();
    let mut idx = 0usize;

    while let Some(li_start) = rest.find("<li><span>") {
        rest = &rest[li_start + 10..];
        let Some(span_end) = rest.find("</span>") else { break };
        let title = rest[..span_end].trim();
        let after_span = &rest[span_end + 7..];
        let Some(li_end) = after_span.find("</li>") else { break };
        let li_body = &after_span[..li_end];
        rest = &after_span[li_end + 5..];

        let Some(href_pos) = li_body.find("href=\"") else { continue };
        let after_href = &li_body[href_pos + 6..];
        let Some(href_end) = after_href.find('"') else { continue };
        let href = &after_href[..href_end];
        if !href.ends_with(".mp3") {
            continue;
        }

        // Description text before <a
        let desc = li_body
            .split("<a ")
            .next()
            .unwrap_or("")
            .trim()
            .replace("&amp;", "&");
        let full_name = if desc.is_empty() {
            title.to_string()
        } else {
            format!("{title} — {desc}")
        };

        if !q_lower.is_empty()
            && !full_name.to_lowercase().contains(&q_lower)
            && !href.to_lowercase().contains(&q_lower)
        {
            continue;
        }

        let mp3_url = if href.starts_with("http") {
            href.to_string()
        } else if href.starts_with('/') {
            format!("https://soundeffect-lab.info{href}")
        } else {
            format!("https://soundeffect-lab.info/sound/{valid_cat}/{href}")
        };

        idx += 1;
        out.push(SoundAsset {
            id: format!("jplab-{valid_cat}-{idx}"),
            name: full_name,
            category: if valid_cat == "environment" { "ambience".to_string() } else { "sfx".to_string() },
            duration_sec: 2.0,
            license: "商用免費・免標註 (効果音ラボ)".to_string(),
            author: "効果音ラボ (Japan)".to_string(),
            local_path: None,
            preview_url: Some(mp3_url),
        });
    }

    Ok(out)
}

/// Browse & search Envato Mixkit free stock music & video-editing SFX (ZERO API KEY, commercial-use free!).
/// kind: "music" (full-length BGM MP3s) | "sfx" (video-editing transitions, cinematic, pop, tech, nature SFX)
pub async fn search_mixkit_sounds(kind: &str, query: &str) -> Result<Vec<SoundAsset>, String> {
    let is_music = kind == "music";
    let q = query.trim().to_lowercase();
    let slug: String = q
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    let url = if is_music {
        if slug.is_empty() {
            "https://mixkit.co/free-stock-music/".to_string()
        } else {
            format!("https://mixkit.co/free-stock-music/discover/{slug}/")
        }
    } else if slug.is_empty() {
        "https://mixkit.co/free-sound-effects/transitions/".to_string()
    } else {
        format!("https://mixkit.co/free-sound-effects/discover/{slug}/")
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;

    let html = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
        .send()
        .await
        .map_err(|e| format!("無法連線至 Mixkit: {e}"))?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    let marker = "data-audio-player-preview-url-value=\"";
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut rest = html.as_str();
    let mut idx = 0usize;

    while let Some(pos) = rest.find(marker) {
        let after = &rest[pos + marker.len()..];
        let Some(end_quote) = after.find('"') else { break };
        let mp3_url = &after[..end_quote];
        let window_end = after.len().min(1800);
        let window = &after[..window_end];
        rest = &after[end_quote + 1..];

        if !mp3_url.starts_with("https://assets.mixkit.co/") || !mp3_url.ends_with(".mp3") {
            continue;
        }
        if !seen.insert(mp3_url.to_string()) {
            continue;
        }

        let title = window
            .find("item-grid-card__title")
            .and_then(|p| {
                let s = &window[p..];
                let gt = s.find('>')?;
                let lt = s[gt + 1..].find('<')?;
                Some(s[gt + 1..gt + 1 + lt].trim().replace("&#39;", "'").replace("&amp;", "&"))
            })
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| format!("Mixkit Track {}", idx + 1));

        idx += 1;
        out.push(SoundAsset {
            id: format!("mixkit-{}-{idx}", if is_music { "bgm" } else { "sfx" }),
            name: title,
            category: if is_music { "bgm".to_string() } else { "sfx".to_string() },
            duration_sec: if is_music { 90.0 } else { 3.0 },
            license: "Mixkit Free License (商用免費)".to_string(),
            author: if is_music { "Mixkit Stock Music".to_string() } else { "Mixkit Video SFX".to_string() },
            local_path: None,
            preview_url: Some(mp3_url.to_string()),
        });
    }

    Ok(out)
}

/// Search curated free high-quality BGM on Unminus (zero API key, free commercial/non-commercial use).
pub async fn search_unminus(query: &str) -> Result<Vec<SoundAsset>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let q = query.trim();
    let is_home = q.is_empty();
    let mut req_builder = if is_home {
        client.get("https://www.unminus.com/")
    } else {
        client.get("https://www.unminus.com/search").query(&[("query", q)])
    };
    req_builder = req_builder.header(
        "User-Agent",
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
    );

    let resp = req_builder
        .send()
        .await
        .map_err(|e| format!("Unminus 連線失敗: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Unminus 回應錯誤 (HTTP {})", resp.status()));
    }
    let html = resp.text().await.unwrap_or_default();

    fn extract_meta(block: &str, marker: &str) -> String {
        let Some(pos) = block.find(marker) else {
            return String::new();
        };
        let rest = &block[pos + marker.len()..];
        let Some(gt) = rest.find('>') else {
            return String::new();
        };
        let after = &rest[gt + 1..];
        let Some(end) = after.find('<') else {
            return String::new();
        };
        after[..end]
            .replace("&amp;", "&")
            .replace("&#39;", "'")
            .replace("&quot;", "\"")
            .trim()
            .to_string()
    }

    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let q_lower = q.to_lowercase();

    for part in html.split("true-media-player-track").skip(1) {
        let slice = &part[..part.len().min(1200)];
        let audio_url = extract_meta(slice, "tmplayer-meta=\"audio-url\"");
        if !audio_url.starts_with("http") || !seen.insert(audio_url.clone()) {
            continue;
        }
        let title = extract_meta(slice, "tmplayer-meta=\"title\"");
        let artist = extract_meta(slice, "tmplayer-meta=\"artist\"");
        let genre = extract_meta(slice, "tmplayer-meta=\"genre\"");
        let display_name = if title.is_empty() {
            "Unminus Track".to_string()
        } else if genre.is_empty() {
            title.clone()
        } else {
            format!("{title} ({genre})")
        };

        if !q_lower.is_empty() {
            let hay = format!("{display_name} {artist} {genre}").to_lowercase();
            // Keep all search-endpoint hits, or filter homepage fallback cleanly
            if is_home && !hay.contains(&q_lower) {
                continue;
            }
        }

        let hash: u64 = audio_url
            .bytes()
            .fold(0xcbf29ce484222325_u64, |acc, b| acc.wrapping_mul(0x100000001b3) ^ (b as u64));

        out.push(SoundAsset {
            id: format!("unm-{hash:x}"),
            name: display_name,
            category: "bgm".to_string(),
            duration_sec: 120.0,
            license: "Unminus Free (No Attribution)".to_string(),
            author: if artist.is_empty() { "Unminus".to_string() } else { artist },
            local_path: None,
            preview_url: Some(audio_url),
        });
        if out.len() >= 48 {
            break;
        }
    }

    // If Unminus /search returned 0 (some tags only appear on homepage), fallback to filtering homepage
    if out.is_empty() && !q.is_empty() {
        let home = client
            .get("https://www.unminus.com/")
            .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
            .send()
            .await
            .ok();
        if let Some(hr) = home {
            if let Ok(hhtml) = hr.text().await {
                for part in hhtml.split("true-media-player-track").skip(1) {
                    let slice = &part[..part.len().min(1200)];
                    let audio_url = extract_meta(slice, "tmplayer-meta=\"audio-url\"");
                    if !audio_url.starts_with("http") || !seen.insert(audio_url.clone()) {
                        continue;
                    }
                    let title = extract_meta(slice, "tmplayer-meta=\"title\"");
                    let artist = extract_meta(slice, "tmplayer-meta=\"artist\"");
                    let genre = extract_meta(slice, "tmplayer-meta=\"genre\"");
                    let hay = format!("{title} {artist} {genre}").to_lowercase();
                    if !hay.contains(&q_lower) {
                        continue;
                    }
                    let hash: u64 = audio_url
                        .bytes()
                        .fold(0xcbf29ce484222325_u64, |acc, b| acc.wrapping_mul(0x100000001b3) ^ (b as u64));
                    out.push(SoundAsset {
                        id: format!("unm-{hash:x}"),
                        name: if genre.is_empty() { title } else { format!("{title} ({genre})") },
                        category: "bgm".to_string(),
                        duration_sec: 120.0,
                        license: "Unminus Free (No Attribution)".to_string(),
                        author: if artist.is_empty() { "Unminus".to_string() } else { artist },
                        local_path: None,
                        preview_url: Some(audio_url),
                    });
                }
            }
        }
    }
    Ok(out)
}

/// Search Openverse official public Audio API (WordPress — CC0 / Public Domain, zero API key).
pub async fn search_openverse(query: &str, category: &str) -> Result<Vec<SoundAsset>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;

    let q = if query.trim().is_empty() {
        if category == "music" { "ambient piano" } else { "whoosh" }
    } else {
        query.trim()
    };

    let mut params: Vec<(&str, &str)> = vec![
        ("q", q),
        ("license", "cc0,pdm"),
        ("page_size", "20"),
    ];
    if category == "music" {
        params.push(("category", "music"));
    } else if category == "sfx" {
        params.push(("category", "sound_effect"));
    }

    let resp = client
        .get("https://api.openverse.org/v1/audio/")
        .header("User-Agent", "HelioVox/1.4.3 (https://github.com/joyce5438/HelioVox)")
        .query(&params)
        .send()
        .await
        .map_err(|e| format!("Openverse API 連線失敗: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Openverse API 錯誤 (HTTP {})", resp.status()));
    }

    let json: Value = resp.json().await.map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(results) = json.get("results").and_then(|v| v.as_array()) {
        for r in results {
            let Some(audio_url) = r.get("url").and_then(|v| v.as_str()).filter(|u| u.starts_with("http")) else {
                continue;
            };
            let id = r.get("id").and_then(|v| v.as_str()).unwrap_or("ov");
            let short_id = &id[..id.len().min(10)];
            let title = r.get("title").and_then(|v| v.as_str()).unwrap_or("Openverse Audio").trim().to_string();
            let dur_ms = r.get("duration").and_then(|v| v.as_f64()).unwrap_or(5000.0);
            let dur_sec = (dur_ms / 1000.0).clamp(0.2, 600.0);
            let lic = r.get("license").and_then(|v| v.as_str()).unwrap_or("cc0").to_uppercase();
            let creator = r.get("creator").and_then(|v| v.as_str()).unwrap_or("Openverse").to_string();
            out.push(SoundAsset {
                id: format!("ov-{short_id}"),
                name: title,
                category: if dur_sec > 15.0 { "bgm".to_string() } else { "sfx".to_string() },
                duration_sec: dur_sec,
                license: format!("{lic} (Openverse)"),
                author: creator,
                local_path: None,
                preview_url: Some(audio_url.to_string()),
            });
        }
    }
    Ok(out)
}

/// Optional Freesound CC0 search (when user supplies a free Freesound API Key).
pub async fn search_freesound(api_key: &str, query: &str) -> Result<Vec<SoundAsset>, String> {
    if api_key.trim().is_empty() {
        return Err("請先於「偏好設定 → AI 引擎與金鑰」填入免費申請的 Freesound API Key".to_string());
    }
    let client = reqwest::Client::new();
    let resp = client
        .get("https://freesound.org/apiv2/search/text/")
        .query(&[
            ("query", query),
            ("filter", "license:\"Creative Commons 0\" duration:[0.2 TO 180]"),
            ("fields", "id,name,duration,username,license,previews"),
            ("page_size", "30"),
            ("token", api_key.trim()),
        ])
        .send()
        .await
        .map_err(|e| format!("Freesound 搜尋失敗: {e}"))?;

    if !resp.status().is_success() {
        let code = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Freesound API 錯誤 ({code}): {body}"));
    }

    let json: Value = resp.json().await.map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(results) = json.get("results").and_then(|v| v.as_array()) {
        for r in results {
            let id = r.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
            let name = r.get("name").and_then(|v| v.as_str()).unwrap_or("Sound").to_string();
            let dur = r.get("duration").and_then(|v| v.as_f64()).unwrap_or(2.0);
            let author = r.get("username").and_then(|v| v.as_str()).unwrap_or("CC0").to_string();
            let preview = r
                .pointer("/previews/preview-hq-mp3")
                .or_else(|| r.pointer("/previews/preview-lq-mp3"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            if preview.is_some() {
                out.push(SoundAsset {
                    id: format!("fs-{id}"),
                    name,
                    category: if dur > 15.0 { "bgm".to_string() } else { "sfx".to_string() },
                    duration_sec: dur,
                    license: "CC0 (Freesound)".to_string(),
                    author,
                    local_path: None,
                    preview_url: preview,
                });
            }
        }
    }
    Ok(out)
}

/// Download any online preview audio into local cache (handles Japanese SoundEffect-Lab Referer cleanly).
pub async fn download_sound_to_cache(asset_id: &str, url: &str) -> Result<String, String> {
    let dir = sounds_dir().join("cache");
    let _ = std::fs::create_dir_all(&dir);
    let safe_id: String = asset_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let ext = if url.contains(".ogg") || url.contains(".oga") {
        "ogg"
    } else if url.contains(".wav") {
        "wav"
    } else {
        "mp3"
    };
    let dest = dir.join(format!("{safe_id}.{ext}"));
    if dest.exists() {
        return Ok(dest.to_string_lossy().to_string());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let mut req = client
        .get(url)
        .header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36");
    if url.contains("soundeffect-lab.info") {
        req = req.header("Referer", "https://soundeffect-lab.info/");
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("下載線上音效失敗: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("下載線上音效失敗: HTTP {}", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
    Ok(dest.to_string_lossy().to_string())
}

// =========================================================================
// Persistent Local AI Generated Music Library (Lyria)
// =========================================================================

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AiMusicRecord {
    pub id: String,
    pub name: String,
    pub prompt: String,
    pub model: String,
    pub duration_sec: f64,
    pub file_path: String,
    pub created_at: String,
}

impl AiMusicRecord {
    pub fn to_sound_asset(&self) -> SoundAsset {
        SoundAsset {
            id: self.id.clone(),
            name: self.name.clone(),
            category: "ai_music".to_string(),
            duration_sec: self.duration_sec,
            license: if self.model == "lyria-3.5" {
                "Lyria 3.5".to_string()
            } else {
                "Lyria 3 Clip".to_string()
            },
            author: self.prompt.clone(),
            local_path: Some(self.file_path.clone()),
            preview_url: None,
        }
    }
}

pub fn ai_music_dir() -> PathBuf {
    let dir = app_support_dir().join("ai_music");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn ai_music_index_path() -> PathBuf {
    ai_music_dir().join("index.json")
}

fn load_ai_music_records() -> Vec<AiMusicRecord> {
    let path = ai_music_index_path();
    let Ok(txt) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let records: Vec<AiMusicRecord> = serde_json::from_str(&txt).unwrap_or_default();
    records
        .into_iter()
        .filter(|r| std::path::Path::new(&r.file_path).exists())
        .collect()
}

fn write_ai_music_records(records: &[AiMusicRecord]) -> Result<(), String> {
    let path = ai_music_index_path();
    let txt = serde_json::to_string_pretty(records).map_err(|e| e.to_string())?;
    std::fs::write(path, txt).map_err(|e| e.to_string())
}

pub fn list_ai_music() -> Vec<SoundAsset> {
    load_ai_music_records()
        .into_iter()
        .map(|r| r.to_sound_asset())
        .collect()
}

pub fn save_ai_music_record(rec: AiMusicRecord) -> Result<SoundAsset, String> {
    let mut records = load_ai_music_records();
    let asset = rec.to_sound_asset();
    records.insert(0, rec);
    write_ai_music_records(&records)?;
    Ok(asset)
}

pub fn rename_ai_music(id: &str, new_name: &str) -> Result<SoundAsset, String> {
    let trimmed = new_name.trim();
    if trimmed.is_empty() {
        return Err("名稱不可為空".to_string());
    }
    let mut records = load_ai_music_records();
    let mut updated: Option<SoundAsset> = None;
    for r in &mut records {
        if r.id == id {
            r.name = trimmed.to_string();
            updated = Some(r.to_sound_asset());
            break;
        }
    }
    let asset = updated.ok_or_else(|| format!("找不到 AI 配樂項目: {id}"))?;
    write_ai_music_records(&records)?;
    Ok(asset)
}

pub fn delete_ai_music(id: &str) -> Result<(), String> {
    let mut records = load_ai_music_records();
    if let Some(pos) = records.iter().position(|r| r.id == id) {
        let removed = records.remove(pos);
        let _ = std::fs::remove_file(&removed.file_path);
        write_ai_music_records(&records)?;
        Ok(())
    } else {
        Err(format!("找不到 AI 配樂項目: {id}"))
    }
}
