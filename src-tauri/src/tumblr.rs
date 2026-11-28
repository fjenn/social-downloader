//! Tumblr support (public video posts).
//!
//! yt-dlp fetches `<blog>.tumblr.com/post/<id>`, which now answers logged-out
//! clients with a JavaScript "Checking your browser" challenge (HTTP 403,
//! yt-dlp #17914). The same post on `www.tumblr.com/<blog>/<id>` is served
//! without the challenge and embeds the post as NPF JSON in
//! `<script id="___INITIAL_STATE___">` (`PeeprRoute.initialTimeline.objects`),
//! so we read it there:
//! - Video blocks with `provider: tumblr` → `media.url` on va.media.tumblr.com,
//!   `poster[0]` as thumbnail, `duration`. Reblogs carry the video in
//!   `trail[*].content`.
//! - `og:video` as a fallback when the JSON is missing.
//! - Posts that only embed another site (YouTube, Vimeo, …) are handed back to
//!   yt-dlp with that site's URL.
//!
//! Tumblr serves a `_720.mp4` / `_480.mp4` rendition; like gallery-dl we
//! prefer the original upload (same name without the suffix) when it exists.
//! The download itself runs through yt-dlp on the direct mp4 URL, so progress,
//! cancel and output settings work as for every other site.

use crate::models::ParsedMedia;
use crate::parsers::ytdlp_info::parse_ytdlp_info;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const MAX_TITLE_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq)]
pub struct TumblrVideo {
  pub id: String,
  pub media_url: String,
  pub page_url: String,
  pub title: String,
  pub thumbnail: Option<String>,
  pub duration: Option<f64>,
  pub uploader: Option<String>,
  pub width: Option<u64>,
  pub height: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TumblrPost {
  pub page_url: String,
  pub title: String,
  pub uploader: Option<String>,
  pub videos: Vec<TumblrVideo>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Resolved {
  /// Videos hosted by Tumblr itself.
  Native(TumblrPost),
  /// The post only embeds a video from another site; yt-dlp handles it.
  External(String),
}

static POST_WWW: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)^https?://(?:www\.)?tumblr\.com/(?:blog/view/)?([a-z0-9-]+)/(\d+)(?:[/?#]|$)")
    .unwrap()
});
static POST_SUBDOMAIN: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)^https?://([a-z0-9-]+)\.tumblr\.com/(?:post|video)/(\d+)(?:[/?#]|$)").unwrap()
});
static MEDIA_HOST: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)^https?://(?:va|vt|vtt)\.media\.tumblr\.com/[^?#]+\.mp4(?:[?#]|$)").unwrap()
});
static RENDITION: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r"^(https?://[^?#]+?)_(\d{3,4})\.mp4([?#].*)?$").unwrap());
static INITIAL_STATE: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r#"(?s)<script[^>]*id="___INITIAL_STATE___"[^>]*>(.*?)</script>"#).unwrap()
});
static META_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<meta\s[^>]*>").unwrap());
static META_PROPERTY: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"\sproperty="([^"]+)""#).unwrap());
static META_CONTENT: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"\scontent="([^"]*)""#).unwrap());

/// Media resolved earlier in this session, keyed by post URL and media URL,
/// so a download doesn't re-scrape the page.
static RESOLVED: LazyLock<Mutex<HashMap<String, TumblrVideo>>> =
  LazyLock::new(|| Mutex::new(HashMap::new()));

/// `(blog, post id)` for a Tumblr post URL in either style.
pub fn post_ref(url: &str) -> Option<(String, String)> {
  let url = url.trim();
  let caps = POST_WWW
    .captures(url)
    .or_else(|| POST_SUBDOMAIN.captures(url))?;
  let blog = caps[1].to_ascii_lowercase();
  if blog == "www" || blog == "api" || blog == "assets" {
    return None;
  }
  Some((blog, caps[2].to_string()))
}

/// Tumblr post URLs and direct Tumblr video URLs.
pub fn is_tumblr_url(url: &str) -> bool {
  post_ref(url).is_some() || MEDIA_HOST.is_match(url.trim())
}

fn http_client() -> Result<reqwest::Client, String> {
  reqwest::Client::builder()
    .user_agent(USER_AGENT)
    .timeout(Duration::from_secs(30))
    .build()
    .map_err(|e| format!("Couldn't start the Tumblr client: {e}"))
}

/// Fetches and parses a Tumblr post.
pub async fn resolve(url: &str) -> Result<Resolved, String> {
  let url = url.trim();
  let Some((blog, post_id)) = post_ref(url) else {
    return Err("This isn't a Tumblr post link.".into());
  };
  let page_url = format!("https://www.tumblr.com/{blog}/{post_id}");

  let client = http_client()?;
  let response = client
    .get(&page_url)
    .header("Accept-Language", "en-US,en;q=0.9")
    .send()
    .await
    .map_err(|e| format!("Couldn't reach Tumblr: {e}"))?;
  let status = response.status();
  let final_url = response.url().to_string();
  if final_url.contains("/login_required/") || final_url.contains("/safe-mode") {
    return Err("This Tumblr post is only visible to logged-in users.".into());
  }
  if status == reqwest::StatusCode::NOT_FOUND {
    return Err("This Tumblr post doesn't exist or isn't public.".into());
  }
  if !status.is_success() {
    return Err(format!("Tumblr returned HTTP {status}."));
  }
  let html = response
    .text()
    .await
    .map_err(|e| format!("Couldn't read the Tumblr page: {e}"))?;

  let mut resolved = parse_page(&html, &blog, &post_id)?;
  if let Resolved::Native(post) = &mut resolved {
    for video in &mut post.videos {
      prefer_original(&client, video).await;
    }
    remember(url, post);
  }
  Ok(resolved)
}

/// Resolves the direct media for a single download.
pub async fn resolve_media(url: &str) -> Result<TumblrVideo, String> {
  let url = url.trim();
  if let Some(video) = cached(url) {
    return Ok(video);
  }
  if MEDIA_HOST.is_match(url) {
    return Ok(bare_media(url));
  }
  match resolve(url).await? {
    Resolved::Native(post) => post
      .videos
      .into_iter()
      .next()
      .ok_or_else(|| "This Tumblr post has no videos.".to_string()),
    Resolved::External(_) => Err("This Tumblr post embeds a video from another site.".into()),
  }
}

pub fn parsed_media(post: &TumblrPost, id: String) -> Result<ParsedMedia, String> {
  let info = match post.videos.as_slice() {
    [video] => video_info(video),
    videos => json!({
      "_type": "playlist",
      "id": post.videos.first().map(|v| v.id.split('-').next().unwrap_or_default().to_string()),
      "title": post.title,
      "webpage_url": post.page_url,
      "uploader": post.uploader,
      "thumbnails": videos.first().and_then(|v| v.thumbnail.clone()).iter().map(|t| json!({ "url": t })).collect::<Vec<_>>(),
      "playlist_count": videos.len(),
      "entries": videos.iter().map(video_info).collect::<Vec<_>>(),
    }),
  };
  parse_ytdlp_info(&info.to_string(), id)
}

fn video_info(video: &TumblrVideo) -> Value {
  json!({
    "_type": "video",
    "id": video.id,
    "title": video.title,
    "url": video.page_url,
    "webpage_url": video.page_url,
    "thumbnail": video.thumbnail,
    "duration": video.duration,
    "uploader": video.uploader,
    "uploader_id": video.uploader,
    "extractor_key": "Tumblr",
    "formats": [{
      "format_id": "mp4",
      "url": video.media_url,
      "ext": "mp4",
      "vcodec": "avc1",
      "acodec": "mp4a",
      "width": video.width,
      "height": video.height,
    }],
  })
}

fn cached(url: &str) -> Option<TumblrVideo> {
  RESOLVED.lock().ok()?.get(url).cloned()
}

fn remember(requested_url: &str, post: &TumblrPost) {
  let Ok(mut cache) = RESOLVED.lock() else {
    return;
  };
  if let Some(first) = post.videos.first() {
    cache.insert(requested_url.to_string(), first.clone());
    cache.insert(post.page_url.clone(), first.clone());
  }
  for video in &post.videos {
    cache.insert(video.page_url.clone(), video.clone());
    cache.insert(video.media_url.clone(), video.clone());
  }
}

fn bare_media(url: &str) -> TumblrVideo {
  let name = url
    .split(['?', '#'])
    .next()
    .unwrap_or_default()
    .rsplit('/')
    .next()
    .unwrap_or_default()
    .trim_end_matches(".mp4");
  TumblrVideo {
    id: if name.is_empty() {
      "tumblr".into()
    } else {
      name.into()
    },
    media_url: url.to_string(),
    page_url: url.to_string(),
    title: "Tumblr video".into(),
    thumbnail: None,
    duration: None,
    uploader: None,
    width: None,
    height: None,
  }
}

/// `…/tumblr_<key>_720.mp4` → `…/tumblr_<key>.mp4` (the original upload).
pub fn original_variant(url: &str) -> Option<String> {
  let caps = RENDITION.captures(url)?;
  Some(format!(
    "{}.mp4{}",
    &caps[1],
    caps.get(3).map_or("", |m| m.as_str())
  ))
}

async fn prefer_original(client: &reqwest::Client, video: &mut TumblrVideo) {
  let Some(candidate) = original_variant(&video.media_url) else {
    return;
  };
  let available = client.head(&candidate).send().await.is_ok_and(|res| {
    res.status().is_success()
      && res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.starts_with("video/"))
  });
  if available {
    video.media_url = candidate;
  }
}

/// Parses a `www.tumblr.com/<blog>/<id>` page.
pub fn parse_page(html: &str, blog: &str, post_id: &str) -> Result<Resolved, String> {
  let page_url = format!("https://www.tumblr.com/{blog}/{post_id}");
  let state: Option<Value> = INITIAL_STATE
    .captures(html)
    .and_then(|caps| serde_json::from_str(caps[1].trim()).ok());

  if let Some(state) = &state {
    if state.pointer("/PeeprRoute/postPermalinkIsMissing") == Some(&Value::Bool(true)) {
      return Err("This Tumblr post doesn't exist or isn't public.".into());
    }
    let post = state
      .pointer("/PeeprRoute/initialTimeline/objects")
      .and_then(Value::as_array)
      .and_then(|objects| {
        objects
          .iter()
          .find(|o| o.get("id").and_then(Value::as_str) == Some(post_id))
          .or_else(|| objects.first())
      });
    if let Some(post) = post {
      if let Some(resolved) = parse_post(post, blog, post_id, &page_url) {
        return Ok(resolved);
      }
    }
  }

  // No usable JSON: fall back to the Open Graph video tag.
  if let Some(media_url) = meta(html, "og:video").or_else(|| meta(html, "og:video:secure_url")) {
    let title = meta(html, "og:description")
      .map(|d| clean_title(&d))
      .filter(|t| !t.is_empty())
      .unwrap_or_else(|| format!("Tumblr post by @{blog}"));
    return Ok(Resolved::Native(TumblrPost {
      page_url: page_url.clone(),
      title: title.clone(),
      uploader: Some(blog.to_string()),
      videos: vec![TumblrVideo {
        id: post_id.to_string(),
        media_url,
        page_url,
        title,
        thumbnail: meta(html, "og:image"),
        duration: None,
        uploader: Some(blog.to_string()),
        width: meta(html, "og:video:width").and_then(|w| w.parse().ok()),
        height: meta(html, "og:video:height").and_then(|h| h.parse().ok()),
      }],
    }));
  }

  Err("No public Tumblr video found in this post.".into())
}

fn parse_post(post: &Value, blog: &str, post_id: &str, page_url: &str) -> Option<Resolved> {
  // The post's own blocks first, then the reblog trail (oldest first).
  let mut blocks: Vec<&Value> = Vec::new();
  let mut uploader: Option<String> = None;
  if let Some(trail) = post.get("trail").and_then(Value::as_array) {
    for item in trail {
      if uploader.is_none() {
        uploader = item
          .pointer("/blog/name")
          .and_then(Value::as_str)
          .map(str::to_string);
      }
      blocks.extend(
        item
          .get("content")
          .and_then(Value::as_array)
          .into_iter()
          .flatten(),
      );
    }
  }
  blocks.extend(
    post
      .get("content")
      .and_then(Value::as_array)
      .into_iter()
      .flatten(),
  );
  let uploader = uploader
    .or_else(|| {
      post
        .get("blogName")
        .and_then(Value::as_str)
        .map(str::to_string)
    })
    .unwrap_or_else(|| blog.to_string());

  let summary = post
    .get("summary")
    .and_then(Value::as_str)
    .map(clean_title)
    .filter(|t| !t.is_empty())
    .or_else(|| {
      blocks
        .iter()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|b| b.get("text").and_then(Value::as_str))
        .map(clean_title)
        .find(|t| !t.is_empty())
    });
  let title = summary.unwrap_or_else(|| format!("Tumblr post by @{uploader}"));

  let videos_blocks: Vec<&&Value> = blocks
    .iter()
    .filter(|b| b.get("type").and_then(Value::as_str) == Some("video"))
    .collect();
  let native: Vec<(&Value, String)> = videos_blocks
    .iter()
    .filter(|b| {
      matches!(
        b.get("provider").and_then(Value::as_str),
        Some("tumblr") | None
      )
    })
    .filter_map(|b| {
      let url = b
        .pointer("/media/url")
        .or_else(|| b.get("url"))
        .and_then(Value::as_str)?;
      Some((**b, url.to_string()))
    })
    .collect();

  if native.is_empty() {
    return videos_blocks
      .iter()
      .filter_map(|b| b.get("url").and_then(Value::as_str))
      .find(|url| url.starts_with("http"))
      .map(|url| Resolved::External(url.to_string()));
  }

  let multiple = native.len() > 1;
  let videos = native
    .into_iter()
    .enumerate()
    .map(|(index, (block, media_url))| TumblrVideo {
      id: if multiple {
        format!("{post_id}-{}", index + 1)
      } else {
        post_id.to_string()
      },
      page_url: if multiple {
        media_url.clone()
      } else {
        page_url.to_string()
      },
      media_url,
      title: if multiple {
        format!("{title} ({})", index + 1)
      } else {
        title.clone()
      },
      thumbnail: block
        .pointer("/poster/0/url")
        .and_then(Value::as_str)
        .map(str::to_string),
      duration: block
        .get("duration")
        .and_then(Value::as_f64)
        .and_then(duration_secs),
      uploader: Some(uploader.clone()),
      width: block.pointer("/media/width").and_then(Value::as_u64),
      height: block.pointer("/media/height").and_then(Value::as_u64),
    })
    .collect();

  Some(Resolved::Native(TumblrPost {
    page_url: page_url.to_string(),
    title,
    uploader: Some(uploader),
    videos,
  }))
}

/// NPF `duration` is milliseconds on most posts but seconds on some newer
/// uploads; nothing under a second is a real video, so small values are
/// seconds.
fn duration_secs(value: f64) -> Option<f64> {
  if value <= 0.0 {
    None
  } else if value < 1000.0 {
    Some(value)
  } else {
    Some(value / 1000.0)
  }
}

/// First line of a post summary, whitespace-collapsed and length-capped.
fn clean_title(text: &str) -> String {
  let line = text
    .lines()
    .map(str::trim)
    .find(|l| !l.is_empty())
    .unwrap_or_default();
  let collapsed = line.split_whitespace().collect::<Vec<_>>().join(" ");
  if collapsed.chars().count() > MAX_TITLE_CHARS {
    let cut: String = collapsed.chars().take(MAX_TITLE_CHARS).collect();
    format!("{}…", cut.trim_end())
  } else {
    collapsed
  }
}

fn meta(html: &str, property: &str) -> Option<String> {
  META_TAG.find_iter(html).find_map(|tag| {
    let tag = tag.as_str();
    let prop = META_PROPERTY.captures(tag)?;
    if &prop[1] != property {
      return None;
    }
    META_CONTENT
      .captures(tag)
      .map(|c| html_unescape(&c[1]))
      .filter(|v| !v.is_empty())
  })
}

fn html_unescape(value: &str) -> String {
  value
    .replace("&quot;", "\"")
    .replace("&#x27;", "'")
    .replace("&#39;", "'")
    .replace("&lt;", "<")
    .replace("&gt;", ">")
    .replace("&amp;", "&")
}

/// yt-dlp args that put the post's title and id on the generic download.
pub fn ytdlp_metadata_args(video: &TumblrVideo) -> Vec<String> {
  crate::snapchat::replace_metadata_args(&video.title, &video.id)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn page(objects: &str) -> String {
    format!(
      r#"<html><head><meta data-rh="" content="https://va.media.tumblr.com/og_720.mp4" property="og:video"/></head>
<script type="application/json" id="___INITIAL_STATE___">
{{"routeName":"peepr-blog-permalink","PeeprRoute":{{"initialTimeline":{{"objects":{objects}}}}}}}</script>"#
    )
  }

  const VIDEO_POST: &str = r#"[{"objectType":"post","id":"626907179849564160","blogName":"maskofthedragon","summary":"Mona “talking” in “english”","content":[
    {"type":"video","provider":"tumblr","url":"https://va.media.tumblr.com/tumblr_qfbsolGm3H1r8hd26_720.mp4","media":{"url":"https://va.media.tumblr.com/tumblr_qfbsolGm3H1r8hd26_720.mp4","type":"video/mp4","width":1920,"height":1080},"poster":[{"url":"https://64.media.tumblr.com/tumblr_qfbsolGm3H1r8hd26_smart1.jpg"}],"duration":7000},
    {"type":"text","text":"Mona talking"}]}]"#;

  #[test]
  fn detects_tumblr_urls() {
    assert_eq!(
      post_ref("https://www.tumblr.com/maskofthedragon/626907179849564160/mona-talking"),
      Some(("maskofthedragon".into(), "626907179849564160".into()))
    );
    assert_eq!(
      post_ref("https://tumblr.com/blog/view/some-blog/123?source=share"),
      Some(("some-blog".into(), "123".into()))
    );
    assert_eq!(
      post_ref("http://Tatianamaslanydaily.tumblr.com/post/54196191430/orphan-black"),
      Some(("tatianamaslanydaily".into(), "54196191430".into()))
    );
    assert!(is_tumblr_url(
      "https://va.media.tumblr.com/tumblr_qfbsolGm3H1r8hd26.mp4"
    ));
    assert!(!is_tumblr_url("https://www.tumblr.com/maskofthedragon"));
    assert!(!is_tumblr_url("https://www.tumblr.com/tagged/cats"));
    assert!(!is_tumblr_url("https://nottumblr.com/blog/123"));
    assert!(!is_tumblr_url(
      "https://www.youtube.com/watch?v=tumblr.com/x/1"
    ));
  }

  #[test]
  fn original_variant_strips_rendition() {
    assert_eq!(
      original_variant("https://va.media.tumblr.com/tumblr_qfbsolGm3H1r8hd26_720.mp4"),
      Some("https://va.media.tumblr.com/tumblr_qfbsolGm3H1r8hd26.mp4".into())
    );
    assert_eq!(
      original_variant("https://va.media.tumblr.com/tumblr_mp63rhZNLV1stvl18.mp4"),
      None
    );
  }

  #[test]
  fn parses_initial_state_video() {
    let Resolved::Native(post) =
      parse_page(&page(VIDEO_POST), "maskofthedragon", "626907179849564160").unwrap()
    else {
      panic!("expected native");
    };
    assert_eq!(post.videos.len(), 1);
    let video = &post.videos[0];
    assert_eq!(video.id, "626907179849564160");
    assert_eq!(video.title, "Mona “talking” in “english”");
    assert_eq!(video.duration, Some(7.0));
    assert_eq!(video.width, Some(1920));
    assert_eq!(video.uploader.as_deref(), Some("maskofthedragon"));
    assert_eq!(
      video.page_url,
      "https://www.tumblr.com/maskofthedragon/626907179849564160"
    );
    assert!(video.media_url.ends_with("_720.mp4"));
    assert!(video.thumbnail.as_deref().unwrap().ends_with("_smart1.jpg"));

    let ParsedMedia::Single(single) = parsed_media(&post, "id-1".into()).unwrap() else {
      panic!("expected single");
    };
    assert_eq!(single.extractor.as_deref(), Some("Tumblr"));
    assert_eq!(single.duration, Some(7.0));
  }

  #[test]
  fn parses_reblog_trail_and_multiple_videos() {
    let objects = r#"[{"id":"99","blogName":"reblogger","summary":"","content":[],"trail":[{"blog":{"name":"op"},"content":[
      {"type":"text","text":"Two clips\nsecond line"},
      {"type":"video","provider":"tumblr","media":{"url":"https://va.media.tumblr.com/a_480.mp4"},"duration":20},
      {"type":"video","provider":"tumblr","media":{"url":"https://va.media.tumblr.com/b.mp4"}}]}]}]"#;
    let Resolved::Native(post) = parse_page(&page(objects), "reblogger", "99").unwrap() else {
      panic!("expected native");
    };
    assert_eq!(post.title, "Two clips");
    assert_eq!(post.uploader.as_deref(), Some("op"));
    assert_eq!(post.videos.len(), 2);
    assert_eq!(post.videos[0].id, "99-1");
    assert_eq!(post.videos[0].duration, Some(20.0));
    assert_eq!(post.videos[1].page_url, "https://va.media.tumblr.com/b.mp4");
    let ParsedMedia::Playlist(playlist) = parsed_media(&post, "id-2".into()).unwrap() else {
      panic!("expected playlist");
    };
    assert_eq!(playlist.entries.len(), 2);
  }

  #[test]
  fn external_embeds_go_back_to_ytdlp() {
    let objects = r#"[{"id":"5","blogName":"b","content":[{"type":"video","provider":"youtube","url":"https://youtu.be/tGnyeqjOAnw"}]}]"#;
    assert_eq!(
      parse_page(&page(objects), "b", "5").unwrap(),
      Resolved::External("https://youtu.be/tGnyeqjOAnw".into())
    );
  }

  #[test]
  fn missing_post_and_og_fallback() {
    let html = r#"<script type="application/json" id="___INITIAL_STATE___">{"PeeprRoute":{"postPermalinkIsMissing":true,"initialTimeline":{"objects":[]}}}</script>"#;
    assert!(parse_page(html, "x", "1").is_err());

    let html = r#"<meta content="💬 1 · A clip &amp; more" property="og:description"/><meta content="https://va.media.tumblr.com/og_720.mp4" property="og:video"/><meta content="640" property="og:video:width"/>"#;
    let Resolved::Native(post) = parse_page(html, "blog", "7").unwrap() else {
      panic!("expected native");
    };
    assert_eq!(
      post.videos[0].media_url,
      "https://va.media.tumblr.com/og_720.mp4"
    );
    assert_eq!(post.videos[0].width, Some(640));
    assert_eq!(post.title, "💬 1 · A clip & more");
    assert!(parse_page("<html></html>", "blog", "7").is_err());
  }

  #[test]
  fn durations_and_titles() {
    assert_eq!(duration_secs(127_000.0), Some(127.0));
    assert_eq!(duration_secs(20.0), Some(20.0));
    assert_eq!(duration_secs(0.0), None);
    let long = "a ".repeat(200);
    assert!(clean_title(&long).chars().count() <= MAX_TITLE_CHARS + 1);
  }
}
