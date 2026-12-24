use crate::models::{ExportRequest, ExportResult, Project, TimelineClip};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

pub fn hidden_command<S: AsRef<std::ffi::OsStr>>(program: S) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    command
}

fn media_binary(name: &str) -> std::path::PathBuf {
    let filename = if cfg!(target_os = "windows") {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    // 1. Always prefer app-bundled static binary first (immune to Homebrew / system dylib drift)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(target_os = "macos")]
            {
                let macos_res = dir.join("../Resources/bin").join(&filename);
                if macos_res.exists() {
                    return macos_res;
                }
            }
            for relative in ["bin", "resources/bin", "resources", ""] {
                let path = dir.join(relative).join(&filename);
                if path.exists() {
                    return path;
                }
            }
        }
    }
    // 2. Fallback to Homebrew (dev/test on macOS) or system PATH
    #[cfg(target_os = "macos")]
    for prefix in ["/opt/homebrew/bin", "/usr/local/bin"] {
        let path = Path::new(prefix).join(&filename);
        if path.exists() {
            return path;
        }
    }
    filename.into()
}

pub fn ffmpeg_bin() -> std::path::PathBuf { media_binary("ffmpeg") }
pub fn ffprobe_bin() -> std::path::PathBuf { media_binary("ffprobe") }

pub fn convert_to_24k_mono_wav(input: &str, output: &str) -> Result<(), String> {
    let status = hidden_command(ffmpeg_bin())
        .args([
            "-y",
            "-i",
            input,
            "-ar",
            "24000",
            "-ac",
            "1",
            "-sample_fmt",
            "s16",
            output,
        ])
        .output()
        .map_err(|e| format!("ffmpeg launch error: {e}"))?;
    if !status.status.success() {
        return Err(format!(
            "ffmpeg convert failed: {}",
            String::from_utf8_lossy(&status.stderr)
        ));
    }
    Ok(())
}

pub fn analyze_wav(path: &str, num_bars: usize) -> Result<(f64, Vec<f32>), String> {
    let mut reader = hound::WavReader::open(path).map_err(|e| format!("wav open error: {e}"))?;
    let spec = reader.spec();
    let sample_rate = spec.sample_rate as f64;
    let channels = spec.channels as usize;

    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            let max_val = (1_i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .filter_map(Result::ok)
                .map(|s| (s as f32 / max_val).abs())
                .collect()
        }
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .filter_map(Result::ok)
            .map(f32::abs)
            .collect(),
    };

    if samples.is_empty() || sample_rate <= 0.0 || channels == 0 {
        return Ok((0.0, vec![0.05; num_bars]));
    }

    let total_frames = samples.len() / channels;
    let duration = total_frames as f64 / sample_rate;
    let bars = num_bars.max(8);
    let chunk = (samples.len() / bars).max(1);
    let mut peaks = Vec::with_capacity(bars);
    for i in 0..bars {
        let start = i * chunk;
        let end = ((i + 1) * chunk).min(samples.len());
        if start >= samples.len() {
            peaks.push(0.04);
        } else {
            let mut m = 0.0_f32;
            for &v in &samples[start..end] {
                if v > m {
                    m = v;
                }
            }
            peaks.push(m.clamp(0.04, 1.0));
        }
    }
    Ok((duration, peaks))
}

pub fn probe_and_prepare_audio(input: &str, dest_wav: &str) -> Result<(f64, Vec<f32>), String> {
    convert_to_24k_mono_wav(input, dest_wav)?;
    analyze_wav(dest_wav, 64)
}

/// Detect leading and trailing silence inside a SINGLE audio clip's WAV file.
/// Never touches inter-clip gaps or start_sec — only returns (trim_start_sec, trim_end_sec)
/// for that individual clip, keeping a natural pad around speech edges.
pub fn detect_clip_silence_trim(
    wav_path: &str,
    threshold_db: f64,
    pad_sec: f64,
) -> Result<(f64, f64), String> {
    let mut reader = hound::WavReader::open(wav_path).map_err(|e| format!("wav open error: {e}"))?;
    let spec = reader.spec();
    let sample_rate = spec.sample_rate as usize;
    let channels = (spec.channels as usize).max(1);
    if sample_rate == 0 {
        return Ok((0.0, 0.0));
    }

    let mono: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            let max_val = (1_i64 << (spec.bits_per_sample - 1)) as f32;
            let raw: Vec<f32> = reader
                .samples::<i32>()
                .filter_map(Result::ok)
                .map(|s| s as f32 / max_val)
                .collect();
            if channels == 1 {
                raw
            } else {
                raw.chunks(channels)
                    .map(|ch| ch.iter().map(|v| v.abs()).fold(0.0_f32, f32::max))
                    .collect()
            }
        }
        hound::SampleFormat::Float => {
            let raw: Vec<f32> = reader.samples::<f32>().filter_map(Result::ok).collect();
            if channels == 1 {
                raw
            } else {
                raw.chunks(channels)
                    .map(|ch| ch.iter().map(|v| v.abs()).fold(0.0_f32, f32::max))
                    .collect()
            }
        }
    };

    let total_frames = mono.len();
    let duration = total_frames as f64 / sample_rate as f64;
    if duration < 0.25 {
        return Ok((0.0, 0.0));
    }

    // 10ms RMS analysis windows
    let win = (sample_rate / 100).max(1);
    let thresh_lin = 10.0_f64.powf(threshold_db.clamp(-65.0, -15.0) / 20.0) as f32;
    let num_windows = (total_frames + win - 1) / win;

    let mut first_active: Option<usize> = None;
    let mut last_active: Option<usize> = None;
    for w in 0..num_windows {
        let s = w * win;
        let e = ((w + 1) * win).min(total_frames);
        let sum_sq: f32 = mono[s..e].iter().map(|&x| x * x).sum();
        let rms = (sum_sq / (e - s).max(1) as f32).sqrt();
        if rms >= thresh_lin {
            if first_active.is_none() {
                first_active = Some(w);
            }
            last_active = Some(w);
        }
    }

    let (Some(fa), Some(la)) = (first_active, last_active) else {
        return Ok((0.0, 0.0));
    };

    let pad = pad_sec.clamp(0.01, 0.35);
    let speech_start = fa as f64 * 0.01;
    let speech_end = ((la + 1) as f64 * 0.01).min(duration);

    let mut trim_start = (speech_start - pad).max(0.0);
    let mut trim_end = (duration - speech_end - pad).max(0.0);

    // Ensure at least 0.2s remains
    if duration - trim_start - trim_end < 0.2 {
        trim_start = 0.0;
        trim_end = 0.0;
    }

    Ok((
        (trim_start * 100.0).round() / 100.0,
        (trim_end * 100.0).round() / 100.0,
    ))
}

/// Smart Auto-Ducking: splits BGM clips around merged speaker dialogue intervals so BGM
/// smoothly dips to `duck_gain` during speech and rises back to `normal_gain` in intros/outros/breaks.
pub fn apply_auto_ducking(
    project: &mut Project,
    duck_gain: f64,
    normal_gain: f64,
    fade_sec: f64,
    merge_gap_sec: f64,
) -> usize {
    let speaker_track_ids: std::collections::HashSet<&str> = project
        .tracks
        .iter()
        .filter(|t| t.kind == "speaker" && !t.muted)
        .map(|t| t.id.as_str())
        .collect();
    let bgm_track_ids: std::collections::HashSet<String> = project
        .tracks
        .iter()
        .filter(|t| t.kind == "bgm")
        .map(|t| t.id.clone())
        .collect();
    let track_speed: HashMap<&str, f64> = project
        .tracks
        .iter()
        .map(|t| (t.id.as_str(), t.speed.clamp(0.5, 2.0)))
        .collect();

    // 1. Collect all speaker clip timeline intervals
    let mut speech: Vec<(f64, f64)> = Vec::new();
    for c in &project.clips {
        if !speaker_track_ids.contains(c.track_id.as_str()) {
            continue;
        }
        let spd = (c.speed.clamp(0.5, 2.0) * track_speed.get(c.track_id.as_str()).copied().unwrap_or(1.0))
            .clamp(0.5, 2.0);
        let raw_dur = (c.source_duration_sec - c.trim_start_sec - c.trim_end_sec).max(0.05);
        let dur = raw_dur / spd;
        speech.push((c.start_sec.max(0.0), c.start_sec.max(0.0) + dur));
    }
    if speech.is_empty() || bgm_track_ids.is_empty() {
        return 0;
    }
    speech.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    // 2. Merge nearby speech intervals (so BGM doesn't pump between rapid back-and-forth lines)
    let gap = merge_gap_sec.clamp(0.1, 5.0);
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (s, e) in speech {
        if let Some(last) = merged.last_mut() {
            if s <= last.1 + gap {
                last.1 = last.1.max(e);
                continue;
            }
        }
        merged.push((s, e));
    }

    let duck = duck_gain.clamp(0.05, 1.0);
    let norm = normal_gain.clamp(0.1, 1.5);
    let xfade = fade_sec.clamp(0.1, 1.5);

    let mut new_clips: Vec<TimelineClip> = Vec::with_capacity(project.clips.len() + 8);
    let mut ducked_segments = 0_usize;

    for c in &project.clips {
        if !bgm_track_ids.contains(&c.track_id) {
            new_clips.push(c.clone());
            continue;
        }
        let spd = (c.speed.clamp(0.5, 2.0) * track_speed.get(c.track_id.as_str()).copied().unwrap_or(1.0))
            .clamp(0.5, 2.0);
        let raw_dur = (c.source_duration_sec - c.trim_start_sec - c.trim_end_sec).max(0.05);
        let clip_start = c.start_sec.max(0.0);
        let clip_end = clip_start + raw_dur / spd;

        // Gather split points strictly inside [clip_start + 0.25, clip_end - 0.25]
        let mut pts: Vec<f64> = vec![clip_start, clip_end];
        for &(ms, me) in &merged {
            if ms > clip_start + 0.25 && ms < clip_end - 0.25 {
                pts.push(ms);
            }
            if me > clip_start + 0.25 && me < clip_end - 0.25 {
                pts.push(me);
            }
        }
        pts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        pts.dedup_by(|a, b| (*a - *b).abs() < 0.15);

        if pts.len() == 2 {
            // Entire BGM clip is either inside speech or outside speech
            let mid = (clip_start + clip_end) * 0.5;
            let in_speech = merged.iter().any(|&(ms, me)| mid >= ms && mid <= me);
            let mut updated = c.clone();
            updated.gain = if in_speech { duck } else { norm };
            if in_speech {
                ducked_segments += 1;
            }
            new_clips.push(updated);
            continue;
        }

        // Split into smooth crossfaded sub-clips
        for idx in 0..(pts.len() - 1) {
            let seg_s = pts[idx];
            let seg_e = pts[idx + 1];
            let seg_dur = seg_e - seg_s;
            if seg_dur < 0.12 {
                continue;
            }
            let mid = (seg_s + seg_e) * 0.5;
            let in_speech = merged.iter().any(|&(ms, me)| mid >= ms && mid <= me);
            let offset_src = (seg_s - clip_start) * spd;
            let seg_src_dur = seg_dur * spd;
            let new_trim_start = (c.trim_start_sec + offset_src).clamp(0.0, c.source_duration_sec - 0.05);
            let new_trim_end = (c.source_duration_sec - new_trim_start - seg_src_dur).max(0.0);

            // Slice peaks proportionally
            let p_len = c.peaks.len().max(8);
            let p0 = ((new_trim_start / c.source_duration_sec.max(0.1)) * p_len as f64).floor() as usize;
            let p1 = (((c.source_duration_sec - new_trim_end) / c.source_duration_sec.max(0.1)) * p_len as f64).ceil() as usize;
            let sub_peaks = if p1 > p0 && p1 <= c.peaks.len() {
                c.peaks[p0..p1].to_vec()
            } else {
                c.peaks.clone()
            };

            let is_first = idx == 0;
            let is_last = idx + 2 == pts.len();
            let fi = if is_first { c.fade_in_sec } else { xfade.min(seg_dur * 0.4) };
            let fo = if is_last { c.fade_out_sec } else { xfade.min(seg_dur * 0.4) };

            let seg_clip = TimelineClip {
                id: if is_first {
                    c.id.clone()
                } else {
                    format!("clip-duck-{}", &uuid::Uuid::new_v4().to_string()[..8])
                },
                track_id: c.track_id.clone(),
                line_id: None,
                label: c.label.clone(),
                display_text: c.display_text.clone(),
                file_path: c.file_path.clone(),
                start_sec: (seg_s * 100.0).round() / 100.0,
                source_duration_sec: c.source_duration_sec,
                trim_start_sec: (new_trim_start * 100.0).round() / 100.0,
                trim_end_sec: (new_trim_end * 100.0).round() / 100.0,
                gain: if in_speech { duck } else { norm },
                speed: c.speed,
                fade_in_sec: (fi * 100.0).round() / 100.0,
                fade_out_sec: (fo * 100.0).round() / 100.0,
                peaks: sub_peaks,
            };
            if in_speech {
                ducked_segments += 1;
            }
            new_clips.push(seg_clip);
        }
    }

    project.clips = new_clips;
    ducked_segments
}

fn format_srt_time(sec: f64) -> String {
    let ms_total = (sec.max(0.0) * 1000.0).round() as u64;
    let hours = ms_total / 3_600_000;
    let mins = (ms_total % 3_600_000) / 60_000;
    let secs = (ms_total % 60_000) / 1000;
    let ms = ms_total % 1000;
    format!("{hours:02}:{mins:02}:{secs:02},{ms:03}")
}

fn visual_char_width(s: &str) -> f64 {
    s.chars()
        .map(|c| {
            if c.is_ascii() {
                0.45
            } else {
                1.0
            }
        })
        .sum()
}

fn speaking_weight(s: &str) -> f64 {
    let mut w: f64 = 0.0;
    for c in s.chars() {
        if c.is_whitespace() {
            w += 0.15;
        } else if matches!(c, '。' | '！' | '？' | '!' | '?' | '；' | ';') {
            w += 1.2;
        } else if matches!(c, '，' | ',' | '、' | '：' | ':' | '—') {
            w += 0.7;
        } else if c.is_ascii() {
            w += 0.42;
        } else {
            w += 1.0;
        }
    }
    w.max(0.5)
}

fn strip_trailing_srt_punct(s: &str) -> String {
    s.trim()
        .trim_end_matches(|c: char| matches!(c, '，' | '。' | '、' | '；' | '：' | ',' | '.' | ';'))
        .trim()
        .to_string()
}

fn split_by_delimiters(text: &str, delims: &[char]) -> Vec<String> {
    let mut parts = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        buf.push(c);
        // Handle em-dash pair "——" as a single break
        if c == '—' && i + 1 < chars.len() && chars[i + 1] == '—' && delims.contains(&'—') {
            buf.push(chars[i + 1]);
            i += 2;
            let trimmed = buf.trim().to_string();
            if !trimmed.is_empty() {
                parts.push(trimmed);
            }
            buf.clear();
            continue;
        }
        if delims.contains(&c) {
            // Keep closing quotes attached to the preceding clause
            while i + 1 < chars.len()
                && matches!(chars[i + 1], '」' | '』' | '”' | '"' | '）' | ')' | '》')
            {
                i += 1;
                buf.push(chars[i]);
            }
            let trimmed = buf.trim().to_string();
            if !trimmed.is_empty() {
                parts.push(trimmed);
            }
            buf.clear();
        }
        i += 1;
    }
    let tail = buf.trim().to_string();
    if !tail.is_empty() {
        parts.push(tail);
    }
    parts
}

fn hard_split_balanced(text: &str, max_width: f64) -> Vec<String> {
    let total = visual_char_width(text);
    if total <= max_width + 0.5 {
        return vec![text.trim().to_string()];
    }
    // Prefer splitting at ASCII whitespace for English/Latin text
    if text.contains(' ') {
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.len() > 1 {
            let mut out = Vec::new();
            let mut cur = String::new();
            for w in words {
                let candidate = if cur.is_empty() {
                    w.to_string()
                } else {
                    format!("{cur} {w}")
                };
                if !cur.is_empty() && visual_char_width(&candidate) > max_width {
                    out.push(cur);
                    cur = w.to_string();
                } else {
                    cur = candidate;
                }
            }
            if !cur.is_empty() {
                out.push(cur);
            }
            if out.len() > 1 {
                return out;
            }
        }
    }
    let chunks = (total / max_width).ceil().max(2.0) as usize;
    let target = total / (chunks as f64);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut cur_w = 0.0;
    for c in text.chars() {
        let cw = if c.is_ascii() { 0.45 } else { 1.0 };
        if !cur.is_empty() && cur_w + cw > target + 0.3 && out.len() + 1 < chunks {
            out.push(cur.trim().to_string());
            cur = String::new();
            cur_w = 0.0;
        }
        cur.push(c);
        cur_w += cw;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

pub(crate) fn split_subtitle_segments(
    text: &str,
    max_cjk_chars: usize,
    strip_trailing_punct: bool,
) -> Vec<String> {
    let clean = text.trim();
    if clean.is_empty() {
        return Vec::new();
    }
    if max_cjk_chars == 0 {
        let single = if strip_trailing_punct {
            strip_trailing_srt_punct(clean)
        } else {
            clean.to_string()
        };
        return vec![single];
    }
    let max_w = (max_cjk_chars as f64).max(6.0);

    // 1. Primary split on strong sentence boundaries
    let primary = split_by_delimiters(clean, &['。', '！', '？', '!', '?', '；', ';', '—']);
    // 2. Secondary split on commas/colons for clauses still longer than max_w
    let mut pieces = Vec::new();
    for seg in primary {
        if visual_char_width(&seg) <= max_w {
            pieces.push(seg);
        } else {
            let sub = split_by_delimiters(&seg, &['，', ',', '、', '：', ':']);
            for s in sub {
                if visual_char_width(&s) <= max_w {
                    pieces.push(s);
                } else {
                    pieces.extend(hard_split_balanced(&s, max_w));
                }
            }
        }
    }

    // 3. Greedily pack short adjacent pieces up to max_w (avoiding over-fragmentation)
    let mut packed: Vec<String> = Vec::new();
    for p in pieces {
        if let Some(last) = packed.last_mut() {
            let ends_strong = last.ends_with(|c: char| matches!(c, '。' | '！' | '？' | '!' | '?'));
            let combined_w = visual_char_width(last) + visual_char_width(&p);
            if !ends_strong && combined_w <= max_w {
                if last.chars().last().is_some_and(|c| c.is_ascii_alphanumeric())
                    && p.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
                {
                    last.push(' ');
                }
                last.push_str(&p);
                continue;
            }
        }
        packed.push(p);
    }

    // 4. Merge tiny trailing orphan (<= 3 CJK chars) into previous cue if reasonable
    if packed.len() >= 2 {
        let last_w = visual_char_width(packed.last().unwrap());
        let prev_w = visual_char_width(&packed[packed.len() - 2]);
        if last_w <= 3.0 && prev_w + last_w <= max_w + 3.5 {
            let tail = packed.pop().unwrap();
            let prev = packed.last_mut().unwrap();
            prev.push_str(&tail);
        }
    }

    if strip_trailing_punct {
        packed
            .into_iter()
            .map(|s| strip_trailing_srt_punct(&s))
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        packed
    }
}

/// Computes a 10ms RMS energy envelope for the trimmed portion of a WAV clip,
/// then snaps each estimated subtitle boundary to the nearest natural speech pause (energy valley).
fn compute_wav_rms_envelope(
    wav_path: &str,
    trim_start_sec: f64,
    trim_end_sec: f64,
    hop_sec: f64,
) -> Option<Vec<f32>> {
    let reader = hound::WavReader::open(wav_path).ok()?;
    let spec = reader.spec();
    let sr = spec.sample_rate as usize;
    let ch = spec.channels.max(1) as usize;
    if sr == 0 {
        return None;
    }
    let mono: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            let max_v = ((1i64 << (spec.bits_per_sample.saturating_sub(1))) as f32).max(1.0);
            let samples: Vec<i32> = reader.into_samples::<i32>().filter_map(Result::ok).collect();
            samples
                .chunks(ch)
                .map(|frame| {
                    let sum: f32 = frame.iter().map(|&s| s as f32 / max_v).sum();
                    sum / ch as f32
                })
                .collect()
        }
        hound::SampleFormat::Float => {
            let samples: Vec<f32> = reader.into_samples::<f32>().filter_map(Result::ok).collect();
            samples
                .chunks(ch)
                .map(|frame| frame.iter().sum::<f32>() / ch as f32)
                .collect()
        }
    };
    let start_idx = ((trim_start_sec.max(0.0)) * sr as f64).round() as usize;
    let trim_e_samples = ((trim_end_sec.max(0.0)) * sr as f64).round() as usize;
    let end_idx = mono.len().saturating_sub(trim_e_samples);
    if end_idx <= start_idx + sr / 20 {
        return None;
    }
    let slice = &mono[start_idx..end_idx];
    let hop = ((sr as f64) * hop_sec).round().max(1.0) as usize;
    let mut env = Vec::with_capacity(slice.len() / hop + 1);
    for chunk in slice.chunks(hop) {
        let mse: f32 = chunk.iter().map(|&x| x * x).sum::<f32>() / chunk.len() as f32;
        env.push(mse.sqrt());
    }
    Some(env)
}

pub(crate) fn align_segment_boundaries(
    segments: &[String],
    clip_start: f64,
    clip_dur: f64,
    wav_path: &str,
    trim_start_sec: f64,
    trim_end_sec: f64,
    eff_speed: f64,
) -> Vec<(f64, f64)> {
    let n = segments.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![(clip_start, clip_start + clip_dur)];
    }

    let weights: Vec<f64> = segments.iter().map(|s| speaking_weight(s)).collect();
    let total_w: f64 = weights.iter().sum::<f64>().max(1.0);

    let hop_sec = 0.01; // 10ms resolution in source audio
    let env = compute_wav_rms_envelope(wav_path, trim_start_sec, trim_end_sec, hop_sec);

    let mut cuts: Vec<f64> = Vec::with_capacity(n + 1);
    cuts.push(0.0);
    let mut acc_w = 0.0;
    for i in 0..(n - 1) {
        acc_w += weights[i];
        let est_t = clip_dur * (acc_w / total_w);
        let left_span = est_t - *cuts.last().unwrap();
        let right_span = clip_dur - est_t;
        let search_rad = (left_span.min(right_span) * 0.35).min(0.65);

        let snapped_t = if let Some(ref rms) = env {
            let lo = (est_t - search_rad).max(*cuts.last().unwrap() + 0.25);
            let hi = (est_t + search_rad).min(clip_dur - 0.25 * ((n - 1 - i) as f64));
            if hi > lo + 0.03 {
                // Convert playback offset -> source offset using eff_speed
                let idx_lo = ((lo * eff_speed) / hop_sec).floor().max(0.0) as usize;
                let idx_hi = (((hi * eff_speed) / hop_sec).ceil() as usize).min(rms.len().saturating_sub(1));
                let mut best_idx = ((est_t * eff_speed) / hop_sec).round() as usize;
                let mut best_score = f64::INFINITY;
                for idx in idx_lo..=idx_hi {
                    // 3-frame smoothed RMS to ignore single-sample spikes
                    let prev = rms[idx.saturating_sub(1)] as f64;
                    let cur = rms[idx] as f64;
                    let next = rms[(idx + 1).min(rms.len() - 1)] as f64;
                    let smoothed = (prev + cur + next) / 3.0;
                    let t_cand = (idx as f64 * hop_sec) / eff_speed;
                    let dist_norm = (t_cand - est_t).abs() / search_rad.max(0.05);
                    // Low RMS wins strongly; slight distance tie-breaker keeps flat silence near est_t
                    let score = smoothed + dist_norm * 0.015;
                    if score < best_score {
                        best_score = score;
                        best_idx = idx;
                    }
                }
                ((best_idx as f64 * hop_sec) / eff_speed).clamp(lo, hi)
            } else {
                est_t
            }
        } else {
            est_t
        };
        cuts.push(snapped_t);
    }
    cuts.push(clip_dur);

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push((clip_start + cuts[i], clip_start + cuts[i + 1]));
    }
    out
}

pub fn export_srt_file(
    project: &Project,
    srt_path: &str,
    max_cjk_chars: usize,
    strip_trailing_punct: bool,
) -> Result<(), String> {
    let track_map: HashMap<&str, (&str, bool, bool, f64)> = project
        .tracks
        .iter()
        .map(|t| (t.id.as_str(), (t.name.as_str(), t.muted, t.solo, t.speed)))
        .collect();
    let any_solo = project.tracks.iter().any(|t| t.solo);

    let mut voice_clips: Vec<&TimelineClip> = project
        .clips
        .iter()
        .filter(|c| {
            if c.display_text.trim().is_empty() {
                return false;
            }
            if let Some((_, muted, solo, _)) = track_map.get(c.track_id.as_str()) {
                if *muted {
                    return false;
                }
                if any_solo && !*solo {
                    return false;
                }
            }
            true
        })
        .collect();

    voice_clips.sort_by(|a, b| {
        a.start_sec
            .partial_cmp(&b.start_sec)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Only prepend speaker name when there are 2+ distinct active speakers (keeps solo narrations clean!)
    let distinct_speakers: std::collections::HashSet<&str> = voice_clips
        .iter()
        .map(|c| c.track_id.as_str())
        .collect();
    let multi_speaker = distinct_speakers.len() > 1;

    let mut out = String::new();
    let mut cue_idx = 1usize;
    for clip in &voice_clips {
        let track_spd = track_map
            .get(clip.track_id.as_str())
            .map(|(_, _, _, spd)| *spd)
            .unwrap_or(1.0);
        let eff_speed = (clip.speed * track_spd).clamp(0.5, 2.0);
        let raw_dur = (clip.source_duration_sec - clip.trim_start_sec - clip.trim_end_sec).max(0.05);
        let dur = (raw_dur / eff_speed).max(0.05);
        let start = clip.start_sec.max(0.0);
        let speaker = track_map
            .get(clip.track_id.as_str())
            .map(|(n, _, _, _)| *n)
            .unwrap_or("");

        let segments = split_subtitle_segments(&clip.display_text, max_cjk_chars, strip_trailing_punct);
        let spans = align_segment_boundaries(
            &segments,
            start,
            dur,
            &clip.file_path,
            clip.trim_start_sec,
            clip.trim_end_sec,
            eff_speed,
        );

        for (seg_i, (seg_text, (s, e))) in segments.into_iter().zip(spans.into_iter()).enumerate() {
            let line_text = if multi_speaker && seg_i == 0 && !speaker.is_empty() {
                format!("{speaker}：{seg_text}")
            } else {
                seg_text
            };
            out.push_str(&format!(
                "{cue_idx}\n{} --> {}\n{line_text}\n\n",
                format_srt_time(s),
                format_srt_time(e),
            ));
            cue_idx += 1;
        }
    }
    std::fs::write(srt_path, out).map_err(|e| format!("write srt failed: {e}"))
}

struct ExportMediaMeta<'a> {
    cover_image_path: Option<&'a str>,
    title: Option<&'a str>,
    artist: Option<&'a str>,
    album: Option<&'a str>,
    album_artist: Option<&'a str>,
    genre: Option<&'a str>,
    year: Option<&'a str>,
    track: Option<&'a str>,
    comment: Option<&'a str>,
}

const MIX_RATE: usize = 48_000;
const MIX_WINDOW: usize = MIX_RATE * 10;

struct ExportTemps(std::path::PathBuf);
impl ExportTemps {
    fn new() -> Result<Self, String> {
        let p = std::env::temp_dir().join(format!("heliovox-export-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&p).map_err(|e| e.to_string())?;
        Ok(Self(p))
    }
}
impl Drop for ExportTemps {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

// Direct PCM reader; only a small resampling block is held at any time.
fn read_pcm_block(reader: &mut hound::WavReader<std::io::BufReader<std::fs::File>>, start: u32, count: usize) -> Result<Vec<[f32; 2]>, String> {
    let spec = reader.spec();
    let channels = spec.channels as usize;
    if channels == 0 { return Err("WAV has no channels".into()); }
    reader.seek(start).map_err(|e| e.to_string())?;
    let mut result = Vec::with_capacity(count);
    if spec.sample_format == hound::SampleFormat::Float {
        let mut samples = reader.samples::<f32>();
        for _ in 0..count {
            let mut frame = [0.0; 2];
            for ch in 0..channels { let s = samples.next().transpose().map_err(|e| e.to_string())?.unwrap_or(0.0); if ch < 2 { frame[ch] = s; } }
            if channels == 1 { frame[1] = frame[0]; } result.push(frame);
        }
    } else {
        let scale = (2.0_f32).powi(spec.bits_per_sample as i32 - 1);
        let mut samples = reader.samples::<i32>();
        for _ in 0..count {
            let mut frame = [0.0; 2];
            for ch in 0..channels { let s = samples.next().transpose().map_err(|e| e.to_string())?.unwrap_or(0) as f32 / scale; if ch < 2 { frame[ch] = s; } }
            if channels == 1 { frame[1] = frame[0]; } result.push(frame);
        }
    }
    Ok(result)
}

struct HighPass { x1: f32, x2: f32, y1: f32, y2: f32 }
impl HighPass {
    fn new() -> Self { Self { x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 } }
    fn process(&mut self, x: f32) -> f32 {
        let k = (std::f32::consts::PI * 80.0 / 48_000.0).tan();
        let n = 1.0 / (1.0 + std::f32::consts::SQRT_2 * k + k*k);
        let y = n*x - 2.0*n*self.x1 + n*self.x2 - 2.0*(k*k-1.0)*n*self.y1 - (1.0-std::f32::consts::SQRT_2*k+k*k)*n*self.y2;
        self.x2=self.x1; self.x1=x; self.y2=self.y1; self.y1=y; y
    }
}

struct VocalCleanup {
    mode: String, hp: [HighPass; 2], rms: f32, gate: f32,
    denoise: Option<[Box<nnnoiseless::DenoiseState<'static>>; 2]>,
}
impl VocalCleanup {
    fn new(mode: &str) -> Self { Self { mode: mode.into(), hp: [HighPass::new(), HighPass::new()], rms: 0.0, gate: 1.0, denoise: if mode == "ai_denoise" { Some([nnnoiseless::DenoiseState::new(), nnnoiseless::DenoiseState::new()]) } else { None } } }
    fn process(&mut self, block: &mut [[f32; 2]; 480]) {
        if self.mode == "off" { return; }
        for frame in block.iter_mut() {
            for (ch, sample) in frame.iter_mut().enumerate() { *sample = self.hp[ch].process(*sample); }
            if self.mode == "broadcast" {
                let power = (frame[0]*frame[0] + frame[1]*frame[1])*0.5;
                self.rms += (power - self.rms) * (1.0 - (-1.0_f32 / (0.015 * 48_000.0)).exp());
                let target = if self.rms.sqrt() < 10.0_f32.powf(-46.0/20.0) { 0.15 } else { 1.0 };
                let tau = if target > self.gate { 0.015 } else { 0.080 };
                self.gate += (target - self.gate) * (1.0 - (-1.0_f32 / (tau * 48_000.0)).exp());
                frame[0] *= self.gate; frame[1] *= self.gate;
            }
        }
        if self.mode == "ai_denoise" {
            for ch in 0..2 {
                let mut input = [0.0; 480]; let mut output = [0.0; 480];
                for i in 0..480 { input[i] = block[i][ch] * 32768.0; }
                self.denoise.as_mut().unwrap()[ch].process_frame(&mut output, &input);
                for i in 0..480 { block[i][ch] = output[i] / 32768.0; }
            }
        }
    }
}

/// Render the first twelve audible seconds through the export cleanup pipeline.
pub fn preview_vocal_cleanup(clip_path: &str, mode: &str, trim_start_sec: f64, trim_end_sec: f64, source_duration_sec: f64, speed: f64, out_path: &Path) -> Result<String, String> {
    if !matches!(mode, "broadcast" | "ai_denoise") || !speed.is_finite() || !(0.5..=2.0).contains(&speed) || !trim_start_sec.is_finite() || !trim_end_sec.is_finite() || !source_duration_sec.is_finite() || trim_start_sec < 0.0 || trim_end_sec < 0.0 || source_duration_sec <= trim_start_sec + trim_end_sec {
        return Err("invalid preview parameters".into());
    }
    let end = (source_duration_sec - trim_end_sec).min(trim_start_sec + 12.0 * speed);
    let clip = TimelineClip { id: String::new(), track_id: String::new(), line_id: None, label: String::new(), display_text: String::new(), file_path: clip_path.into(), start_sec: 0.0, source_duration_sec: end, trim_start_sec, trim_end_sec: 0.0, gain: 1.0, speed, fade_in_sec: 0.0, fade_out_sec: 0.0, peaks: vec![] };
    let temp = ExportTemps::new()?;
    let (path, _) = prepare_clip(&clip, speed, mode, &temp.0, 0)?;
    // Copy to a unique sibling before replacing to support atomic replacement across volumes.
    let staged = out_path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    std::fs::copy(path, &staged).map_err(|e| e.to_string())?;
    if let Err(e) = crate::storage::replace_file(&staged, out_path) { let _ = std::fs::remove_file(staged); return Err(e.to_string()); }
    Ok(out_path.to_string_lossy().into_owned())
}

fn prepare_clip(clip: &TimelineClip, speed: f64, cleanup: &str, dir: &Path, idx: usize) -> Result<(std::path::PathBuf, usize), String> {
    let source = Path::new(&clip.file_path);
    let direct = source.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("wav")).unwrap_or(false)
        && (speed - 1.0).abs() <= 0.01 && hound::WavReader::open(source).is_ok();
    let mut start = clip.trim_start_sec.max(0.0);
    let duration = ((clip.source_duration_sec - start - clip.trim_end_sec.max(0.0)).max(0.0) / if direct { 1.0 } else { speed }).max(0.0);
    let decoded = dir.join(format!("decode-{idx}.wav"));
    let input = if direct { source } else {
        let filter = format!("atrim=start={start}:end={},asetpts=PTS-STARTPTS,atempo={speed}", (clip.source_duration_sec - clip.trim_end_sec.max(0.0)).max(start));
        let out = hidden_command(ffmpeg_bin()).args(["-y", "-i"]).arg(source).args(["-af", &filter, "-ar", "48000", "-ac", "2", "-c:a", "pcm_s16le"]).arg(&decoded).output().map_err(|e| e.to_string())?;
        if !out.status.success() { return Err(format!("ffmpeg decode failed: {}", String::from_utf8_lossy(&out.stderr))); }
        start = 0.0; &decoded
    };
    let mut reader = hound::WavReader::open(input).map_err(|e| e.to_string())?;
    let spec = reader.spec(); let ratio = spec.sample_rate as f64 / MIX_RATE as f64;
    let frames = (duration * MIX_RATE as f64).round() as usize;
    let path = dir.join(format!("clip-{idx}.wav"));
    let mut writer = hound::WavWriter::create(&path, hound::WavSpec { channels: 2, sample_rate: 48_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).map_err(|e| e.to_string())?;
    let mut processor = VocalCleanup::new(cleanup);
    let blocks = (frames + 479) / 480;
    // RNNoise has one frame of algorithmic delay: discard its first output and flush once.
    let extra = usize::from(cleanup == "ai_denoise");
    let mut written = 0;
    for b in 0..blocks + extra {
        let mut block = [[0.0_f32; 2]; 480];
        if b < blocks {
            let first = start * spec.sample_rate as f64 + (b * 480) as f64 * ratio;
            let base = first.floor() as u32;
            let count = ((479.0 * ratio + first.fract()).ceil() as usize) + 2;
            let available = reader.duration();
            let src = read_pcm_block(&mut reader, base.min(available), count)?;
            for (i, frame) in block.iter_mut().enumerate() {
                if b*480+i >= frames { break; }
                let pos = first.fract() + i as f64 * ratio; let n = pos.floor() as usize; let f = pos.fract() as f32;
                for ch in 0..2 { frame[ch] = src[n][ch] * (1.0-f) + src[n+1][ch]*f; }
            }
        }
        processor.process(&mut block);
        if extra == 1 && b == 0 { continue; }
        for frame in block.iter().take(frames.saturating_sub(written).min(480)) {
            for s in frame { writer.write_sample((s.clamp(-1.0,1.0)*32767.0).round() as i16).map_err(|e| e.to_string())?; }
            written += 1;
        }
    }
    writer.finalize().map_err(|e| e.to_string())?;
    if !direct { let _ = std::fs::remove_file(decoded); }
    Ok((path, frames))
}

fn stream_mix(clips: &[(&TimelineClip, f64, f64, bool)], path: &Path, mode: &str, dir: &Path) -> Result<f64, String> {
    let mode = if mode.trim().is_empty() { "off" } else { mode.trim() };
    if !matches!(mode, "off" | "broadcast" | "ai_denoise") { return Err("invalid voice_enhance".into()); }
    let mut prepared = Vec::new(); let mut end = 0usize;
    for (idx, (clip, gain, speed, speaker)) in clips.iter().enumerate() {
        if !Path::new(&clip.file_path).exists() { continue; }
        let (path, frames) = prepare_clip(clip, *speed, if *speaker { mode } else { "off" }, dir, idx)?;
        let start = (clip.start_sec.max(0.0)*MIX_RATE as f64).round() as usize;
        end = end.max(start.saturating_add(frames)); prepared.push((clip, *gain, path, start, frames));
    }
    if prepared.is_empty() { return Err("找不到任何音訊檔案，請先生成音訊".into()); }
    let mut writer = hound::WavWriter::create(path, hound::WavSpec { channels: 2, sample_rate: 48_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).map_err(|e| e.to_string())?;
    for chunk in (0..end).step_by(MIX_WINDOW) {
        let len = (end-chunk).min(MIX_WINDOW); let mut mix = vec![[0.0_f32;2]; len];
        for (clip, gain, file, start, frames) in &prepared {
            let from = chunk.max(*start); let to = (chunk+len).min(start+frames);
            if from >= to { continue; }
            let mut reader = hound::WavReader::open(file).map_err(|e| e.to_string())?;
            reader.seek((from-start) as u32).map_err(|e| e.to_string())?;
            let mut samples = reader.samples::<i16>();
            for pos in from..to {
                let t = (pos-start) as f64 / MIX_RATE as f64; let dur = *frames as f64 / MIX_RATE as f64;
                let fade_in = if clip.fade_in_sec > 0.0 { (t/clip.fade_in_sec).clamp(0.0,1.0) } else { 1.0 };
                let fade_out = if clip.fade_out_sec > 0.0 { ((dur-t)/clip.fade_out_sec).clamp(0.0,1.0) } else { 1.0 };
                for ch in 0..2 { let s = samples.next().transpose().map_err(|e| e.to_string())?.unwrap_or(0) as f32 / 32768.0; mix[pos-chunk][ch] += s * (gain.max(0.0)*fade_in*fade_out) as f32; }
            }
        }
        for frame in mix { for s in frame { let a=s.abs(); let v=if a>0.92 { s.signum()*(0.92+0.08*((a-0.92)/0.08).tanh()) } else { s }; writer.write_sample((v.clamp(-1.0,1.0)*32767.0).round() as i16).map_err(|e| e.to_string())?; } }
    }
    writer.finalize().map_err(|e| e.to_string())?; Ok(end as f64/MIX_RATE as f64)
}

fn mix_clips_with_ffmpeg(
    clips: &[(&TimelineClip, f64, f64, bool)],
    output_path: &str, format: &str, normalize_lufs: bool,
    meta: &ExportMediaMeta<'_>, mode: &str,
) -> Result<f64, String> {
    let temps = ExportTemps::new()?;
    let mix_path = temps.0.join("mix.wav");
    let max_end = stream_mix(clips, &mix_path, mode, &temps.0)?;
    let mut args = vec!["-y".to_string(), "-i".to_string(), mix_path.to_string_lossy().to_string()];
    let supports_cover = matches!(format, "mp3" | "m4a");
    let cover_input_idx: Option<usize> = if supports_cover {
        meta.cover_image_path
            .map(str::trim)
            .filter(|p| !p.is_empty() && Path::new(p).exists())
            .map(|cover_path| {
                let idx = 1;
                args.push("-i".to_string());
                args.push(cover_path.to_string());
                idx
            })
    } else {
        None
    };

    if normalize_lufs { args.extend(["-af".into(), "loudnorm=I=-16:TP=-1.5:LRA=11".into()]); }
    args.extend(["-map".into(), "0:a:0".into()]);
    if let Some(cidx) = cover_input_idx {
        args.push("-map".to_string());
        args.push(format!("{cidx}:v:0"));
        args.push("-c:v".to_string());
        args.push("copy".to_string());
        args.push("-disposition:v:0".to_string());
        args.push("attached_pic".to_string());
        args.push("-metadata:s:v".to_string());
        args.push("title=Album cover".to_string());
        args.push("-metadata:s:v".to_string());
        args.push("comment=Cover (front)".to_string());
    }
    args.push("-ar".to_string());
    args.push("48000".to_string());
    if format == "mp3" {
        args.push("-c:a".to_string());
        args.push("libmp3lame".to_string());
        args.push("-b:a".to_string());
        args.push("192k".to_string());
        args.push("-id3v2_version".to_string());
        args.push("3".to_string());
    } else if format == "m4a" {
        args.push("-c:a".to_string());
        args.push("aac".to_string());
        args.push("-b:a".to_string());
        args.push("192k".to_string());
        args.push("-movflags".to_string());
        args.push("+faststart".to_string());
    } else {
        args.push("-c:a".to_string());
        args.push("pcm_s16le".to_string());
    }
    for (k, v) in [
        ("title", meta.title),
        ("artist", meta.artist),
        ("album", meta.album),
        ("album_artist", meta.album_artist),
        ("genre", meta.genre),
        ("date", meta.year),
        ("track", meta.track),
        ("comment", meta.comment),
    ] {
        if let Some(val) = v.map(str::trim).filter(|s| !s.is_empty()) {
            args.push("-metadata".to_string());
            args.push(format!("{k}={val}"));
        }
    }
    args.push(output_path.to_string());

    let out = hidden_command(ffmpeg_bin())
        .args(&args)
        .output()
        .map_err(|e| format!("ffmpeg mix launch failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffmpeg mix failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(max_end)
}

pub fn export_project(project: &Project, req: &ExportRequest) -> Result<ExportResult, String> {
    let any_solo = project.tracks.iter().any(|t| t.solo);
    let track_map: HashMap<&str, &crate::models::Track> =
        project.tracks.iter().map(|t| (t.id.as_str(), t)).collect();

    let mut active_clips: Vec<(&TimelineClip, f64, f64, bool)> = Vec::new();
    for clip in &project.clips {
        if let Some(track) = track_map.get(clip.track_id.as_str()) {
            if track.muted || (any_solo && !track.solo) {
                continue;
            }
            active_clips.push((clip, clip.gain * track.volume, (clip.speed * track.speed).clamp(0.5, 2.0), track.kind == "speaker"));
        }
    }

    let media_meta = ExportMediaMeta {
        cover_image_path: req.cover_image_path.as_deref().or(project.cover_image_path.as_deref()),
        title: req.meta_title.as_deref().or(project.meta_title.as_deref()).or(Some(project.name.as_str())),
        artist: req.meta_artist.as_deref().or(project.meta_artist.as_deref()),
        album: req.meta_album.as_deref().or(project.meta_album.as_deref()),
        album_artist: req.meta_album_artist.as_deref().or(project.meta_album_artist.as_deref()),
        genre: req.meta_genre.as_deref().or(project.meta_genre.as_deref()),
        year: req.meta_year.as_deref().or(project.meta_year.as_deref()),
        track: req.meta_track.as_deref().or(project.meta_track.as_deref()),
        comment: req.meta_comment.as_deref().or(project.meta_comment.as_deref()),
    };
    let total_dur = mix_clips_with_ffmpeg(
        &active_clips,
        &req.output_path,
        &req.format,
        req.normalize_lufs,
        &media_meta,
        &req.voice_enhance,
    )?;

    let srt_path = if req.export_srt {
        let p = Path::new(&req.output_path).with_extension("srt");
        let ps = p.to_string_lossy().to_string();
        export_srt_file(project, &ps, req.srt_max_chars, req.srt_strip_trailing_punct)?;
        Some(ps)
    } else {
        None
    };

    let mut stem_paths = Vec::new();
    if req.export_stems {
        let base = Path::new(&req.output_path);
        let parent = base.parent().unwrap_or_else(|| Path::new("."));
        let stem_prefix = base
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("heliovox");
        for track in &project.tracks {
            if track.muted || (any_solo && !track.solo) {
                continue;
            }
            let t_clips: Vec<(&TimelineClip, f64, f64, bool)> = project
                .clips
                .iter()
                .filter(|c| c.track_id == track.id)
                .map(|c| (c, c.gain * track.volume, (c.speed * track.speed).clamp(0.5, 2.0), track.kind == "speaker"))
                .collect();
            if t_clips.is_empty() {
                continue;
            }
            let safe_name: String = track
                .name
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let sp = parent.join(format!("{stem_prefix}_stem_{safe_name}.{}", req.format));
            let sps = sp.to_string_lossy().to_string();
            let _ = mix_clips_with_ffmpeg(&t_clips, &sps, &req.format, req.normalize_lufs, &media_meta, &req.voice_enhance)?;
            stem_paths.push(sps);
        }
    }

    Ok(ExportResult {
        audio_path: req.output_path.clone(),
        srt_path,
        stem_paths,
        total_duration_sec: total_dur,
    })
}

#[cfg(test)]
mod srt_tests {
    use super::*;

    #[test]
    fn smart_srt_splits_long_cjk_sentence_and_strips_punct() {
        let txt = "心理學家的研究發現，收藏行為能給悲傷的人帶來安慰。當人們感到失去或傷痛時，就會寄情於收藏。";
        let segs = split_subtitle_segments(txt, 14, true);
        assert!(segs.len() >= 3);
        for s in &segs {
            assert!(!s.ends_with('，') && !s.ends_with('。'));
            assert!(visual_char_width(s) <= 17.5);
        }
        let unsplit = split_subtitle_segments(txt, 0, false);
        assert_eq!(unsplit.len(), 1);
        assert_eq!(unsplit[0], txt);
    }

    #[test]
    fn wav_valley_alignment_snaps_cut_to_actual_silence_gap() {
        // Build a 2.0s mono 24kHz WAV with loud speech [0.0..0.7s], silence [0.7..0.9s], loud speech [0.9..2.0s]
        let wav_path = std::env::temp_dir().join(format!("hvox_srt_valley_{}.wav", uuid::Uuid::new_v4()));
        {
            let mut w = hound::WavWriter::create(
                &wav_path,
                hound::WavSpec {
                    channels: 1,
                    sample_rate: 24_000,
                    bits_per_sample: 16,
                    sample_format: hound::SampleFormat::Int,
                },
            )
            .unwrap();
            for i in 0..48_000 {
                let t = i as f64 / 24_000.0;
                let sample = if t >= 0.70 && t <= 0.90 {
                    0i16
                } else {
                    ((t * 440.0 * std::f64::consts::TAU).sin() * 12000.0) as i16
                };
                w.write_sample(sample).unwrap();
            }
            w.finalize().unwrap();
        }
        // Proportional estimate for equal-length segments would be 1.0s, but true pause is at 0.80s
        let segs = vec!["第一段人聲內容".to_string(), "第二段人聲內容".to_string()];
        let spans = align_segment_boundaries(&segs, 0.0, 2.0, &wav_path.to_string_lossy(), 0.0, 0.0, 1.0);
        assert_eq!(spans.len(), 2);
        let cut = spans[0].1;
        assert!(cut >= 0.68 && cut <= 0.92, "expected cut near 0.80s silence gap, got {cut}");
        let _ = std::fs::remove_file(wav_path);
    }
}

#[cfg(test)]
mod streaming_mixer_tests {
    use super::*;
    fn fixture(dir: &Path) -> TimelineClip {
        let path = dir.join("voice.wav");
        let mut writer = hound::WavWriter::create(&path, hound::WavSpec { channels: 1, sample_rate: 48_000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).unwrap();
        for i in 0..4_800 { let s = (0.22 * (i as f32 * 0.0576).sin() + 0.008 * (i as f32 * 1.7).sin()) * 32767.0; writer.write_sample(s as i16).unwrap(); }
        writer.finalize().unwrap();
        TimelineClip { id: "clip".into(), track_id: "track".into(), line_id: None, label: String::new(), display_text: String::new(), file_path: path.to_string_lossy().into_owned(), start_sec: 0.0, source_duration_sec: 0.1, trim_start_sec: 0.0, trim_end_sec: 0.0, gain: 1.0, speed: 1.0, fade_in_sec: 0.0, fade_out_sec: 0.0, peaks: vec![] }
    }
    #[test]
    fn preview_vocal_cleanup_produces_stereo_wav() {
        let temp = ExportTemps::new().unwrap(); let clip = fixture(&temp.0);
        for mode in ["broadcast", "ai_denoise"] {
            let output = temp.0.join(format!("{mode}.wav"));
            preview_vocal_cleanup(&clip.file_path, mode, 0.02, 0.01, 0.1, 1.0, &output).unwrap();
            let wav = hound::WavReader::open(output).unwrap();
            assert_eq!(wav.spec().channels, 2); assert_eq!(wav.spec().sample_rate, 48_000); assert_eq!(wav.duration(), 3360);
        }
    }
    #[test]
    fn streaming_mixer_handles_many_clips_and_produces_valid_wav() {
        let temp = ExportTemps::new().unwrap(); let mut clips = Vec::new();
        let base = fixture(&temp.0);
        for i in 0..55 { let mut clip = base.clone(); clip.start_sec = i as f64 * 0.2; clips.push(clip); }
        let inputs: Vec<_> = clips.iter().map(|c| (c, 1.0, 1.0, true)).collect();
        let output = temp.0.join("mixed.wav");
        assert!((stream_mix(&inputs, &output, "off", &temp.0).unwrap() - 10.9).abs() < 0.001);
        let mut wav = hound::WavReader::open(output).unwrap();
        assert_eq!(wav.spec().sample_rate, 48_000); assert_eq!(wav.spec().channels, 2);
        assert_eq!(wav.duration(), 523_200); assert!(wav.samples::<i16>().any(|x| x.unwrap() != 0));
    }
    #[test]
    fn vocal_cleanup_broadcast_and_ai_denoise_preserve_length_and_remain_finite() {
        let temp = ExportTemps::new().unwrap(); let clip = fixture(&temp.0);
        for (i, mode) in ["broadcast", "ai_denoise"].iter().enumerate() {
            let mut processor = VocalCleanup::new(mode);
            let mut output = Vec::new();
            for block in 0..11 {
                let mut samples = [[0.0; 2]; 480];
                if block < 10 { for (j, frame) in samples.iter_mut().enumerate() {
                    let x = (block * 480 + j) as f32;
                    *frame = [0.22 * (x * 0.0576).sin() + 0.008 * (x * 1.7).sin(); 2];
                } }
                processor.process(&mut samples);
                if *mode != "ai_denoise" || block > 0 { output.extend_from_slice(&samples); }
            }
            output.truncate(4_800);
            assert_eq!(output.len(), 4_800);
            assert!(output.iter().flatten().all(|s| s.is_finite()));
            assert!(output.iter().flatten().any(|s| s.abs() > 0.0001));
            let (path, frames) = prepare_clip(&clip, 1.0, mode, &temp.0, i).unwrap();
            let mut reader = hound::WavReader::open(path).unwrap(); assert_eq!(frames, 4_800); assert_eq!(reader.duration(), frames as u32);
            let samples: Vec<f32> = reader.samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect();
            assert!(samples.iter().all(|s| s.is_finite())); assert!(samples.iter().any(|s| s.abs() > 0.0001));
        }
    }
}
