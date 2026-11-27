//! Moves mkv downloads back into mp4 when every stream fits mp4.
//!
//! yt-dlp merges into the first container of `mp4/mkv` that its codec table
//! accepts. When a site doesn't report codecs (e.g. X's HLS streams) that
//! table can't prove mp4 works, so plain H.264 + AAC lands in mkv. After the
//! download we ask ffprobe what's really inside and stream-copy into mp4 when
//! it's safe. VP9/Opus stay in mkv, matching yt-dlp's own rule.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const MP4_VIDEO: [&str; 3] = ["h264", "hevc", "av1"];
const MP4_AUDIO: [&str; 4] = ["aac", "mp3", "ac3", "eac3"];

fn tool(bin_dir: &Path, name: &str) -> PathBuf {
  let file = if cfg!(windows) {
    format!("{name}.exe")
  } else {
    name.to_string()
  };
  let bundled = bin_dir.join(file);
  if bundled.is_file() {
    bundled
  } else {
    PathBuf::from(name)
  }
}

/// Whether ffprobe's stream list can be copied into mp4 unchanged.
pub fn streams_fit_mp4(probe: &Value) -> bool {
  let Some(streams) = probe.get("streams").and_then(Value::as_array) else {
    return false;
  };
  let mut has_av = false;
  for stream in streams {
    let codec = stream
      .get("codec_name")
      .and_then(Value::as_str)
      .unwrap_or("");
    let attached_pic = stream
      .pointer("/disposition/attached_pic")
      .and_then(Value::as_i64)
      == Some(1);
    match stream.get("codec_type").and_then(Value::as_str) {
      Some("video") if attached_pic => {}
      Some("video") if MP4_VIDEO.contains(&codec) => has_av = true,
      Some("audio") if MP4_AUDIO.contains(&codec) => has_av = true,
      Some("attachment" | "data") => {}
      _ => return false,
    }
  }
  has_av
}

/// Remuxes `path` (an .mkv) into an .mp4 next to it when all streams fit,
/// deleting the mkv. Returns the new path, or `None` if nothing changed.
pub fn remux_mkv_to_mp4_if_compatible(path: &Path, bin_dir: &Path) -> Option<PathBuf> {
  if !path
    .extension()
    .is_some_and(|ext| ext.eq_ignore_ascii_case("mkv"))
  {
    return None;
  }
  let target = path.with_extension("mp4");
  if target.exists() {
    return None;
  }

  let probe = Command::new(tool(bin_dir, "ffprobe"))
    .args(["-v", "error", "-show_streams", "-of", "json"])
    .arg(path)
    .output()
    .ok()?;
  let probe: Value = serde_json::from_slice(&probe.stdout).ok()?;
  if !streams_fit_mp4(&probe) {
    return None;
  }

  let status = Command::new(tool(bin_dir, "ffmpeg"))
    .args(["-v", "error", "-y", "-i"])
    .arg(path)
    .args([
      "-map",
      "0:V?",
      "-map",
      "0:a?",
      "-c",
      "copy",
      "-map_metadata",
      "0",
      "-movflags",
      "+faststart",
    ])
    .arg(&target)
    .status()
    .ok()?;
  if !status.success() {
    let _ = std::fs::remove_file(&target);
    return None;
  }
  let _ = std::fs::remove_file(path);
  Some(target)
}

#[cfg(test)]
mod tests {
  use super::streams_fit_mp4;
  use serde_json::json;

  #[test]
  fn h264_aac_fits_mp4() {
    let probe = json!({"streams": [
      {"codec_type": "video", "codec_name": "h264"},
      {"codec_type": "audio", "codec_name": "aac"},
      {"codec_type": "attachment", "codec_name": "png"}
    ]});
    assert!(streams_fit_mp4(&probe));
  }

  #[test]
  fn vp9_opus_or_subtitles_stay_in_mkv() {
    for streams in [
      json!([{"codec_type": "video", "codec_name": "vp9"}, {"codec_type": "audio", "codec_name": "aac"}]),
      json!([{"codec_type": "video", "codec_name": "h264"}, {"codec_type": "audio", "codec_name": "opus"}]),
      json!([{"codec_type": "video", "codec_name": "h264"}, {"codec_type": "subtitle", "codec_name": "ass"}]),
      json!([]),
    ] {
      assert!(!streams_fit_mp4(&json!({ "streams": streams })));
    }
  }
}
