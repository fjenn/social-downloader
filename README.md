# Social Downloader

Save videos from the web. Paste a link, get the file.

Social Downloader is a free, open-source desktop video downloader by [opena.tech](https://opena.tech). Best quality by default, MP4 whenever the streams allow, audio-only with one toggle. Public content only: no accounts, no cookies, no ads.

**Works with** YouTube (incl. Shorts), TikTok, Instagram, X, Facebook, LinkedIn, Snapchat Spotlight, Pinterest, Bluesky, Vimeo, Twitch, SoundCloud, and most sites [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports.

**Platforms:** macOS (universal), Windows x64, Linux x64.

## Develop

```sh
npm install
npx tauri dev
```

Checks: `npm run lint`, `npm run build`, `npm run test:unit`, and in `src-tauri/`: `cargo clippy --all-targets -- -D warnings`, `cargo test`. Releases: [docs/RELEASE.md](docs/RELEASE.md).

## Credits and license

Social Downloader is a fork of [Open Video Downloader](https://github.com/jely2002/youtube-dl-gui) by Jelle Glebbeek and contributors, and is licensed under the [GNU AGPL-3.0](LICENSE) like the original. Downloads are powered by yt-dlp, ffmpeg and deno.
