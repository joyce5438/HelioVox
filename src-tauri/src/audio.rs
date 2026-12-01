use crate::models::{ExportRequest, ExportResult, Project, TimelineClip};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

pub fn ffmpeg_bin() -> &'static str {
    if Path::new("/opt/homebrew/bin/ffmpeg").exists() {
        "/opt/homebrew/bin/ffmpeg"
    } else if Path::new("/usr/local/bin/ffmpeg").exists() {
        "/usr/local/bin/ffmpeg"
    } else {
        "ffmpeg"
    }
}

pub fn convert_to_24k_mono_wav(input: &str, output: &str) -> Result<(), String> {
    let status = Command::new(ffmpeg_bin())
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

pub fn export_srt_file(project: &Project, srt_path: &str) -> Result<(), String> {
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

    let mut out = String::new();
    for (idx, clip) in voice_clips.iter().enumerate() {
        let track_spd = track_map
            .get(clip.track_id.as_str())
            .map(|(_, _, _, spd)| *spd)
            .unwrap_or(1.0);
        let eff_speed = (clip.speed * track_spd).clamp(0.5, 2.0);
        let raw_dur = (clip.source_duration_sec - clip.trim_start_sec - clip.trim_end_sec).max(0.05);
        let dur = (raw_dur / eff_speed).max(0.05);
        let start = clip.start_sec.max(0.0);
        let end = start + dur;
        let speaker = track_map
            .get(clip.track_id.as_str())
            .map(|(n, _, _, _)| *n)
            .unwrap_or("");
        let line_text = if speaker.is_empty() {
            clip.display_text.trim().to_string()
        } else {
            format!("{speaker}：{}", clip.display_text.trim())
        };
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_srt_time(start),
            format_srt_time(end),
            line_text
        ));
    }
    std::fs::write(srt_path, out).map_err(|e| format!("write srt failed: {e}"))
}

fn mix_clips_with_ffmpeg(
    clips: &[(&TimelineClip, f64, f64)],
    output_path: &str,
    format: &str,
    normalize_lufs: bool,
) -> Result<f64, String> {
    if clips.is_empty() {
        return Err("沒有可匯出的有效音訊片段".to_string());
    }

    let mut args: Vec<String> = vec!["-y".to_string()];
    let mut filter_parts: Vec<String> = Vec::new();
    let mut mix_inputs: Vec<String> = Vec::new();
    let mut max_end = 0.0_f64;

    for (idx, (clip, effective_vol, effective_speed)) in clips.iter().enumerate() {
        if !Path::new(&clip.file_path).exists() {
            continue;
        }
        let spd = effective_speed.clamp(0.5, 2.0);
        let raw_dur = (clip.source_duration_sec - clip.trim_start_sec - clip.trim_end_sec).max(0.05);
        let dur = (raw_dur / spd).max(0.05);
        let end_t = clip.start_sec + dur;
        if end_t > max_end {
            max_end = end_t;
        }
        args.push("-i".to_string());
        args.push(clip.file_path.clone());

        let delay_ms = (clip.start_sec.max(0.0) * 1000.0).round() as u64;
        let mut chain = format!(
            "[{idx}:a]atrim=start={:.4}:end={:.4},asetpts=PTS-STARTPTS",
            clip.trim_start_sec.max(0.0),
            (clip.source_duration_sec - clip.trim_end_sec).max(clip.trim_start_sec + 0.05)
        );
        if (spd - 1.0).abs() > 0.005 {
            chain.push_str(&format!(",atempo={spd:.4}"));
        }
        if clip.fade_in_sec > 0.005 {
            chain.push_str(&format!(",afade=t=in:st=0:d={:.3}", clip.fade_in_sec));
        }
        if clip.fade_out_sec > 0.005 && dur > clip.fade_out_sec {
            chain.push_str(&format!(
                ",afade=t=out:st={:.3}:d={:.3}",
                (dur - clip.fade_out_sec).max(0.0),
                clip.fade_out_sec
            ));
        }
        chain.push_str(&format!(
            ",volume={:.4},adelay={delay_ms}|{delay_ms}[a{idx}]",
            effective_vol.max(0.0)
        ));
        filter_parts.push(chain);
        mix_inputs.push(format!("[a{idx}]"));
    }

    if mix_inputs.is_empty() {
        return Err("找不到任何音訊檔案，請先生成音訊".to_string());
    }

    let mix_count = mix_inputs.len();
    let mut mix_expr = format!(
        "{}amix=inputs={mix_count}:duration=longest:dropout_transition=0:normalize=0",
        mix_inputs.join("")
    );
    if normalize_lufs {
        mix_expr.push_str(",loudnorm=I=-16:TP=-1.5:LRA=11");
    }
    mix_expr.push_str("[outa]");
    filter_parts.push(mix_expr);

    args.push("-filter_complex".to_string());
    args.push(filter_parts.join(";"));
    args.push("-map".to_string());
    args.push("[outa]".to_string());
    args.push("-ar".to_string());
    args.push("48000".to_string());
    if format == "mp3" {
        args.push("-c:a".to_string());
        args.push("libmp3lame".to_string());
        args.push("-b:a".to_string());
        args.push("192k".to_string());
    } else {
        args.push("-c:a".to_string());
        args.push("pcm_s16le".to_string());
    }
    args.push(output_path.to_string());

    let out = Command::new(ffmpeg_bin())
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

    let mut active_clips: Vec<(&TimelineClip, f64, f64)> = Vec::new();
    for clip in &project.clips {
        if let Some(track) = track_map.get(clip.track_id.as_str()) {
            if track.muted || (any_solo && !track.solo) {
                continue;
            }
            active_clips.push((clip, clip.gain * track.volume, (clip.speed * track.speed).clamp(0.5, 2.0)));
        }
    }

    let total_dur =
        mix_clips_with_ffmpeg(&active_clips, &req.output_path, &req.format, req.normalize_lufs)?;

    let srt_path = if req.export_srt {
        let p = Path::new(&req.output_path).with_extension("srt");
        let ps = p.to_string_lossy().to_string();
        export_srt_file(project, &ps)?;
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
            let t_clips: Vec<(&TimelineClip, f64, f64)> = project
                .clips
                .iter()
                .filter(|c| c.track_id == track.id)
                .map(|c| (c, c.gain * track.volume, (c.speed * track.speed).clamp(0.5, 2.0)))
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
            let _ = mix_clips_with_ffmpeg(&t_clips, &sps, &req.format, req.normalize_lufs)?;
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
