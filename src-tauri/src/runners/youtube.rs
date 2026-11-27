//! YouTube-specific guard rails: at most two concurrent yt-dlp jobs, and a
//! short retry when YouTube answers with its bot check or HTTP 403 (both are
//! usually transient rate limiting, often triggered by parallel requests).

use regex::Regex;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::sync::{Semaphore, SemaphorePermit};

pub const MAX_CONCURRENT: usize = 2;
pub const MAX_RETRIES: u32 = 2;
const BACKOFF_SECS: [u64; 2] = [3, 8];

static PERMITS: Semaphore = Semaphore::const_new(MAX_CONCURRENT);
static YOUTUBE_HOST: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(
    r"(?i)^https?://(?:[a-z0-9-]+\.)*(?:youtube\.com|youtu\.be|youtube-nocookie\.com)(?:[/?#:]|$)",
  )
  .unwrap()
});

pub fn is_youtube_url(url: &str) -> bool {
  YOUTUBE_HOST.is_match(url.trim())
}

/// Holds one of the YouTube slots for as long as the permit lives; `None`
/// for other sites.
pub async fn permit_for(url: &str) -> Option<SemaphorePermit<'static>> {
  if !is_youtube_url(url) {
    return None;
  }
  PERMITS.acquire().await.ok()
}

/// yt-dlp output that means "blocked for now, try again shortly".
pub fn is_blocked(output: &str) -> bool {
  let lower = output.to_lowercase();
  lower.contains("not a bot")
    || lower.contains("http error 403")
    || lower.contains("403: forbidden")
}

/// Whether a failed YouTube run should be retried after `retries_done` retries.
pub fn should_retry(url: &str, output: &str, retries_done: u32) -> bool {
  retries_done < MAX_RETRIES && is_youtube_url(url) && is_blocked(output)
}

pub fn backoff(retries_done: u32) -> Duration {
  let index = (retries_done as usize).min(BACKOFF_SECS.len() - 1);
  Duration::from_secs(BACKOFF_SECS[index])
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn detects_youtube_urls() {
    assert!(is_youtube_url("https://www.youtube.com/watch?v=x"));
    assert!(is_youtube_url("https://youtu.be/x"));
    assert!(is_youtube_url("https://music.youtube.com/watch?v=x"));
    assert!(!is_youtube_url("https://notyoutube.com/watch?v=x"));
    assert!(!is_youtube_url("https://vimeo.com/1?ref=youtube.com"));
  }

  #[test]
  fn retries_bot_check_and_403_twice() {
    let url = "https://www.youtube.com/watch?v=x";
    let bot = "ERROR: [youtube] x: Sign in to confirm you’re not a bot.";
    assert!(should_retry(url, bot, 0));
    assert!(should_retry(
      url,
      "ERROR: unable to download video data: HTTP Error 403: Forbidden",
      1
    ));
    assert!(!should_retry(url, bot, 2));
    assert!(!should_retry(url, "ERROR: Video unavailable", 0));
    assert!(!should_retry("https://vimeo.com/1", bot, 0));
    assert_eq!(backoff(0), Duration::from_secs(3));
    assert_eq!(backoff(5), Duration::from_secs(8));
  }

  #[tokio::test]
  async fn caps_concurrent_youtube_jobs() {
    let a = permit_for("https://youtu.be/a").await;
    let b = permit_for("https://youtu.be/b").await;
    assert!(a.is_some() && b.is_some());
    assert!(PERMITS.try_acquire().is_err());
    assert!(permit_for("https://vimeo.com/1").await.is_none());
    drop(a);
    assert!(PERMITS.try_acquire().is_ok());
  }
}
