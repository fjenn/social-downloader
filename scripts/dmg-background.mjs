// Renders the macOS DMG window background (1x + 2x, merged into a HiDPI TIFF).
// Usage: node scripts/dmg-background.mjs  → src-tauri/dmg/background.tiff
import { execFileSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import sharp from 'sharp';
import * as si from 'simple-icons';

const W = 660, H = 420;
const OUT = 'src-tauri/dmg';
mkdirSync(OUT, { recursive: true });

// Faint platform logos scattered around the edges (x, y, size, rotation).
const logos = [
  [si.siYoutube, 40, 34, 46, -12], [si.siInstagram, 300, 22, 34, 8],
  [si.siTiktok, 560, 40, 42, 14], [si.siX, 600, 300, 34, -8],
  [si.siSnapchat, 28, 300, 40, 10], [si.siFacebook, 190, 350, 30, -6],
  [si.siPinterest, 455, 352, 30, 12], [si.siVimeo, 150, 40, 28, 18],
  [si.siTwitch, 440, 30, 28, -14], 
  [si.siSoundcloud, 610, 175, 32, 6], [si.siYoutube, 20, 170, 28, 16],
];
const logoSvg = logos.map(([icon, x, y, s, r]) => {
  const color = icon === si.siSnapchat ? '#F2C200' : `#${icon.hex}`;
  return `<g transform="translate(${x} ${y}) rotate(${r} ${s / 2} ${s / 2}) scale(${s / 24})" opacity="0.13"><path d="${icon.path}" fill="${color}"/></g>`;
}).join('');

const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#FBFAF7"/><stop offset="1" stop-color="#ECEEF3"/>
    </linearGradient>
    <radialGradient id="glow" cx="0.5" cy="0.47" r="0.5">
      <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.95"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="${W}" height="${H}" fill="url(#bg)"/>
  ${logoSvg}
  <ellipse cx="330" cy="200" rx="300" ry="150" fill="url(#glow)"/>
  <text x="330" y="78" text-anchor="middle" font-family="-apple-system, 'SF Pro Display', 'Helvetica Neue', sans-serif" font-size="22" font-weight="600" fill="#111110">Install Social Downloader</text>
  <text x="330" y="104" text-anchor="middle" font-family="-apple-system, 'SF Pro Text', 'Helvetica Neue', sans-serif" font-size="13.5" fill="#6B6B70">Drag the app into your Applications folder</text>
  <path d="M264 214 C 302 182, 354 180, 390 208" fill="none" stroke="#111110" stroke-width="4.5" stroke-linecap="round" stroke-dasharray="0.1 11"/>
  <path d="M393.4 197.7 L398 214 L381 213.1" fill="none" stroke="#111110" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"/>
  <text x="330" y="372" text-anchor="middle" font-family="-apple-system, 'SF Pro Text', 'Helvetica Neue', sans-serif" font-size="11.5" fill="#9A9AA0">Free &amp; open source · opena.tech</text>
</svg>`;

await sharp(Buffer.from(svg), { density: 72 }).png().toFile(`${OUT}/bg.png`);
await sharp(Buffer.from(svg), { density: 144 }).png().toFile(`${OUT}/bg@2x.png`);
execFileSync('tiffutil', ['-cathidpicheck', `${OUT}/bg.png`, `${OUT}/bg@2x.png`, '-out', `${OUT}/background.tiff`]);

// Installer (volume) icon: inverted tile, arrow dropping into a tray, so it reads as "the installer", not the app.
const iconSvg = `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="body" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#F4F5F7"/><stop offset="0.55" stop-color="#D9DBE0"/><stop offset="1" stop-color="#B9BCC3"/></linearGradient>
    <linearGradient id="top" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#E6E7EB"/></linearGradient>
    <filter id="sh" x="-10%" y="-10%" width="120%" height="140%"><feDropShadow dx="0" dy="18" stdDeviation="22" flood-color="#000" flood-opacity="0.28"/></filter>
  </defs>
  <g filter="url(#sh)">
    <rect x="92" y="300" width="840" height="470" rx="70" fill="url(#body)" stroke="#9EA1A9" stroke-width="5"/>
    <rect x="92" y="300" width="840" height="150" rx="70" fill="url(#top)"/>
    <rect x="92" y="400" width="840" height="50" fill="url(#top)"/>
    <line x1="120" y1="450" x2="904" y2="450" stroke="#A7AAB2" stroke-width="4"/>
  </g>
  <circle cx="842" cy="690" r="16" fill="#3DDC84"/>
  <g transform="translate(382 500) scale(0.254)">
    <rect x="0" y="0" width="1024" height="1024" rx="230" fill="#111110"/>
    <path d="M512 196v344m0 0-136-136m136 136 136-136M348 644h328" fill="none" stroke="#fff" stroke-width="80" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
</svg>`;
const set = `${OUT}/volume.iconset`;
mkdirSync(set, { recursive: true });
for (const s of [16, 32, 128, 256, 512]) {
  await sharp(Buffer.from(iconSvg), { density: 72 * s / 1024 * 1 }).resize(s, s).png().toFile(`${set}/icon_${s}x${s}.png`);
  await sharp(Buffer.from(iconSvg), { density: 72 * s * 2 / 1024 }).resize(s * 2, s * 2).png().toFile(`${set}/icon_${s}x${s}@2x.png`);
}
execFileSync('iconutil', ['-c', 'icns', set, '-o', `${OUT}/volume.icns`]);
await sharp(Buffer.from(iconSvg)).resize(512, 512).png().toFile(`${OUT}/volume-preview.png`);
console.log(`wrote ${OUT}/background.tiff + volume.icns`);
