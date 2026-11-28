/**
 * Builds src/data/sites.json: every site yt-dlp can download without an account,
 * one entry per site, with simple-icons marks where a brand icon exists.
 *
 *   npm run sites:gen            (uses the Python behind `yt-dlp` on PATH)
 *   YTDLP_PYTHON=/path/python npm run sites:gen
 */
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as simpleIcons from 'simple-icons';

interface RawTest { url: string; onlyMatching: boolean; skip: string | null; ageLimit: number | null }
interface RawExtractor {
  name: string;
  className: string;
  desc: string | null;
  working: boolean;
  netrc: string | null;
  ageLimit: number | null;
  patterns: string[];
  tests: RawTest[];
}

export interface SiteEntry {
  name: string;
  domains: string[];
  adult?: true;
  icon?: string;
  color?: string;
}

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const outFile = join(root, 'src/data/sites.json');

// The 12 home-screen platforms are handled in src/helpers/platforms.ts.
const mainDomains = [
  'youtube.com', 'youtu.be', 'youtube-nocookie.com', 'tiktok.com', 'instagram.com', 'instagr.am',
  'x.com', 'twitter.com', 'facebook.com', 'fb.watch', 'fb.com', 'linkedin.com', 'lnkd.in',
  'snapchat.com', 'pinterest.com', 'pin.it', 'bsky.app', 'vimeo.com', 'twitch.tv', 'soundcloud.com',
];

/** Sites that need an account (or are otherwise login-walled) for anything useful. */
const loginOnly = new Set([
  'reddit', 'threads', 'patreon', 'onlyfans', 'fansly', 'crunchyroll', 'funimation', 'hidive',
  'netflix', 'disneyplus', 'hbomax', 'hulu', 'peacocktv', 'paramountplus', 'primevideo',
  'udemy', 'linkedinlearning', 'lynda', 'pluralsight', 'skillshare', 'masterclass',
  'platzi', 'egghead', 'frontendmasters', 'safari', 'oreilly', 'packtpub', 'cybrary', 'boosty',
  'zoom', 'microsoftstream', 'sharepoint', 'onedrive', 'box', 'vrt', 'wwe', 'dazn',
  'roosterteeth', 'curiositystream', 'nebula', 'floatplane', 'dropout', 'gaia',
  'iprima', 'viki', 'wetv', 'shahid', 'stv', 'canalplus', 'mycanal', 'molotov', 'zattoo',
]);

/** yt-dlp's "known unsupported" stubs (DRM, piracy, liability): their domains never count as supported. */
const stubClasses = /^Known\w+IE$/;

/** Brand overrides where yt-dlp's age_limit tests over-report (e.g. a single mature clip). */
const notAdult = new Set(['goodgame', 'kick', 'mave', 'niconico', 'niconicochannelplus', 'ondemandkorea', 'newgrounds', 'pr0gramm', 'cda', 'vevo', 'mxplayer', 'picarto', 'yandexvideo', 'yandex', 'adultswim', 'paramountpressexpress']);

/** Simple-icons whose slug collides with an unrelated site of the same name. */
const iconMismatch = new Set(['bt', 'glide', 'fathom', 'mocha']);

const adultWords = /porn|xxx|sex|hentai|xvideo|xhamster|xnxx|spankbang|redtube|youjizz|chaturbate|stripchat|camsoda|bongacam|cam4|eporner|tnaflix|empflix|nuvid|drtuber|slutload|beeg|rule34|nsfw|erotic|eroprofile|erocast|nude|milf|kink|fap|lewd|tube8|youporn|motherless|thisvid|redgifs|iwara|murrtube|hellporno|alphaporno|zenporn|sunporno|txxx|fux|4tube|peekvids|playvids|nonktube|noodlemagazine|lovehome|toypics|myvidster|manyvids|camtube|camwhores|cammodels|xbabe|xfileshare|vporn|hclips|hotmovs|upornia|voyeur|hardcore|boobs|tits|nubile|naked|soundgasm|scrolller|playboy|penthouse|brazzers|bangbros|realitykings|xtube|keezmovies|extremetube|mofosex|spankwire|sexu|pornerbros|pornoxo|pornotube|porntop|pornflip|pornbox|pornovoisines|aznude|xxxymovies|behindkink|moviefap|cumshot|gay|lesbian|fetish|bdsm|onlyfans|fansly|xmovies|xstream|camgirl|livejasmin|myfreecams|streamate/i;

const ccSecondLevel = new Set(['co', 'com', 'net', 'org', 'gov', 'ac', 'edu', 'or', 'ne', 'go', 'gob', 'gv', 'mil', 'nic', 'in']);
/** Shared hosts/CDNs: keep the full hostname so one site never claims the whole service. */
const sharedHosts = new Set([
  'blogspot.com', 'wordpress.com', 'github.io', 'cloudfront.net', 'amazonaws.com', 'akamaized.net',
  'akamaihd.net', 'googleapis.com', 'appspot.com', 'herokuapp.com', 'azurewebsites.net', 'azureedge.net',
  'fastly.net', 'edgesuite.net', 'edgekey.net', 'llnwd.net', 'b-cdn.net', 'cdn77.org', 'imgix.net',
  'googleusercontent.com', 'storage.googleapis.com', 'netlify.app', 'vercel.app', 'pages.dev',
  'workers.dev', 'ampproject.org', 'google.com', 'example.com', 'localhost',
]);
const fileExts = new Set(['js', 'ts', 'py', 'md', 'gz', 'id', 'ws', 'mp', 'pl', 'sh', 'rb', 'hd', 'sd']);
const gTlds = new Set(['com', 'net', 'org', 'info', 'tv', 'io', 'biz', 'edu', 'gov', 'mobi', 'asia', 'name', 'pro', 'xxx', 'porn', 'sex', 'adult', 'cam', 'tube', 'video', 'live', 'media', 'news', 'online', 'site', 'club', 'xyz', 'app', 'dev', 'fun', 'one', 'top', 'world', 'space', 'today', 'life', 'studio', 'art', 'music', 'radio', 'film', 'movie', 'show', 'games', 'blog', 'cloud', 'store', 'shop', 'tech', 'social', 'moe', 'ninja', 'rocks', 'lol', 'wtf', 'zone', 'network', 'center', 'church', 'academy', 'events', 'agency', 'global', 'digital', 'stream', 'watch', 'audio', 'press', 'website', 'icu', 'vip', 'ink', 'cafe', 'city', 'land', 'link', 'red', 'blue', 'pink', 'black', 'guru', 'tokyo', 'nyc', 'london', 'berlin', 'wien', 'paris', 'koeln', 'swiss', 'scot', 'eus', 'cat', 'gal', 'bzh', 'quebec', 'museum', 'aero', 'coop', 'jobs', 'travel', 'tel', 'int', 'gay', 'party', 'team', 'work', 'systems', 'solutions', 'company', 'email', 'chat', 'plus', 'run', 'page', 'new', 'how', 'bot', 'ai', 'gg']);

function isDomain(host: string): boolean {
  const labels = host.split('.');
  if (labels.length < 2 || labels.some(label => !/^[a-z0-9-]+$/.test(label) || label.startsWith('-'))) return false;
  const tld = labels.at(-1)!;
  if (/\d/.test(tld)) return false;
  if (tld.length === 2) return !fileExts.has(tld);
  return gTlds.has(tld);
}

function registrable(host: string): string {
  host = host.toLowerCase().replace(/\.$/, '');
  const labels = host.split('.');
  for (let i = 1; i < labels.length - 1; i++) {
    if (sharedHosts.has(labels.slice(i).join('.'))) return host.replace(/^www\./, '');
  }
  const tld = labels.at(-1)!;
  const sld = labels.at(-2) ?? '';
  const take = tld.length === 2 && ccSecondLevel.has(sld) && labels.length >= 3 ? 3 : 2;
  return labels.slice(-take).join('.');
}

function hostsFromPattern(pattern: string): string[] {
  const text = pattern.toLowerCase().replace(/\\\./g, '.').replace(/\\-/g, '-');
  const found = text.match(/(?<![\w-])(?:[a-z0-9][a-z0-9-]*\.)+[a-z]{2,}(?![\w-])/g) ?? [];
  return found.map(host => host.replace(/^www\./, '')).filter(isDomain);
}

function hostFromUrl(url: string): string | undefined {
  try {
    const parsed = new URL(url);
    if (!/^https?:$/.test(parsed.protocol)) return undefined;
    const host = parsed.hostname.toLowerCase();
    return isDomain(host) ? host : undefined;
  } catch {
    return undefined;
  }
}

const isMain = (domain: string) => mainDomains.some(main => domain === main || domain.endsWith(`.${main}`))
  || /(^|\.)pinterest\.[a-z.]{2,6}$/.test(domain);

const key = (value: string) => value.toLowerCase().replace(/[^a-z0-9]/g, '');

function findPython(): string {
  if (process.env.YTDLP_PYTHON) return process.env.YTDLP_PYTHON;
  const ytDlp = execFileSync('sh', ['-c', 'command -v yt-dlp'], { encoding: 'utf8' }).trim();
  const shebang = readFileSync(ytDlp, 'utf8').split('\n', 1)[0];
  if (!shebang.startsWith('#!')) throw new Error(`${ytDlp} is not a Python script; set YTDLP_PYTHON`);
  return shebang.slice(2).trim();
}

const raw = JSON.parse(execFileSync(findPython(), ['-I', join(root, 'scripts/dump-extractors.py')], {
  encoding: 'utf8',
  maxBuffer: 256 * 1024 * 1024,
  stdio: ['ignore', 'pipe', 'ignore'],
})) as { version: string; extractors: RawExtractor[] };

const loginWords = /log ?in|sign ?in|account|subscri|premium|cookie|paid|authenticat|members? only|purchase|credentials/i;

function isLoginOnly(ex: RawExtractor): boolean {
  if (ex.desc && /requires? (cookies|login|an account|authentication|subscription)/i.test(ex.desc)) return true;
  const real = ex.tests.filter(test => !test.onlyMatching);
  if (real.length > 0 && real.every(test => test.skip && loginWords.test(test.skip))) return true;
  return false;
}

function isAdultExtractor(ex: RawExtractor): boolean {
  if (adultWords.test(ex.name) || adultWords.test(ex.className)) return true;
  if ((ex.ageLimit ?? 0) < 18) return false;
  const rated = ex.tests.filter(test => typeof test.ageLimit === 'number');
  if (rated.length === 0) return true;
  return rated.filter(test => (test.ageLimit ?? 0) >= 18).length / rated.length > 0.5;
}

interface Group {
  keys: Set<string>;
  names: string[];
  descs: string[];
  extractors: RawExtractor[];
  domainCounts: Map<string, number>;
  hosts: Set<string>;
  primary?: string;
}

const groups = new Map<string, Group>();
let brokenCount = 0;
const excluded: { name: string; reason: 'broken' | 'login' | 'main' }[] = [];

const stubDomains = new Set<string>();
for (const ex of raw.extractors.filter(item => stubClasses.test(item.className))) {
  for (const test of ex.tests) {
    const host = hostFromUrl(test.url);
    if (host) stubDomains.add(registrable(host));
  }
}

for (const ex of raw.extractors) {
  if (stubClasses.test(ex.className)) continue;
  const httpPatterns = ex.patterns.filter(pattern => /https?|\/\//.test(pattern));
  if (httpPatterns.length === 0) continue;
  const groupKey = key(ex.name.split(':')[0]);
  if (!groupKey) continue;
  let group = groups.get(groupKey);
  if (!group) {
    group = { keys: new Set([groupKey]), names: [], descs: [], extractors: [], domainCounts: new Map(), hosts: new Set() };
    groups.set(groupKey, group);
  }
  group.extractors.push(ex);
  group.names.push(ex.name);
  if (ex.desc) group.descs.push(ex.desc);
  const add = (host: string, weight: number) => {
    const domain = registrable(host);
    if (!isDomain(domain) || stubDomains.has(domain)) return;
    group.domainCounts.set(domain, (group.domainCounts.get(domain) ?? 0) + weight);
    group.hosts.add(host.replace(/^www\./, ''));
  };
  for (const test of ex.tests) {
    const host = hostFromUrl(test.url);
    if (host) add(host, 2);
  }
  for (const pattern of httpPatterns) {
    for (const host of hostsFromPattern(pattern)) add(host, 1);
  }
}

// Primary domain = most referenced domain of the group.
for (const group of groups.values()) {
  const sorted = [...group.domainCounts.entries()].sort((a, b) => b[1] - a[1] || a[0].length - b[0].length);
  group.primary = sorted[0]?.[0];
}

function absorb(into: Group, group: Group) {
  for (const k of group.keys) into.keys.add(k);
  into.names.push(...group.names);
  into.descs.push(...group.descs);
  into.extractors.push(...group.extractors);
  for (const [domain, count] of group.domainCounts) into.domainCounts.set(domain, (into.domainCounts.get(domain) ?? 0) + count);
  for (const host of group.hosts) into.hosts.add(host);
}

// Merge per-feature extractors into their site:
// same primary domain ("XHamster" + "XHamsterEmbed"), a key extending another key on a shared
// domain ("Weibo" + "WeiboUser"), or a group named after its domain ("BBC" + "bbc.co.uk").
const byPrimary = new Map<string, Group>();
const ordered = [...groups.entries()].filter(([, group]) => group.primary).sort((a, b) => a[0].length - b[0].length);
for (const [groupKey, group] of ordered) {
  const label = key(group.primary!.split('.')[0]);
  const target = byPrimary.get(group.primary!)
    ?? [...byPrimary.values()].find(other => [...other.keys].some(k => k.length >= 3 && groupKey.startsWith(k))
      && [...group.domainCounts.keys()].some(domain => other.domainCounts.has(domain)))
    ?? (groupKey === key(group.primary!) ? [...byPrimary.values()].find(other => other.keys.has(label)) : undefined);
  if (target) absorb(target, group);
  else byPrimary.set(group.primary!, group);
}

interface IconData { title: string; slug: string; hex: string; path: string }
const iconIndex = new Map<string, IconData>();
for (const icon of Object.values(simpleIcons) as unknown as IconData[]) {
  if (!icon || typeof icon !== 'object' || !icon.slug) continue;
  iconIndex.set(icon.slug, icon);
  if (!iconIndex.has(key(icon.title))) iconIndex.set(key(icon.title), icon);
}

const featureSuffix = /(?<=[a-z0-9])(?:VOD|Vod|Embed|Embeds|Episode|Series|Article|Playlist|Clip|User|Album|Asset|Catalog|Topic|Course|Intl)$/;

function displayName(group: Group, icon?: IconData): string {
  if (icon) return icon.title;
  const bases = group.names.map(name => name.split(':')[0]);
  const candidates = bases.filter((name, i) => !group.names[i].includes(':')).sort((a, b) => a.length - b.length);
  let name = candidates[0] ?? bases.sort((a, b) => a.length - b.length)[0];
  for (let stripped = name.replace(featureSuffix, ''); stripped !== name && stripped.length >= 3; stripped = name.replace(featureSuffix, '')) {
    name = stripped;
  }
  const recased = group.descs.find(d => key(d) === key(name) && d !== d.toLowerCase());
  if (recased) return recased;
  if (name === name.toLowerCase() && !name.includes('.')) name = name.charAt(0).toUpperCase() + name.slice(1);
  return name;
}

// Domains claimed by several sites go to the site whose primary domain it is, else the strongest claim.
const claims = new Map<string, { group: Group; weight: number; primary: boolean }>();
for (const group of byPrimary.values()) {
  for (const [domain, weight] of group.domainCounts) {
    const primary = domain === group.primary;
    const current = claims.get(domain);
    if (!current || (primary && !current.primary) || (primary === current.primary && weight > current.weight)) {
      claims.set(domain, { group, weight, primary });
    }
  }
}

const sites: SiteEntry[] = [];
for (const group of byPrimary.values()) {
  const primary = group.primary!;
  const label = key(primary.split('.')[0]);
  const working = group.extractors.filter(ex => ex.working);
  const fallbackName = displayName(group);
  if (isMain(primary)) {
    excluded.push({ name: fallbackName, reason: 'main' });
    continue;
  }
  if (working.length === 0) {
    brokenCount++;
    excluded.push({ name: fallbackName, reason: 'broken' });
    continue;
  }
  const loginGroup = loginOnly.has(label) || loginOnly.has(key(fallbackName))
    || working.every(isLoginOnly);
  if (loginGroup) {
    excluded.push({ name: fallbackName, reason: 'login' });
    continue;
  }
  // Self-hosted software (PeerTube, Nitter, ...) lists many instances: match exact hosts there.
  const instanceBased = group.domainCounts.size > 15;
  const domains = (instanceBased
    ? [...group.hosts].filter(host => !isMain(host) && !stubDomains.has(registrable(host)))
    : [...group.domainCounts.keys()].filter(domain => claims.get(domain)?.group === group && !isMain(domain) && !sharedHosts.has(domain)))
    .sort((a, b) => (a === primary ? -1 : b === primary ? 1 : a.localeCompare(b)));
  if (domains.length === 0) continue;

  const brandKeys = new Set([...group.keys, label]);
  const flagged = working.filter(isAdultExtractor).length;
  const adult = ![...brandKeys].some(k => notAdult.has(k))
    && (adultWords.test(primary) || flagged * 2 >= working.length);

  let icon: IconData | undefined;
  if (!adult) {
    for (const k of [...group.keys, key(fallbackName)]) {
      const candidate = iconIndex.get(k);
      if (candidate && !iconMismatch.has(candidate.slug) && candidate.slug.length >= 3 && (candidate.slug === label || key(candidate.title) === label)) {
        icon = candidate;
        break;
      }
    }
  }
  const entry: SiteEntry = { name: displayName(group, icon), domains };
  if (adult) entry.adult = true;
  if (icon) {
    entry.icon = icon.path;
    entry.color = `#${icon.hex}`;
  }
  sites.push(entry);
}

// Same display name = same site (e.g. Mediasite instances, Amazon store + reviews).
const byName = new Map<string, SiteEntry>();
for (const site of sites.splice(0)) {
  const existing = byName.get(key(site.name));
  if (!existing) {
    byName.set(key(site.name), site);
    sites.push(site);
  } else {
    existing.domains.push(...site.domains.filter(domain => !existing.domains.includes(domain)));
  }
}

sites.sort((a, b) => a.name.localeCompare(b.name, 'en', { sensitivity: 'base' }));

mkdirSync(dirname(outFile), { recursive: true });
writeFileSync(outFile, `${JSON.stringify({ source: `yt-dlp ${raw.version}`, sites }, null, 0)
  .replace(/\},\{/g, '},\n{')}\n`);

const adultCount = sites.filter(site => site.adult).length;
const loginCount = excluded.filter(item => item.reason === 'login').length;
console.log(`yt-dlp ${raw.version}: ${sites.length} sites (${adultCount} adult, ${sites.filter(s => s.icon).length} with icons); excluded ${loginCount} login-only, ${brokenCount} broken`);
if (process.argv.includes('--verbose')) {
  console.log(excluded.filter(item => item.reason !== 'broken').map(item => `${item.reason}: ${item.name}`).join('\n'));
}
