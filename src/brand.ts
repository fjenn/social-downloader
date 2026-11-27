import tauriConfig from '../src-tauri/tauri.conf.json';

/**
 * Single source of truth for branding. The product name comes from
 * `productName` in src-tauri/tauri.conf.json, so a rename touches that file
 * (plus the window title next to it) and nothing else.
 */
export const BRAND = {
  name: tauriConfig.productName,
  website: 'https://opena.tech',
  upstream: {
    name: 'Open Video Downloader',
    author: 'Jelle Glebbeek and contributors',
    url: 'https://github.com/jely2002/youtube-dl-gui',
  },
  license: 'AGPL-3.0',
} as const;
