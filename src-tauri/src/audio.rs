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
