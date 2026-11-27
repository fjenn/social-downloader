import {
  siBluesky,
  siFacebook,
  siInstagram,
  siPinterest,
  siSnapchat,
  siSoundcloud,
  siTiktok,
  siTwitch,
  siVimeo,
  siX,
  siYoutube,
} from 'simple-icons';

export type PlatformId
  = | 'youtube'
    | 'tiktok'
    | 'instagram'
    | 'x'
    | 'facebook'
    | 'linkedin'
    | 'snapchat'
    | 'pinterest'
    | 'bluesky'
    | 'vimeo'
    | 'twitch'
    | 'soundcloud';

export interface Platform {
  id: PlatformId;
  name: string;
  /** Registrable domains (suffix match on the hostname). */
  domains: string[];
  example: string;
  /** 24x24 SVG path. */
  icon: string;
  color: string;
  /** Icon path relies on the even-odd fill rule for its cut-outs. */
  evenOdd?: boolean;
}

// simple-icons dropped LinkedIn on the brand's request; a plain "in" mark stands in.
const linkedinPath = 'M3 3h18v18H3V3zm4.2 7.2v7.3h2.4v-7.3H7.2zm1.2-3.9a1.4 1.4 0 1 0 0 2.8 1.4 1.4 0 0 0 0-2.8zm3.2 3.9v7.3H14v-3.8c0-1 .2-2 1.5-2s1.3 1.2 1.3 2.1v3.7h2.4v-4.2c0-2.1-.5-3.6-2.9-3.6-1.2 0-1.9.6-2.3 1.2v-1h-2.4z';

export const platforms: Platform[] = [
  { id: 'youtube', name: 'YouTube', domains: ['youtube.com', 'youtu.be', 'youtube-nocookie.com'], example: 'https://www.youtube.com/watch?v=…', icon: siYoutube.path, color: `#${siYoutube.hex}` },
  { id: 'tiktok', name: 'TikTok', domains: ['tiktok.com'], example: 'https://www.tiktok.com/@user/video/…', icon: siTiktok.path, color: `#${siTiktok.hex}` },
  { id: 'instagram', name: 'Instagram', domains: ['instagram.com', 'instagr.am'], example: 'https://www.instagram.com/reel/…', icon: siInstagram.path, color: `#${siInstagram.hex}` },
  { id: 'x', name: 'X', domains: ['x.com', 'twitter.com'], example: 'https://x.com/user/status/…', icon: siX.path, color: `#${siX.hex}` },
  { id: 'facebook', name: 'Facebook', domains: ['facebook.com', 'fb.watch', 'fb.com'], example: 'https://www.facebook.com/watch?v=…', icon: siFacebook.path, color: `#${siFacebook.hex}` },
  { id: 'linkedin', name: 'LinkedIn', domains: ['linkedin.com', 'lnkd.in'], example: 'https://www.linkedin.com/posts/…', icon: linkedinPath, color: '#0A66C2', evenOdd: true },
  { id: 'snapchat', name: 'Snapchat', domains: ['snapchat.com'], example: 'https://www.snapchat.com/spotlight/…', icon: siSnapchat.path, color: `#${siSnapchat.hex}` },
  { id: 'pinterest', name: 'Pinterest', domains: ['pinterest.com', 'pin.it'], example: 'https://www.pinterest.com/pin/…', icon: siPinterest.path, color: `#${siPinterest.hex}` },
  { id: 'bluesky', name: 'Bluesky', domains: ['bsky.app'], example: 'https://bsky.app/profile/…/post/…', icon: siBluesky.path, color: `#${siBluesky.hex}` },
  { id: 'vimeo', name: 'Vimeo', domains: ['vimeo.com'], example: 'https://vimeo.com/…', icon: siVimeo.path, color: `#${siVimeo.hex}` },
  { id: 'twitch', name: 'Twitch', domains: ['twitch.tv'], example: 'https://www.twitch.tv/videos/…', icon: siTwitch.path, color: `#${siTwitch.hex}` },
  { id: 'soundcloud', name: 'SoundCloud', domains: ['soundcloud.com'], example: 'https://soundcloud.com/artist/track', icon: siSoundcloud.path, color: `#${siSoundcloud.hex}` },
];

/** Sites people commonly try that no anonymous engine handles yet. */
const knownUnsupported: Record<string, string> = {
  'reddit.com': 'Reddit',
  'redd.it': 'Reddit',
  'threads.net': 'Threads',
  'threads.com': 'Threads',
};

export type LinkCheck
  = | { kind: 'empty' }
    | { kind: 'invalid' }
    | { kind: 'unsupported'; site: string }
    | { kind: 'ok'; url: string; platform?: Platform };

function matchesDomain(host: string, domain: string): boolean {
  return host === domain || host.endsWith(`.${domain}`);
}

/** Pinterest uses many country domains (pinterest.co.uk, pinterest.de, ...). */
function isPinterestCountryDomain(host: string): boolean {
  return /(^|\.)pinterest\.[a-z.]{2,6}$/.test(host);
}

export function parseLink(input: string): URL | null {
  const trimmed = input.trim();
  if (!trimmed) return null;
  const withScheme = /^[a-z][a-z0-9+.-]*:\/\//i.test(trimmed) ? trimmed : `https://${trimmed}`;
  try {
    const url = new URL(withScheme);
    if (!/^https?:$/.test(url.protocol)) return null;
    if (!url.hostname.includes('.') || /\s/.test(trimmed)) return null;
    return url;
  } catch {
    return null;
  }
}

export function detectPlatform(input: string): Platform | undefined {
  const url = parseLink(input);
  if (!url) return undefined;
  const host = url.hostname.toLowerCase();
  return platforms.find(platform =>
    platform.domains.some(domain => matchesDomain(host, domain))
    || (platform.id === 'pinterest' && isPinterestCountryDomain(host)),
  );
}

export function checkLink(input: string): LinkCheck {
  if (!input.trim()) return { kind: 'empty' };
  const url = parseLink(input);
  if (!url) return { kind: 'invalid' };
  const host = url.hostname.toLowerCase();
  const unsupported = Object.entries(knownUnsupported).find(([domain]) => matchesDomain(host, domain));
  if (unsupported) return { kind: 'unsupported', site: unsupported[1] };
  return { kind: 'ok', url: url.toString(), platform: detectPlatform(input) };
}

export function findPlatform(id: string | undefined): Platform | undefined {
  return platforms.find(platform => platform.id === id);
}
