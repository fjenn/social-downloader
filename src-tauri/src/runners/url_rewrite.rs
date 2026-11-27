//! Site-specific URL fixes applied before a URL reaches yt-dlp.

use regex::Regex;
use std::sync::LazyLock;

static VIMEO_PAGE: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"(?i)^https?://(?:www\.)?vimeo\.com/(?:channels/[^/?#]+/|groups/[^/?#]+/videos/|showcase/\d+/video/)?(\d+)(?:/([0-9a-f]{6,}))?/?(?:[?#].*)?$",
  )
  .unwrap()
});
static VIMEO_PLAYER: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"(?i)^https?://player\.vimeo\.com/video/\d+").unwrap());

/// `vimeo.com/<id>` pages answer yt-dlp with 403 (TLS fingerprinting), while
/// the embed player URL works, so we always hand yt-dlp the player URL.
/// Unlisted videos keep their privacy hash as `?h=`.
pub fn rewrite_for_ytdlp(url: &str) -> String {
  let trimmed = url.trim();
  if let Some(caps) = VIMEO_PAGE.captures(trimmed) {
    let id = &caps[1];
    return match caps.get(2) {
      Some(hash) => format!("https://player.vimeo.com/video/{id}?h={}", hash.as_str()),
      None => format!("https://player.vimeo.com/video/{id}"),
    };
  }
  trimmed.to_string()
}

/// Vimeo lists DRM-protected HLS formats that only fail at download time;
/// `--check-formats` makes yt-dlp skip those.
pub fn needs_format_check(url: &str) -> bool {
  VIMEO_PLAYER.is_match(url)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rewrites_vimeo_pages_to_player_urls() {
    assert_eq!(
      rewrite_for_ytdlp("https://vimeo.com/76979871"),
      "https://player.vimeo.com/video/76979871"
    );
    assert_eq!(
      rewrite_for_ytdlp("https://www.vimeo.com/76979871/?share=copy"),
      "https://player.vimeo.com/video/76979871"
    );
    assert_eq!(
      rewrite_for_ytdlp("https://vimeo.com/123456/abcdef1234"),
      "https://player.vimeo.com/video/123456?h=abcdef1234"
    );
    assert_eq!(
      rewrite_for_ytdlp("https://vimeo.com/channels/staffpicks/76979871"),
      "https://player.vimeo.com/video/76979871"
    );
  }

  #[test]
  fn leaves_other_urls_alone() {
    for url in [
      "https://player.vimeo.com/video/76979871",
      "https://vimeo.com/user12345",
      "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
    ] {
      assert_eq!(rewrite_for_ytdlp(url), url);
    }
    assert!(needs_format_check("https://player.vimeo.com/video/1"));
    assert!(!needs_format_check("https://vimeo.com/1"));
  }
}
