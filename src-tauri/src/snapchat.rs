//! Snapchat support (Spotlight and public stories).
//!
//! yt-dlp can't read Snapchat since it moved to the Next.js App Router, so we
//! read the public page ourselves:
//! - Spotlight: JSON-LD `VideoObject.contentUrl`, then `og:video`, then the
//!   first `videoUrl` in the `self.__next_f` payload.
//! - Public profile / story: `__NEXT_DATA__` → `props.pageProps.story.snapList`.
//!
//! Snapchat's default `<key>.27.IRZXSOY` rendition is watermarked (logo and
//! @user); `<key>.1034.IRZXSOY` is the same clip without the watermark, so we
//! prefer it whenever the CDN serves it.
//!
//! The resolved media is a plain mp4 on Snapchat's CDN. The download itself
//! still runs through yt-dlp (progress, cancel, audio extraction and output
//! settings all work as for every other site); we only hand it the direct URL.

use crate::models::ParsedMedia;
use crate::parsers::ytdlp_info::parse_ytdlp_info;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const NO_WATERMARK_VARIANT: &str = "1034";
const SNAP_MEDIA_TYPE_VIDEO: i64 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct SnapMedia {
  /// Short CDN media key, used as the video id.
  pub id: String,
  pub media_url: String,
  pub page_url: String,
  pub title: String,
  pub thumbnail: Option<String>,
  pub duration: Option<f64>,
  pub uploader: Option<String>,
  pub uploader_id: Option<String>,
  pub width: Option<u64>,
  pub height: Option<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SnapPage {
  Single(SnapMedia),
  Story {
    page_url: String,
    title: String,
    uploader: Option<String>,
    uploader_id: Option<String>,
    thumbnail: Option<String>,
    items: Vec<SnapMedia>,
  },
}

static SNAP_HOST: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"(?i)^https?://(?:[a-z0-9-]+\.)*(?:snapchat\.com|sc-cdn\.net)(?:[/?#:]|$)").unwrap()
});
static CDN_MEDIA: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"^(https?://[^/]*sc-cdn\.net/[a-z]+/)([A-Za-z0-9_-]+)\.(\d+)(\.IRZXSOY)?([?#].*)?$")
    .unwrap()
});
static LD_JSON: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r#"(?s)<script[^>]*type="application/ld\+json"[^>]*>(.*?)</script>"#).unwrap()
});
static NEXT_DATA: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r#"(?s)<script[^>]*id="__NEXT_DATA__"[^>]*>(.*?)</script>"#).unwrap()
});
static OG_VIDEO: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r#"<meta[^>]+property="og:video(?::secure_url)?"[^>]+content="([^"]+)""#).unwrap()
});
static OG_TITLE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"<meta[^>]+property="og:title"[^>]+content="([^"]+)""#).unwrap());
static OG_IMAGE: LazyLock<Regex> =
  LazyLock::new(|| Regex::new(r#"<meta[^>]+property="og:image"[^>]+content="([^"]+)""#).unwrap());
static NEXT_F_VIDEO: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r#"\\"videoUrl\\":\\"(https://[^"\\]+(?:\\u0026[^"\\]+)*)\\""#).unwrap()
});
static ISO_DURATION: LazyLock<Regex> = LazyLock::new(|| {
  Regex::new(r"^P(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?(?:(\d+(?:\.\d+)?)S)?)?$").unwrap()
});

/// Media resolved earlier in this session, keyed by page URL (Spotlight) and
/// by media URL (story items), so a download doesn't re-scrape the page.
static RESOLVED: LazyLock<Mutex<HashMap<String, SnapMedia>>> =
  LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn is_snapchat_url(url: &str) -> bool {
  SNAP_HOST.is_match(url.trim())
}

fn is_cdn_url(url: &str) -> bool {
  CDN_MEDIA.is_match(url)
}

fn http_client() -> Result<reqwest::Client, String> {
  reqwest::Client::builder()
    .user_agent(USER_AGENT)
    .timeout(Duration::from_secs(30))
    .build()
    .map_err(|e| format!("Couldn't start the Snapchat client: {e}"))
}

/// Fetches and parses a Snapchat page. Direct CDN URLs (story items) are
/// answered from the cache, or with minimal metadata.
pub async fn resolve(url: &str) -> Result<SnapPage, String> {
  let url = url.trim();
  if let Some(media) = cached(url) {
    return Ok(SnapPage::Single(media));
  }
  if is_cdn_url(url) {
    return Ok(SnapPage::Single(bare_cdn_media(url)));
  }

  let client = http_client()?;
  let response = client
    .get(url)
    .header("Accept-Language", "en-US,en;q=0.9")
    .send()
    .await
    .map_err(|e| format!("Couldn't reach Snapchat: {e}"))?;
  let status = response.status();
  let final_url = response.url().to_string();
  if status == reqwest::StatusCode::NOT_FOUND {
    return Err("This Snapchat link doesn't exist or isn't public.".into());
  }
  if !status.is_success() {
    return Err(format!("Snapchat returned HTTP {status}."));
  }
  let html = response
    .text()
    .await
    .map_err(|e| format!("Couldn't read the Snapchat page: {e}"))?;

  let mut page = parse_page(&html, &final_url)?;
  prefer_no_watermark(&client, &mut page).await;
  remember(url, &page);
  Ok(page)
}

/// Resolves the direct media for a single download.
pub async fn resolve_media(url: &str) -> Result<SnapMedia, String> {
  match resolve(url).await? {
    SnapPage::Single(media) => Ok(media),
    SnapPage::Story { items, .. } => items
      .into_iter()
      .next()
      .ok_or_else(|| "This Snapchat story has no videos.".to_string()),
  }
}

/// Resolves a Snapchat URL into the same `ParsedMedia` yt-dlp produces, so
/// the preview and download pipeline treat it like any other site.
pub async fn fetch_parsed(url: &str, id: String) -> Result<ParsedMedia, String> {
  let page = resolve(url).await?;
  parsed_media(&page, id)
}

pub fn parsed_media(page: &SnapPage, id: String) -> Result<ParsedMedia, String> {
  let info = match page {
    SnapPage::Single(media) => single_info(media),
    SnapPage::Story {
      page_url,
      title,
      uploader,
      uploader_id,
      thumbnail,
      items,
    } => json!({
      "_type": "playlist",
      "id": uploader_id.clone().unwrap_or_else(|| "snapchat-story".into()),
      "title": title,
      "webpage_url": page_url,
      "uploader": uploader,
      "uploader_id": uploader_id,
      "thumbnails": thumbnail.iter().map(|t| json!({ "url": t })).collect::<Vec<_>>(),
      "playlist_count": items.len(),
      "entries": items.iter().map(single_info).collect::<Vec<_>>(),
    }),
  };
  parse_ytdlp_info(&info.to_string(), id)
}

fn single_info(media: &SnapMedia) -> Value {
  json!({
    "_type": "video",
    "id": media.id,
    "title": media.title,
    "url": media.page_url,
    "webpage_url": media.page_url,
    "thumbnail": media.thumbnail,
    "duration": media.duration,
    "uploader": media.uploader,
    "uploader_id": media.uploader_id,
    "extractor_key": "Snapchat",
    "formats": [{
      "format_id": "mp4",
      "url": media.media_url,
      "ext": "mp4",
      "vcodec": "avc1",
      "acodec": "mp4a",
      "width": media.width,
      "height": media.height,
    }],
  })
}

fn cached(url: &str) -> Option<SnapMedia> {
  RESOLVED.lock().ok()?.get(url).cloned()
}

fn remember(requested_url: &str, page: &SnapPage) {
  let Ok(mut cache) = RESOLVED.lock() else {
    return;
  };
  match page {
    SnapPage::Single(media) => {
      cache.insert(requested_url.to_string(), media.clone());
      cache.insert(media.page_url.clone(), media.clone());
    }
    SnapPage::Story { items, .. } => {
      for item in items {
        cache.insert(item.page_url.clone(), item.clone());
      }
    }
  }
}

fn bare_cdn_media(url: &str) -> SnapMedia {
  SnapMedia {
    id: media_key(url).unwrap_or_else(|| "snap".into()),
    media_url: url.to_string(),
    page_url: url.to_string(),
    title: "Snapchat video".into(),
    thumbnail: None,
    duration: None,
    uploader: None,
    uploader_id: None,
    width: None,
    height: None,
  }
}

/// Swaps watermarked renditions for the `.1034` one when the CDN has it.
async fn prefer_no_watermark(client: &reqwest::Client, page: &mut SnapPage) {
  let SnapPage::Single(media) = page else {
    return;
  };
  let Some(candidate) = no_watermark_variant(&media.media_url) else {
    return;
  };
  let available = client
    .head(&candidate)
    .send()
    .await
    .is_ok_and(|res| res.status().is_success());
  if available {
    media.media_url = candidate;
    // The no-watermark rendition is smaller than the one JSON-LD describes.
    media.width = None;
    media.height = None;
  }
}

/// `…/d/<key>.27.IRZXSOY?mo=…` → `…/d/<key>.1034.IRZXSOY`. `None` when the URL
/// already is the no-watermark rendition or isn't a Snapchat CDN media URL.
pub fn no_watermark_variant(url: &str) -> Option<String> {
  let caps = CDN_MEDIA.captures(url)?;
  if &caps[3] == NO_WATERMARK_VARIANT {
    return None;
  }
  Some(format!(
    "{}{}.{NO_WATERMARK_VARIANT}.IRZXSOY",
    &caps[1], &caps[2]
  ))
}

fn media_key(url: &str) -> Option<String> {
  CDN_MEDIA.captures(url).map(|caps| caps[2].to_string())
}

/// Parses a Snapchat page. `page_url` should be the URL after redirects.
pub fn parse_page(html: &str, page_url: &str) -> Result<SnapPage, String> {
  let is_spotlight = page_url.contains("/spotlight/");
  if !is_spotlight {
    if let Some(story) = parse_story(html, page_url) {
      return Ok(story);
    }
  }
  if let Some(media) = parse_spotlight(html, page_url) {
    return Ok(SnapPage::Single(media));
  }
  Err("No public Snapchat video found at this link.".into())
}

fn parse_spotlight(html: &str, page_url: &str) -> Option<SnapMedia> {
  let video = ld_json_objects(html)
    .into_iter()
    .find(|obj| obj.get("@type").and_then(Value::as_str) == Some("VideoObject"));

  let media_url = video
    .as_ref()
    .and_then(|v| v.get("contentUrl").and_then(Value::as_str))
    .map(str::to_string)
    .or_else(|| OG_VIDEO.captures(html).map(|c| html_unescape(&c[1])))
    .or_else(|| {
      NEXT_F_VIDEO
        .captures(html)
        .map(|c| c[1].replace("\\u0026", "&"))
    })?;

  let video = video.unwrap_or(Value::Null);
  let creator = video.get("creator");
  let uploader_id = creator
    .and_then(|c| c.get("alternateName"))
    .and_then(Value::as_str)
    .map(str::to_string);
  let uploader = creator
    .and_then(|c| c.get("name"))
    .and_then(Value::as_str)
    .map(str::to_string)
    .or_else(|| uploader_id.clone());
  let title = video
    .get("name")
    .and_then(Value::as_str)
    .map(str::to_string)
    .or_else(|| OG_TITLE.captures(html).map(|c| html_unescape(&c[1])))
    .filter(|t| !t.trim().is_empty())
    .unwrap_or_else(|| match &uploader {
      Some(name) => format!("{name} on Snapchat"),
      None => "Snapchat Spotlight".into(),
    });
  let thumbnail = match video.get("thumbnailUrl") {
    Some(Value::String(url)) => Some(url.clone()),
    Some(Value::Array(urls)) => urls.first().and_then(Value::as_str).map(str::to_string),
    _ => None,
  }
  .or_else(|| OG_IMAGE.captures(html).map(|c| html_unescape(&c[1])));
  let canonical = video
    .get("url")
    .and_then(Value::as_str)
    .unwrap_or(page_url)
    .to_string();

  Some(SnapMedia {
    id: media_key(&media_url).unwrap_or_else(|| "spotlight".into()),
    media_url,
    page_url: canonical,
    title,
    thumbnail,
    duration: video
      .get("duration")
      .and_then(Value::as_str)
      .and_then(parse_iso_duration),
    uploader,
    uploader_id,
    width: video.get("width").and_then(Value::as_u64),
    height: video.get("height").and_then(Value::as_u64),
  })
}

fn parse_story(html: &str, page_url: &str) -> Option<SnapPage> {
  let data: Value = serde_json::from_str(NEXT_DATA.captures(html)?.get(1)?.as_str()).ok()?;
  let props = data.pointer("/props/pageProps")?;
  let snaps = props.pointer("/story/snapList")?.as_array()?;

  let profile = props.pointer("/userProfile/publicProfileInfo");
  let uploader_id = profile
    .and_then(|p| p.get("username"))
    .and_then(Value::as_str)
    .map(str::to_string);
  let uploader = profile
    .and_then(|p| p.get("title"))
    .and_then(Value::as_str)
    .filter(|t| !t.is_empty())
    .map(str::to_string)
    .or_else(|| uploader_id.clone());
  let who = match (&uploader, &uploader_id) {
    (Some(name), Some(user)) if name != user => format!("{name} (@{user})"),
    (_, Some(user)) => format!("@{user}"),
    (Some(name), None) => name.clone(),
    (None, None) => "Snapchat".into(),
  };

  let items: Vec<SnapMedia> = snaps
    .iter()
    .filter(|snap| snap.get("snapMediaType").and_then(Value::as_i64) == Some(SNAP_MEDIA_TYPE_VIDEO))
    .filter_map(|snap| {
      let media_url = snap.pointer("/snapUrls/mediaUrl")?.as_str()?.to_string();
      Some((snap, media_url))
    })
    .enumerate()
    .map(|(index, (snap, media_url))| SnapMedia {
      id: media_key(&media_url).unwrap_or_else(|| format!("story-{}", index + 1)),
      page_url: media_url.clone(),
      media_url,
      title: format!("{who} story {}", index + 1),
      thumbnail: snap
        .pointer("/snapUrls/mediaPreviewUrl/value")
        .and_then(Value::as_str)
        .map(str::to_string),
      duration: None,
      uploader: uploader.clone(),
      uploader_id: uploader_id.clone(),
      width: None,
      height: None,
    })
    .collect();

  if items.is_empty() {
    return None;
  }

  Some(SnapPage::Story {
    page_url: page_url.to_string(),
    title: format!("{who} story"),
    thumbnail: items.first().and_then(|item| item.thumbnail.clone()),
    uploader,
    uploader_id,
    items,
  })
}

fn ld_json_objects(html: &str) -> Vec<Value> {
  let mut out = Vec::new();
  for caps in LD_JSON.captures_iter(html) {
    let Ok(value) = serde_json::from_str::<Value>(&caps[1]) else {
      continue;
    };
    match value {
      Value::Array(items) => out.extend(items),
      Value::Object(ref obj) if obj.contains_key("@graph") => {
        if let Some(Value::Array(items)) = obj.get("@graph") {
          out.extend(items.iter().cloned());
        }
      }
      other => out.push(other),
    }
  }
  out
}

fn parse_iso_duration(value: &str) -> Option<f64> {
  let caps = ISO_DURATION.captures(value.trim())?;
  let part = |i: usize| {
    caps
      .get(i)
      .and_then(|m| m.as_str().parse::<f64>().ok())
      .unwrap_or(0.0)
  };
  let total = part(1) * 86_400.0 + part(2) * 3_600.0 + part(3) * 60.0 + part(4);
  (total > 0.0).then_some(total)
}

fn html_unescape(value: &str) -> String {
  value
    .replace("&amp;", "&")
    .replace("&quot;", "\"")
    .replace("&#x27;", "'")
    .replace("&#39;", "'")
    .replace("&lt;", "<")
    .replace("&gt;", ">")
}

/// The URL yt-dlp should download. The `#.mp4` fragment is never sent to the
/// server; it only gives yt-dlp's generic extractor a safe file extension
/// (Snapchat's own `.IRZXSOY` suffix is rejected as unsafe).
/// The CDN query string (`?mo=…`) isn't needed and would hide the fragment
/// from yt-dlp's extension check, so it's dropped.
pub fn ytdlp_media_url(media: &SnapMedia) -> String {
  let base = media.media_url.split(['?', '#']).next().unwrap_or_default();
  format!("{base}#.mp4")
}

/// yt-dlp args that put the real title and id on the generic download.
pub fn ytdlp_metadata_args(media: &SnapMedia) -> Vec<String> {
  replace_metadata_args(&media.title, &media.id)
}

/// `--replace-in-metadata` args that set `title` and `id` on a generic
/// (direct media URL) download. Shared with the Tumblr module.
pub fn replace_metadata_args(title: &str, id: &str) -> Vec<String> {
  let escape = |value: &str| {
    value
      .split_whitespace()
      .collect::<Vec<_>>()
      .join(" ")
      .replace('\\', "\\\\")
  };
  vec![
    "--replace-in-metadata".into(),
    "title".into(),
    "(?s).+".into(),
    escape(title),
    "--replace-in-metadata".into(),
    "id".into(),
    "(?s).+".into(),
    escape(id),
  ]
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::models::ParsedMedia;

  const SPOTLIGHT_HTML: &str = r#"<html><head>
<meta property="og:video" content="https://cf-st.sc-cdn.net/d/OGKEY.27.IRZXSOY?mo=x&amp;uc=46"/>
<script type="application/ld+json">{"@context":"https://schema.org","@type":"BreadcrumbList","itemListElement":[]}</script>
<script type="application/ld+json">{"@context":"https://schema.org","@type":"VideoObject","url":"https://www.snapchat.com/@chicken.nuqqetz/spotlight/W7_ABC","name":"El's Cozy Room","thumbnailUrl":"https://cf-st.sc-cdn.net/d/egxZ65jZKZcjT9orWwZzg.256.IRZXSOY?mo=a","creator":{"@type":"Person","name":"el","alternateName":"chicken.nuqqetz"},"width":540,"height":960,"contentUrl":"https://cf-st.sc-cdn.net/d/egxZ65jZKZcjT9orWwZzg.27.IRZXSOY?mo=GmMa%3D&uc=46","duration":"PT8S","encodingFormat":"video/mp4"}</script>
</head></html>"#;

  fn story_html(snaps: &str) -> String {
    format!(
      r#"<script id="__NEXT_DATA__" type="application/json">{{"props":{{"pageProps":{{"userProfile":{{"$case":"publicProfileInfo","publicProfileInfo":{{"username":"bluecollarpuggy","title":"Levi Spalding"}}}},"story":{{"snapList":{snaps}}}}}}}}}</script>"#
    )
  }

  #[test]
  fn detects_snapchat_urls() {
    assert!(is_snapchat_url(
      "https://www.snapchat.com/spotlight/W7_EDlXW"
    ));
    assert!(is_snapchat_url("https://snapchat.com/@user"));
    assert!(is_snapchat_url("https://t.snapchat.com/abc"));
    assert!(is_snapchat_url(
      "https://cf-st.sc-cdn.net/d/abc.1034.IRZXSOY"
    ));
    assert!(!is_snapchat_url("https://notsnapchat.com/x"));
    assert!(!is_snapchat_url(
      "https://www.youtube.com/watch?v=snapchat.com"
    ));
  }

  #[test]
  fn swaps_to_no_watermark_variant() {
    assert_eq!(
      no_watermark_variant(
        "https://cf-st.sc-cdn.net/d/egxZ65jZKZcjT9orWwZzg.27.IRZXSOY?mo=Gm%3D&uc=46"
      ),
      Some("https://cf-st.sc-cdn.net/d/egxZ65jZKZcjT9orWwZzg.1034.IRZXSOY".into())
    );
    assert_eq!(
      no_watermark_variant("https://cf-st.sc-cdn.net/d/egx.1034.IRZXSOY?mo=a"),
      None
    );
    assert_eq!(no_watermark_variant("https://example.com/video.mp4"), None);
  }

  #[test]
  fn parses_spotlight_json_ld() {
    let page = parse_page(SPOTLIGHT_HTML, "https://www.snapchat.com/spotlight/W7_ABC").unwrap();
    let SnapPage::Single(media) = page else {
      panic!("expected single");
    };
    assert_eq!(media.id, "egxZ65jZKZcjT9orWwZzg");
    assert_eq!(media.title, "El's Cozy Room");
    assert_eq!(media.duration, Some(8.0));
    assert_eq!(media.uploader.as_deref(), Some("el"));
    assert_eq!(media.uploader_id.as_deref(), Some("chicken.nuqqetz"));
    assert_eq!(
      media.page_url,
      "https://www.snapchat.com/@chicken.nuqqetz/spotlight/W7_ABC"
    );
    assert!(media.media_url.contains("egxZ65jZKZcjT9orWwZzg.27.IRZXSOY"));
    assert!(media.thumbnail.unwrap().contains(".256.IRZXSOY"));
  }

  #[test]
  fn falls_back_to_og_video_and_next_f() {
    let html = r#"<meta property="og:video" content="https://cf-st.sc-cdn.net/d/OGKEY.27.IRZXSOY?mo=x&amp;uc=46"/>"#;
    let SnapPage::Single(media) = parse_page(html, "https://www.snapchat.com/spotlight/X").unwrap()
    else {
      panic!("expected single");
    };
    assert_eq!(
      media.media_url,
      "https://cf-st.sc-cdn.net/d/OGKEY.27.IRZXSOY?mo=x&uc=46"
    );
    assert_eq!(media.title, "Snapchat Spotlight");

    let html = r#"<script>self.__next_f.push([1,"{\"thumbnailUrl\":\"x\",\"videoUrl\":\"https://cf-st.sc-cdn.net/d/NFKEY.27.IRZXSOY?mo=Gm%3D&uc=46\",\"transcriptUrl\":\"$u\"}"])</script>"#;
    let SnapPage::Single(media) = parse_page(html, "https://www.snapchat.com/spotlight/X").unwrap()
    else {
      panic!("expected single");
    };
    assert_eq!(
      media.media_url,
      "https://cf-st.sc-cdn.net/d/NFKEY.27.IRZXSOY?mo=Gm%3D&uc=46"
    );
  }

  #[test]
  fn parses_public_story_videos_only() {
    let html = story_html(
      r#"[{"snapMediaType":0,"snapUrls":{"mediaUrl":"https://cf-st.sc-cdn.net/d/IMG.1023.IRZXSOY?mo=a"}},
          {"snapMediaType":1,"snapUrls":{"mediaUrl":"https://cf-st.sc-cdn.net/d/VID1.1034.IRZXSOY?mo=b","mediaPreviewUrl":{"value":"https://cf-st.sc-cdn.net/d/VID1.256.IRZXSOY"}}},
          {"snapMediaType":1,"snapUrls":{"mediaUrl":"https://cf-st.sc-cdn.net/d/VID2.1034.IRZXSOY?mo=c"}}]"#,
    );
    let SnapPage::Story { items, title, .. } =
      parse_page(&html, "https://www.snapchat.com/@bluecollarpuggy").unwrap()
    else {
      panic!("expected story");
    };
    assert_eq!(title, "Levi Spalding (@bluecollarpuggy) story");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, "VID1");
    assert_eq!(items[0].title, "Levi Spalding (@bluecollarpuggy) story 1");
    assert_eq!(
      items[0].thumbnail.as_deref(),
      Some("https://cf-st.sc-cdn.net/d/VID1.256.IRZXSOY")
    );
    assert_eq!(items[1].id, "VID2");
  }

  #[test]
  fn story_without_videos_is_an_error() {
    let html = story_html(
      r#"[{"snapMediaType":0,"snapUrls":{"mediaUrl":"https://cf-st.sc-cdn.net/d/IMG.1023.IRZXSOY"}}]"#,
    );
    assert!(parse_page(&html, "https://www.snapchat.com/@someone").is_err());
  }

  #[test]
  fn parsed_media_matches_ytdlp_shapes() {
    let SnapPage::Single(media) =
      parse_page(SPOTLIGHT_HTML, "https://www.snapchat.com/spotlight/W7_ABC").unwrap()
    else {
      panic!("expected single");
    };
    let ParsedMedia::Single(single) =
      parsed_media(&SnapPage::Single(media.clone()), "id-1".into()).unwrap()
    else {
      panic!("expected single media");
    };
    assert_eq!(single.id, "id-1");
    assert_eq!(single.title.as_deref(), Some("El's Cozy Room"));
    assert_eq!(single.duration, Some(8.0));
    assert_eq!(single.extractor.as_deref(), Some("Snapchat"));
    assert_eq!(single.url.as_deref(), Some(media.page_url.as_str()));

    let html = story_html(
      r#"[{"snapMediaType":1,"snapUrls":{"mediaUrl":"https://cf-st.sc-cdn.net/d/VID1.1034.IRZXSOY"}},{"snapMediaType":1,"snapUrls":{"mediaUrl":"https://cf-st.sc-cdn.net/d/VID2.1034.IRZXSOY"}}]"#,
    );
    let story = parse_page(&html, "https://www.snapchat.com/@bluecollarpuggy").unwrap();
    let ParsedMedia::Playlist(playlist) = parsed_media(&story, "id-2".into()).unwrap() else {
      panic!("expected playlist");
    };
    assert_eq!(playlist.entries.len(), 2);
    assert_eq!(
      playlist.entries[1].video_url,
      "https://cf-st.sc-cdn.net/d/VID2.1034.IRZXSOY"
    );
  }

  #[test]
  fn ytdlp_args_escape_title() {
    let media = SnapMedia {
      title: "A\\1 b\nc".into(),
      ..bare_cdn_media("https://cf-st.sc-cdn.net/d/KEY.1034.IRZXSOY?mo=Gl0%3D&uc=75")
    };
    assert_eq!(
      ytdlp_media_url(&media),
      "https://cf-st.sc-cdn.net/d/KEY.1034.IRZXSOY#.mp4"
    );
    let args = ytdlp_metadata_args(&media);
    assert_eq!(args[3], "A\\\\1 b c");
    assert_eq!(args[7], "KEY");
  }

  #[test]
  fn parses_iso_durations() {
    assert_eq!(parse_iso_duration("PT8S"), Some(8.0));
    assert_eq!(parse_iso_duration("PT1M2.5S"), Some(62.5));
    assert_eq!(parse_iso_duration("PT1H"), Some(3600.0));
    assert_eq!(parse_iso_duration("bogus"), None);
  }
}
