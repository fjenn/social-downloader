import { describe, expect, it } from 'vitest';
import { checkLink, detectPlatform, genericSite, platforms, sites } from '../../src/helpers/platforms';

describe('platform detection', () => {
  it.each([
    ['https://www.youtube.com/watch?v=abc', 'youtube'],
    ['https://youtu.be/abc', 'youtube'],
    ['https://youtube.com/shorts/abc', 'youtube'],
    ['https://vm.tiktok.com/xyz/', 'tiktok'],
    ['https://www.instagram.com/reel/abc/', 'instagram'],
    ['https://twitter.com/u/status/1', 'x'],
    ['https://x.com/u/status/1', 'x'],
    ['https://fb.watch/abc/', 'facebook'],
    ['https://www.linkedin.com/posts/abc', 'linkedin'],
    ['https://www.snapchat.com/spotlight/abc', 'snapchat'],
    ['https://pin.it/abc', 'pinterest'],
    ['https://www.pinterest.co.uk/pin/123/', 'pinterest'],
    ['https://bsky.app/profile/a/post/b', 'bluesky'],
    ['https://player.vimeo.com/video/1', 'vimeo'],
    ['https://clips.twitch.tv/abc', 'twitch'],
    ['https://on.soundcloud.com/abc', 'soundcloud'],
    ['youtube.com/watch?v=abc', 'youtube'],
  ])('detects %s', (url, id) => {
    expect(detectPlatform(url)?.id).toBe(id);
  });

  it('does not match look-alike hosts', () => {
    expect(detectPlatform('https://notyoutube.com/watch')).toBeUndefined();
    expect(detectPlatform('https://example.com/x.com')).toBeUndefined();
  });

  it('lists the twelve v1 platforms', () => {
    expect(platforms).toHaveLength(12);
  });
});

describe('checkLink', () => {
  it('flags empty, invalid and unsupported input', () => {
    expect(checkLink('  ').kind).toBe('empty');
    expect(checkLink('hello world').kind).toBe('invalid');
    expect(checkLink('ftp://example.com/file').kind).toBe('invalid');
    expect(checkLink('https://www.reddit.com/r/videos/1')).toEqual({ kind: 'unsupported', site: 'Reddit' });
  });

  it('accepts links without a scheme and unknown sites', () => {
    const result = checkLink('youtu.be/abc');
    expect(result.kind).toBe('ok');
    if (result.kind === 'ok') {
      expect(result.url).toBe('https://youtu.be/abc');
      expect(result.platform?.id).toBe('youtube');
    }
    expect(checkLink('https://example.com/video').kind).toBe('ok');
  });
});

describe('other supported sites', () => {
  it('recognises sites from the yt-dlp list with name and icon', () => {
    const tumblr = detectPlatform('https://someblog.tumblr.com/post/123/video');
    expect(tumblr?.name).toBe('Tumblr');
    expect(tumblr?.icon).not.toBe('');
    expect(detectPlatform('https://www.dailymotion.com/video/x8abc')?.name).toBe('Dailymotion');
  });

  it('falls back to a globe for sites without a brand icon', () => {
    const site = detectPlatform('https://streamable.com/abc');
    expect(site?.name).toBe('Streamable');
    expect(site?.icon).toBe('');
  });

  it('hides the brand of adult sites but still recognises them', () => {
    expect(sites.some(site => site.adult)).toBe(true);
    expect(detectPlatform('https://www.pornhub.com/view_video.php?viewkey=x')).toBe(genericSite);
  });

  it('keeps the main platforms first and excludes login-only sites', () => {
    expect(detectPlatform('https://www.youtube.com/watch?v=abc')?.id).toBe('youtube');
    expect(sites.find(site => site.domains.includes('reddit.com'))).toBeUndefined();
    expect(sites.find(site => site.domains.includes('youtube.com'))).toBeUndefined();
    expect(detectPlatform('https://notatumblr.com/post/1')).toBeUndefined();
  });

  it('lists each site once', () => {
    const names = sites.map(site => site.name.toLowerCase());
    expect(new Set(names).size).toBe(names.length);
    expect(sites.length).toBeGreaterThan(500);
  });
});
