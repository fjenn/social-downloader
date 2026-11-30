# Social Downloader

Save videos from the web. Paste a link, get the file.

Social Downloader is a free, open-source desktop video downloader by [opena.tech](https://opena.tech). Best quality by default, MP4 whenever the streams allow, audio-only with one toggle. Public content only: no accounts, no cookies, no ads.

**Works with** YouTube (incl. Shorts), TikTok, Instagram, X, Facebook, LinkedIn, Snapchat Spotlight, Pinterest, Bluesky, Vimeo, Twitch, SoundCloud, and most sites [yt-dlp](https://github.com/yt-dlp/yt-dlp) supports.

**Platforms:** macOS (universal), Windows x64, Linux x64.

## Download

Get the latest version from [opena.tech](https://opena.tech) or the [releases page](https://github.com/fjenn/social-downloader/releases/latest). The app updates itself silently after that.

- **macOS:** universal DMG (Apple Silicon + Intel), signed with an Apple Developer ID and notarized by Apple.
- **Windows:** x64 installer.
- **Linux:** x86_64 AppImage (`chmod +x`, then run).

Every automatic update is verified against the project's updater signing key before it installs.

## Code signing policy

macOS builds are signed and notarized by the maintainer (Isaac Labs, Inc.). Windows code signing is planned via [SignPath Foundation](https://signpath.org); once active: free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

- Committers and reviewers: [fjenn](https://github.com/fjenn)
- Approvers: [fjenn](https://github.com/fjenn)
- Release builds are made only from this repository's tagged source.

**Privacy:** the app sends no telemetry. It only connects to the sites you paste links from, to GitHub to check for updates, and to download its engine (yt-dlp, ffmpeg, deno).

## Develop

```sh
npm install
npx tauri dev
```

Checks: `npm run lint`, `npm run build`, `npm run test:unit`, and in `src-tauri/`: `cargo clippy --all-targets -- -D warnings`, `cargo test`. Releases: [docs/RELEASE.md](docs/RELEASE.md).

## Credits and license

Social Downloader is a fork of [Open Video Downloader](https://github.com/jely2002/youtube-dl-gui) by Jelle Glebbeek and contributors, and is licensed under the [GNU AGPL-3.0](LICENSE) like the original. Downloads are powered by yt-dlp, ffmpeg and deno.
