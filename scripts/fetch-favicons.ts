/**
 * Builds src/assets/favicons/: one WebP sprite with every site's favicon (64x64 cells)
 * plus an index, so the app shows real site icons without contacting any site at runtime.
 *
 *   npm run favicons:fetch            (reuses .cache/favicons from an earlier run)
 *   npm run favicons:fetch -- --fresh (re-download everything)
 *
 * Dev-time only. For each site it reads the homepage's <link rel="icon"|"apple-touch-icon">
 * tags, falls back to /favicon.ico, and normalises the best icon to a 64x64 PNG (ICO via
 * sharp-ico, SVG/PNG/JPEG/WebP/GIF via sharp). Sites that fail keep the neutral globe.
 * Delete .cache/favicons when done; it only holds the processed 64px PNGs.
 */
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';
import { sharpsFromIco, type ImageData as IcoImage } from 'sharp-ico';

interface SiteEntry { name: string; domains: string[]; adult?: true }

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const sitesFile = join(root, 'src/data/sites.json');
const outDir = join(root, 'src/assets/favicons');
const cacheDir = join(root, '.cache/favicons');

const SIZE = 64;
/** Each cell has a transparent gutter so scaled-down neighbours never bleed into each other. */
const PAD = 4;
const CELL = SIZE + PAD * 2;
const COLS = 32;
const CONCURRENCY = 16;
const TIMEOUT_MS = 10_000;
const MAX_BYTES = 1_500_000;
/** A generic desktop-browser UA: many sites reject unknown clients. No personal details. */
const USER_AGENT = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36';

const fresh = process.argv.includes('--fresh');
if (fresh) rmSync(cacheDir, { recursive: true, force: true });
mkdirSync(cacheDir, { recursive: true });
mkdirSync(outDir, { recursive: true });

const sites = (JSON.parse(readFileSync(sitesFile, 'utf8')) as { sites: SiteEntry[] }).sites;

const ccSecondLevel = new Set(['co', 'com', 'net', 'org', 'gov', 'ac', 'edu', 'or', 'ne', 'go', 'gob', 'gv', 'mil', 'nic', 'in']);
const norm = (value: string) => value.toLowerCase().replace(/[^a-z0-9]/g, '');

/** The primary domain first, unless another one clearly carries the site's name. */
function candidateDomains(site: SiteEntry): string[] {
  const usable = site.domains.filter((domain) => {
    const labels = domain.split('.');
    return !(labels.length === 2 && ccSecondLevel.has(labels[0]));
  });
  const name = norm(site.name);
  const named = usable.find(domain => norm(domain.split('.')[0]) === name)
    ?? usable.find(domain => name.length > 2 && norm(domain.split('.')[0]).includes(name));
  return [...new Set([named, ...usable].filter((domain): domain is string => !!domain))].slice(0, 3);
}

async function get(url: string, accept: string): Promise<{ body: Buffer; type: string; url: string } | null> {
  try {
    const response = await fetch(url, {
      headers: { 'User-Agent': USER_AGENT, 'Accept': accept, 'Accept-Language': 'en' },
      redirect: 'follow',
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    if (!response.ok || !response.body) return null;
    const chunks: Buffer[] = [];
    let size = 0;
    for await (const chunk of response.body) {
      size += chunk.length;
      if (size > MAX_BYTES) break;
      chunks.push(Buffer.from(chunk));
    }
    return { body: Buffer.concat(chunks), type: response.headers.get('content-type') ?? '', url: response.url };
  } catch {
    return null;
  }
}

function attr(tag: string, name: string): string | undefined {
  const match = new RegExp(`\\s${name}\\s*=\\s*(?:"([^"]*)"|'([^']*)'|([^\\s>]+))`, 'i').exec(tag);
  return match ? (match[1] ?? match[2] ?? match[3]).trim() : undefined;
}

const decodeEntities = (value: string) => value.replace(/&amp;/g, '&').replace(/&#x2F;/gi, '/').replace(/&#47;/g, '/');

/** Icon links from the homepage, best first (largest up to 256px; SVG counts as 256). */
function iconLinks(html: string, base: string): string[] {
  const baseHref = /<base\b[^>]*>/i.exec(html)?.[0];
  let pageBase = base;
  if (baseHref && attr(baseHref, 'href')) {
    try {
      pageBase = new URL(decodeEntities(attr(baseHref, 'href')!), base).href;
    } catch { /* keep the page URL */ }
  }
  const found: { url: string; score: number }[] = [];
  for (const [tag] of html.matchAll(/<link\b[^>]*>/gi)) {
    const rel = (attr(tag, 'rel') ?? '').toLowerCase().split(/\s+/);
    const href = attr(tag, 'href');
    if (!href || !(rel.includes('icon') || rel.some(item => item.startsWith('apple-touch-icon')))) continue;
    if (rel.includes('mask-icon')) continue;
    let url: string;
    try {
      url = new URL(decodeEntities(href), pageBase).href;
    } catch {
      continue;
    }
    if (!/^(https?|data):/.test(url)) continue;
    const sizes = (attr(tag, 'sizes') ?? '').toLowerCase();
    const isSvg = /svg/.test(attr(tag, 'type') ?? '') || /\.svg(\?|$)/i.test(url) || sizes === 'any';
    const declared = Math.max(0, ...[...sizes.matchAll(/(\d+)x\d+/g)].map(match => Number(match[1])));
    const size = isSvg ? 256 : declared || (rel.some(item => item.startsWith('apple-touch-icon')) ? 180 : 32);
    found.push({ url, score: Math.min(size, 256) + (size >= SIZE ? 1000 : 0) });
  }
  return [...new Map(found.sort((a, b) => b.score - a.score).map(item => [item.url, item])).keys()];
}

function fromDataUrl(url: string): Buffer | null {
  const match = /^data:[^,]*?(;base64)?,(.*)$/s.exec(url);
  if (!match) return null;
  return match[1] ? Buffer.from(match[2], 'base64') : Buffer.from(decodeURIComponent(match[2]));
}

/** Any icon format to a 64x64 PNG, or null when it is not a usable image. */
async function normalise(body: Buffer): Promise<Buffer | null> {
  if (body.length < 16) return null;
  try {
    let image: sharp.Sharp;
    const head = body.subarray(0, 512).toString('latin1').trimStart().toLowerCase();
    if (body.readUInt32LE(0) === 0x00010000) {
      const frames = sharpsFromIco(body, undefined, true) as IcoImage[];
      const best = frames.sort((a, b) => b.width * (b.bpp || 32) - a.width * (a.bpp || 32))[0];
      if (!best?.image) return null;
      image = best.image;
    } else if (head.startsWith('<!doctype html') || head.startsWith('<html')) {
      return null;
    } else {
      const isSvg = head.includes('<svg');
      image = sharp(body, { density: isSvg ? 384 : 72, animated: false });
    }
    const meta = await image.metadata();
    if (!meta.width || !meta.height || Math.min(meta.width, meta.height) < 16) return null;
    const png = await image
      .ensureAlpha()
      .resize(SIZE, SIZE, { fit: 'contain', background: { r: 0, g: 0, b: 0, alpha: 0 }, kernel: 'lanczos3' })
      .png()
      .toBuffer();
    const stats = await sharp(png).stats();
    const alpha = stats.channels[3];
    if (!alpha || alpha.max < 16) return null;
    if (stats.channels.slice(0, 3).every(channel => channel.stdev < 1) && alpha.stdev < 1) return null;
    return png;
  } catch {
    return null;
  }
}

async function fetchIcon(site: SiteEntry): Promise<Buffer | null> {
  for (const domain of candidateDomains(site)) {
    for (const origin of [`https://${domain}`, `https://www.${domain}`]) {
      const page = await get(`${origin}/`, 'text/html,application/xhtml+xml');
      const tried = new Set<string>();
      const links = page && /html|^$/.test(page.type) ? iconLinks(page.body.toString('utf8'), page.url) : [];
      const fallbackOrigin = page ? new URL(page.url).origin : origin;
      for (const url of [...links.slice(0, 4), `${fallbackOrigin}/favicon.ico`, `${origin}/favicon.ico`]) {
        if (tried.has(url)) continue;
        tried.add(url);
        const body = url.startsWith('data:') ? fromDataUrl(url) : (await get(url, 'image/*,*/*;q=0.8'))?.body;
        const png = body && await normalise(body);
        if (png) return png;
      }
      if (page) break;
    }
  }
  return null;
}

const cacheFile = (site: SiteEntry) => join(cacheDir, `${encodeURIComponent(site.name.toLowerCase())}.png`);
const missFile = join(cacheDir, 'misses.json');
const misses = new Set<string>(!fresh && existsSync(missFile) ? JSON.parse(readFileSync(missFile, 'utf8')) as string[] : []);
const retryMisses = process.argv.includes('--retry');

let done = 0;
const queue = [...sites];
async function worker() {
  for (let site = queue.shift(); site; site = queue.shift()) {
    const file = cacheFile(site);
    if (!existsSync(file) && (retryMisses || !misses.has(site.name))) {
      const png = await fetchIcon(site);
      if (png) {
        writeFileSync(file, png);
        misses.delete(site.name);
      } else {
        misses.add(site.name);
      }
    }
    done++;
    if (done % 50 === 0) console.log(`${done}/${sites.length}`);
  }
}
await Promise.all(Array.from({ length: CONCURRENCY }, worker));
writeFileSync(missFile, JSON.stringify([...misses].sort()));

/**
 * Opaque: the border is (nearly) fully solid, so the icon fills its tile.
 * Light: a transparent icon drawn almost entirely in white, which needs a dark tile.
 */
async function classify(png: Buffer): Promise<{ opaque: boolean; light: boolean }> {
  const { data } = await sharp(png).raw().toBuffer({ resolveWithObject: true });
  let solid = 0;
  let total = 0;
  for (let i = 0; i < SIZE; i++) {
    for (const [x, y] of [[i, 0], [i, SIZE - 1], [0, i], [SIZE - 1, i]]) {
      total++;
      if (data[(y * SIZE + x) * 4 + 3] >= 250) solid++;
    }
  }
  let weight = 0;
  let luma = 0;
  for (let i = 0; i < data.length; i += 4) {
    const a = data[i + 3] / 255;
    weight += a;
    luma += a * (0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2]);
  }
  const opaque = solid / total > 0.95;
  return { opaque, light: !opaque && weight > 0 && luma / weight > 225 };
}

const present = sites.filter(site => existsSync(cacheFile(site)));
const icons: Record<string, number> = {};
const opaque: number[] = [];
const light: number[] = [];
const composites: sharp.OverlayOptions[] = [];
for (const [index, site] of present.entries()) {
  const png = readFileSync(cacheFile(site));
  icons[site.name.toLowerCase()] = index;
  const kind = await classify(png);
  if (kind.opaque) opaque.push(index);
  if (kind.light) light.push(index);
  composites.push({ input: png, left: (index % COLS) * CELL + PAD, top: Math.floor(index / COLS) * CELL + PAD });
}
const rows = Math.max(1, Math.ceil(present.length / COLS));
const sheet = sharp({ create: { width: COLS * CELL, height: rows * CELL, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } })
  .composite(composites)
  .png();
const raw = await sheet.toBuffer();
const webp = await sharp(raw).webp({ quality: 88, alphaQuality: 90, effort: 6, smartSubsample: true }).toBuffer();
writeFileSync(join(outDir, 'sprite.webp'), webp);
// One entry per line keeps diffs readable and matches the repo's JSON lint style.
const list = (values: number[]) => `[${values.join(', ')}]`;
const iconLines = Object.entries(icons).map(([name, index]) => `    ${JSON.stringify(name)}: ${index}`).join(',\n');
writeFileSync(join(outDir, 'index.json'), `{
  "size": ${SIZE},
  "pad": ${PAD},
  "cols": ${COLS},
  "rows": ${rows},
  "opaque": ${list(opaque)},
  "light": ${list(light)},
  "icons": {
${iconLines}
  }
}
`);

const rate = ((present.length / sites.length) * 100).toFixed(1);
console.log(`favicons: ${present.length}/${sites.length} (${rate}%), sprite ${(webp.length / 1024).toFixed(0)} KB`);
