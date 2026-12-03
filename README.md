<p align="center">
  <img src="docs/readme/icon.png" width="96" height="96" alt="Social Downloader icon">
</p>

<h1 align="center">Social Downloader</h1>

<p align="center">
  Paste a link, get the video. Free and open source,<br>
  for Mac, Windows and Linux. No ads, no account.
</p>

<p align="center">
  <a href="https://github.com/fjenn/social-downloader/releases/latest"><img src="https://img.shields.io/github/v/release/fjenn/social-downloader?style=flat-square&label=release&labelColor=3a3a38&color=111110" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-111110?style=flat-square&labelColor=3a3a38" alt="License: AGPL-3.0"></a>
  <img src="https://img.shields.io/badge/macOS_·_Windows_·_Linux-111110?style=flat-square&labelColor=3a3a38&label=platform" alt="Platforms: macOS, Windows, Linux">
</p>

<p align="center">
  <img src="docs/readme/hero.png" alt="Social Downloader on the Mac: a pasted YouTube link ready to download, and the downloads list in dark mode" width="900">
</p>

<p align="center">
  <a href="https://opena.tech/download/social-downloader?p=mac"><img src="docs/readme/download-mac.png" alt="Download for Mac" height="66"></a>
  <a href="https://opena.tech/download/social-downloader?p=windows"><img src="docs/readme/download-windows.png" alt="Download for Windows" height="66"></a>
  <a href="https://opena.tech/download/social-downloader?p=linux"><img src="docs/readme/download-linux.png" alt="Download for Linux" height="66"></a>
</p>

<p align="center">
  <sub>Mac: one app for Apple silicon and Intel, signed and notarized. &nbsp;·&nbsp; Updates itself.
  &nbsp;·&nbsp; <a href="https://opena.tech/social-downloader">Website</a>
  &nbsp;·&nbsp; <a href="https://github.com/fjenn/social-downloader/releases/latest">All files</a>
  &nbsp;·&nbsp; <a href="https://github.com/fjenn/social-downloader/issues">Report a bug</a></sub>
</p>

<br>

## What it does

- **Paste a link, press Download.** The site is detected for you.
- **Best quality by default**, up to 4K and 60 fps, saved as MP4 whenever the site allows.
- **Audio only** with one switch.
- **Whole playlists** in one go.
- **Your downloads list** remembers every file; open it or show it in its folder.
- **Light and dark**, following your system.
- **No ads, no account, no tracking.** Public videos only.

**Works with** YouTube (and Shorts), TikTok, Instagram, X, Facebook, LinkedIn, Snapchat Spotlight,
Pinterest, Bluesky, Vimeo, Twitch and SoundCloud, plus 800+ more sites listed in the app.

<details>
<summary><b>More screens</b></summary>
<br>
<p align="center">
  <img src="docs/readme/screens.png" alt="Settings, and a link ready to download in dark mode" width="900">
</p>
</details>

<p align="center"><sub>Screenshots use made-up videos: the titles and pictures are not real.</sub></p>

## Install

- **Mac** (macOS 10.15 or later): open the DMG and drag Social Downloader to Applications.
- **Windows** (10 and 11, x64): run the installer. It is not code-signed yet, so SmartScreen may say
  "Windows protected your PC": choose **More info**, then **Run anyway**.
- **Linux** (x86_64): make the AppImage executable (`chmod +x Social-Downloader-*.AppImage`) and run it.

Every update is checked against the project's signing key before it installs. Each release lists
`SHA256SUMS.txt` to check a download by hand.

## Privacy

The app sends no telemetry. It connects only to the sites you paste links from, to GitHub to check
for updates, and to download its engine (yt-dlp, ffmpeg and deno) on first start.

## Code signing policy

Mac builds are signed and notarized by the maintainer (Isaac Labs, Inc.). Windows code signing is
planned via [SignPath Foundation](https://signpath.org); once active: free code signing provided by
[SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

- Committers and reviewers: [fjenn](https://github.com/fjenn)
- Approvers: [fjenn](https://github.com/fjenn)
- Release builds are made only from this repository's tagged source.

## Build from source

```sh
npm install
npx tauri dev
```

Checks: `npm run lint`, `npm run build`, `npm run test:unit`, and in `src-tauri/`:
`cargo clippy --all-targets -- -D warnings`, `cargo test`. Releases: [docs/RELEASE.md](docs/RELEASE.md).

## Credits and license

Social Downloader is a fork of [Open Video Downloader](https://github.com/jely2002/youtube-dl-gui)
by Jelle Glebbeek and contributors, and is licensed under the [GNU AGPL-3.0](LICENSE) like the
original. Downloads are powered by [yt-dlp](https://github.com/yt-dlp/yt-dlp),
[ffmpeg](https://ffmpeg.org) and [deno](https://deno.com). Made by [opena.tech](https://opena.tech).
