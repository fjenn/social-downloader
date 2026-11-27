//! Fix-ups that run on a finished download with the bundled ffmpeg:
//! audio-only results of a video download become `.m4a`, and on macOS VP9/AV1
//! video in MP4 is turned into HEVC so QuickTime and Finder can play it.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;

/// Constant-quality level for `hevc_videotoolbox` (1-100). 65 keeps the
/// re-encode visually lossless for web sources at a sane file size.
const HEVC_QUALITY: &str = "65";
const AAC_BITRATE: &str = "256k";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conversion {
  /// A "video" download that only has audio: save it as m4a.
  AudioOnly { copy_audio: bool },
  /// VP9/AV1 video QuickTime can't decode: re-encode to HEVC.
  AppleHevc {
    video_index: usize,
    ten_bit: bool,
    copy_audio: bool,
  },
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct MediaProbe {
  /// Position of the main video stream among the file's video streams
  /// (cover art excluded), with its codec and pixel format.
  pub video: Option<(usize, String, String)>,
  pub audio_codec: Option<String>,
  pub duration_secs: Option<f64>,
}

#[derive(Deserialize)]
struct ProbeJson {
  #[serde(default)]
  streams: Vec<ProbeStream>,
  format: Option<ProbeFormat>,
}

#[derive(Deserialize)]
struct ProbeStream {
  codec_type: Option<String>,
  codec_name: Option<String>,
  pix_fmt: Option<String>,
  disposition: Option<ProbeDisposition>,
}

#[derive(Deserialize)]
struct ProbeDisposition {
  #[serde(default)]
  attached_pic: u8,
}

#[derive(Deserialize)]
struct ProbeFormat {
  duration: Option<String>,
}

pub fn parse_probe(json: &str) -> Option<MediaProbe> {
  let parsed: ProbeJson = serde_json::from_str(json).ok()?;
  let mut probe = MediaProbe {
    duration_secs: parsed
      .format
      .and_then(|format| format.duration)
      .and_then(|value| value.parse().ok()),
    ..MediaProbe::default()
  };
  let mut video_position = 0;
  for stream in parsed.streams {
    let codec = stream.codec_name.unwrap_or_default();
    match stream.codec_type.as_deref() {
      Some("video") => {
        let cover = stream.disposition.is_some_and(|d| d.attached_pic == 1);
        if !cover && probe.video.is_none() {
          probe.video = Some((video_position, codec, stream.pix_fmt.unwrap_or_default()));
        }
        video_position += 1;
      }
      Some("audio") if probe.audio_codec.is_none() => probe.audio_codec = Some(codec),
      _ => {}
    }
  }
  Some(probe)
}

fn extension(path: &Path) -> String {
  path
    .extension()
    .and_then(|ext| ext.to_str())
    .unwrap_or_default()
    .to_ascii_lowercase()
}

pub fn plan(path: &Path, probe: &MediaProbe, apple_playback: bool) -> Option<Conversion> {
  let ext = extension(path);
  let audio = probe.audio_codec.as_deref();
  match &probe.video {
    None => {
      let video_container = matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "mov");
      (video_container && audio.is_some()).then_some(Conversion::AudioOnly {
        copy_audio: matches!(audio, Some("aac" | "alac")),
      })
    }
    Some((index, codec, pix_fmt)) => {
      let needs_hevc = apple_playback
        && matches!(ext.as_str(), "mp4" | "m4v" | "mov")
        && matches!(codec.as_str(), "vp9" | "av1");
      needs_hevc.then(|| Conversion::AppleHevc {
        video_index: *index,
        ten_bit: pix_fmt.contains("10"),
        copy_audio: audio
          .is_none_or(|codec| matches!(codec, "aac" | "mp3" | "alac" | "ac3" | "eac3" | "flac")),
      })
    }
  }
}

/// Where the converted file ends up. HEVC keeps the original name.
pub fn final_path(input: &Path, conversion: &Conversion) -> PathBuf {
  match conversion {
    Conversion::AudioOnly { .. } => input.with_extension("m4a"),
    Conversion::AppleHevc { .. } => input.to_path_buf(),
  }
}

fn temp_path(target: &Path) -> PathBuf {
  let name = target
    .file_name()
    .and_then(|name| name.to_str())
    .unwrap_or("output");
  let ext = extension(target);
  target.with_file_name(format!("{name}.converting.{ext}"))
}

pub fn ffmpeg_args(conversion: &Conversion, input: &Path, output: &Path) -> Vec<String> {
  let mut args: Vec<String> = ["-hide_banner", "-nostdin", "-y", "-loglevel", "error"]
    .map(String::from)
    .into();
  args.extend(["-nostats", "-progress", "pipe:1"].map(String::from));
  match conversion {
    Conversion::AudioOnly { copy_audio } => {
      args.extend(["-i".into(), input.display().to_string()]);
      args.extend(["-map", "0:a", "-map", "0:v?", "-c:v", "copy"].map(String::from));
      args.extend(["-disposition:v", "attached_pic"].map(String::from));
      push_audio_codec(&mut args, *copy_audio);
    }
    Conversion::AppleHevc {
      video_index,
      ten_bit,
      copy_audio,
    } => {
      args.extend(["-hwaccel", "videotoolbox", "-i"].map(String::from));
      args.push(input.display().to_string());
      args.extend(["-map", "0:v", "-map", "0:a?", "-map", "0:s?", "-c", "copy"].map(String::from));
      args.extend([
        format!("-c:v:{video_index}"),
        "hevc_videotoolbox".into(),
        format!("-q:v:{video_index}"),
        HEVC_QUALITY.into(),
        format!("-tag:v:{video_index}"),
        "hvc1".into(),
      ]);
      if *ten_bit {
        args.extend([
          format!("-profile:v:{video_index}"),
          "main10".into(),
          format!("-pix_fmt:v:{video_index}"),
          "p010le".into(),
        ]);
      }
      push_audio_codec(&mut args, *copy_audio);
    }
  }
  args.extend(["-map_metadata", "0", "-movflags", "+faststart"].map(String::from));
  args.push(output.display().to_string());
  args
}

fn push_audio_codec(args: &mut Vec<String>, copy: bool) {
  if !copy {
    args.extend(["-c:a", "aac", "-b:a", AAC_BITRATE].map(String::from));
  }
}

/// `out_time_us=12345678` from `-progress` output, as a 0-100 percentage.
pub fn parse_progress_percent(line: &str, duration_secs: f64) -> Option<f64> {
  let micros: f64 = line.trim().strip_prefix("out_time_us=")?.parse().ok()?;
  (duration_secs > 0.0 && micros >= 0.0)
    .then(|| (micros / 1_000_000.0 / duration_secs * 100.0).clamp(0.0, 100.0))
}

fn tool(bin_dir: &Path, name: &str) -> Option<PathBuf> {
  let file = if cfg!(windows) {
    format!("{name}.exe")
  } else {
    name.to_string()
  };
  let path = bin_dir.join(file);
  path.is_file().then_some(path)
}

fn command(program: &Path) -> Command {
  let mut command = Command::new(program);
  command.kill_on_drop(true).stdin(Stdio::null());
  #[cfg(windows)]
  command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
  command
}

pub async fn probe(bin_dir: &Path, path: &Path) -> Option<MediaProbe> {
  let ffprobe = tool(bin_dir, "ffprobe")?;
  let output = command(&ffprobe)
    .args(["-v", "error", "-print_format", "json", "-show_streams"])
    .args(["-show_format"])
    .arg(path)
    .output()
    .await
    .ok()?;
  if !output.status.success() {
    return None;
  }
  parse_probe(&String::from_utf8_lossy(&output.stdout))
}

pub enum Outcome {
  /// The file now lives at this path.
  Converted(PathBuf),
  /// ffmpeg failed; the original file was kept.
  Failed(String),
  Cancelled,
}

/// Runs one conversion, replacing `input` with the result only on success.
/// `on_progress` gets 0-100 percentages.
pub async fn convert(
  bin_dir: &Path,
  input: &Path,
  conversion: &Conversion,
  duration_secs: Option<f64>,
  cancel_rx: &mut watch::Receiver<bool>,
  mut on_progress: impl FnMut(f64),
) -> Outcome {
  let Some(ffmpeg) = tool(bin_dir, "ffmpeg") else {
    return Outcome::Failed("ffmpeg not found".into());
  };
  let target = final_path(input, conversion);
  let temp = temp_path(&target);
  let mut child = match command(&ffmpeg)
    .args(ffmpeg_args(conversion, input, &temp))
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
  {
    Ok(child) => child,
    Err(err) => return Outcome::Failed(err.to_string()),
  };

  let stderr = child.stderr.take();
  let stderr_task = tokio::spawn(async move {
    let mut text = String::new();
    if let Some(stderr) = stderr {
      let mut lines = BufReader::new(stderr).lines();
      while let Ok(Some(line)) = lines.next_line().await {
        text.push_str(&line);
        text.push('\n');
      }
    }
    text
  });
  let mut lines = child.stdout.take().map(|out| BufReader::new(out).lines());

  loop {
    tokio::select! {
      line = async {
        match lines.as_mut() {
          Some(lines) => lines.next_line().await.ok().flatten(),
          None => None,
        }
      } => {
        match line {
          Some(line) => {
            if let Some(percent) = duration_secs.and_then(|d| parse_progress_percent(&line, d)) {
              on_progress(percent);
            }
          }
          None => break,
        }
      }
      _ = cancel_rx.changed() => {
        if !*cancel_rx.borrow() {
          let _ = child.kill().await;
          let _ = tokio::fs::remove_file(&temp).await;
          return Outcome::Cancelled;
        }
      }
    }
  }

  let status = child.wait().await;
  let stderr = stderr_task.await.unwrap_or_default();
  match status {
    Ok(status) if status.success() => {}
    Ok(_) | Err(_) => {
      let _ = tokio::fs::remove_file(&temp).await;
      return Outcome::Failed(stderr.trim().to_string());
    }
  }
  if let Err(err) = tokio::fs::rename(&temp, &target).await {
    let _ = tokio::fs::remove_file(&temp).await;
    return Outcome::Failed(err.to_string());
  }
  if target != input {
    let _ = tokio::fs::remove_file(input).await;
  }
  Outcome::Converted(target)
}

pub enum FinishEvent {
  Converting,
  Progress(f64),
  Moved(PathBuf),
}

/// Applies whatever conversion a finished download needs. Returns false when
/// the download was cancelled meanwhile (the file is then removed).
pub async fn finish(
  bin_dir: &Path,
  path: &Path,
  apple_playback: bool,
  cancel_rx: &mut watch::Receiver<bool>,
  mut on_event: impl FnMut(FinishEvent),
) -> bool {
  let Some(probe) = probe(bin_dir, path).await else {
    return true;
  };
  let Some(conversion) = plan(path, &probe, apple_playback) else {
    return true;
  };
  tracing::info!("Converting {} ({conversion:?})", path.display());
  on_event(FinishEvent::Converting);
  let outcome = convert(
    bin_dir,
    path,
    &conversion,
    probe.duration_secs,
    cancel_rx,
    |percent| on_event(FinishEvent::Progress(percent)),
  )
  .await;
  match outcome {
    Outcome::Converted(target) => {
      if target != path {
        on_event(FinishEvent::Moved(target));
      }
      true
    }
    Outcome::Failed(err) => {
      tracing::warn!("Keeping {} as is; conversion failed: {err}", path.display());
      true
    }
    Outcome::Cancelled => {
      let _ = tokio::fs::remove_file(path).await;
      false
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const VP9_WITH_COVER: &str = r#"{
    "streams": [
      {"codec_type": "video", "codec_name": "mjpeg", "pix_fmt": "yuvj420p", "disposition": {"attached_pic": 1}},
      {"codec_type": "video", "codec_name": "vp9", "pix_fmt": "yuv420p10le", "disposition": {"attached_pic": 0}},
      {"codec_type": "audio", "codec_name": "aac"}
    ],
    "format": {"duration": "12.5"}
  }"#;

  const AUDIO_ONLY: &str = r#"{
    "streams": [
      {"codec_type": "audio", "codec_name": "opus"},
      {"codec_type": "video", "codec_name": "mjpeg", "disposition": {"attached_pic": 1}}
    ],
    "format": {"duration": "60"}
  }"#;

  #[test]
  fn probe_skips_cover_art() {
    let probe = parse_probe(VP9_WITH_COVER).unwrap();
    assert_eq!(probe.video, Some((1, "vp9".into(), "yuv420p10le".into())));
    assert_eq!(probe.audio_codec.as_deref(), Some("aac"));
    assert_eq!(probe.duration_secs, Some(12.5));
  }

  #[test]
  fn vp9_mp4_becomes_hevc_when_enabled() {
    let probe = parse_probe(VP9_WITH_COVER).unwrap();
    let conversion = plan(Path::new("/d/a.mp4"), &probe, true).unwrap();
    assert_eq!(
      conversion,
      Conversion::AppleHevc {
        video_index: 1,
        ten_bit: true,
        copy_audio: true
      }
    );
    assert_eq!(plan(Path::new("/d/a.mp4"), &probe, false), None);
    assert_eq!(plan(Path::new("/d/a.mkv"), &probe, true), None);

    let args = ffmpeg_args(&conversion, Path::new("/d/a.mp4"), Path::new("/d/t.mp4"));
    let joined = args.join(" ");
    assert!(joined.contains("-c:v:1 hevc_videotoolbox -q:v:1 65 -tag:v:1 hvc1"));
    assert!(joined.contains("-profile:v:1 main10"));
    assert!(!joined.contains("-c:a aac"));
  }

  #[test]
  fn h264_is_left_alone() {
    let probe = MediaProbe {
      video: Some((0, "h264".into(), "yuv420p".into())),
      audio_codec: Some("aac".into()),
      duration_secs: None,
    };
    assert_eq!(plan(Path::new("/d/a.mp4"), &probe, true), None);
  }

  #[test]
  fn audio_only_video_download_becomes_m4a() {
    let probe = parse_probe(AUDIO_ONLY).unwrap();
    let conversion = plan(Path::new("/d/song.mp4"), &probe, false).unwrap();
    assert_eq!(conversion, Conversion::AudioOnly { copy_audio: false });
    assert_eq!(
      final_path(Path::new("/d/song.mp4"), &conversion),
      PathBuf::from("/d/song.m4a")
    );
    let args = ffmpeg_args(&conversion, Path::new("/d/song.mp4"), Path::new("/d/t.m4a"));
    assert!(args.join(" ").contains("-c:a aac -b:a 256k"));
    // Real audio files are not touched.
    assert_eq!(plan(Path::new("/d/song.m4a"), &probe, true), None);
  }

  #[test]
  fn progress_percent_from_out_time() {
    assert_eq!(
      parse_progress_percent("out_time_us=5000000", 10.0),
      Some(50.0)
    );
    assert_eq!(parse_progress_percent("out_time_us=N/A", 10.0), None);
    assert_eq!(parse_progress_percent("speed=2x", 10.0), None);
  }
}
