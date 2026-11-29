# Releasing Social Downloader

## One-time setup
1. Create the GitHub repo (owner approval), push `main`.
2. Set the Mac secrets from this Mac (Developer ID identity in the login keychain, App Store Connect `.p8` on the Desktop):
   `scripts/set-ci-secrets.sh <owner>/<repo>`
   It sets `MACOS_CERTIFICATE`, `MACOS_CERTIFICATE_PASSWORD`, `APPLE_API_KEY`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID`. Allow the keychain prompt. Without them the DMG is built unsigned (the workflow warns).
3. Repo Settings, Actions: allow workflows with read/write token (the release job uses `contents: write`).

## Release candidate
1. Set `version` in `src-tauri/tauri.conf.json` (and `package.json`, `Cargo.toml`) to `X.Y.Z`.
2. `git tag vX.Y.Z-rc.1 && git push origin vX.Y.Z-rc.1`
3. `release.yml` builds Mac universal DMG (signed + notarized), Windows x64 NSIS (unsigned), Linux AppImage and creates a **draft prerelease** with `SHA256SUMS.txt`.
4. Install each file, check it, then publish the draft by hand.

## Release
Same with tag `vX.Y.Z` (must equal the conf version, else the run fails). Check the draft, publish it, mark it latest.

Assets: `Social-Downloader-<ver>-mac-universal.dmg`, `Social-Downloader-<ver>-windows-x64-setup.exe`, `Social-Downloader-<ver>-linux-x86_64.AppImage` (`<ver>` includes `-rc.N`).

Dry run: Actions, Release, Run workflow (no tag) builds artifacts only. `ci.yml` runs lint, vue-tsc, vitest, cargo fmt/clippy/test on PRs and `main`.

Notes: sidecars come from `scripts/fetch-sidecars.sh <triple>` when present (see docs/research/PACKAGING.md). Untested until the first real run.

## Local release + auto-updates (current path)
Actions can't run, so releases are built on this Mac, all three platforms in parallel:

`scripts/release.sh X.Y.Z [--publish fjenn/social-downloader]` (`--only mac,windows,linux` to limit)

- Bumps the version (tauri.conf.json, package.json, Cargo.toml) and builds the frontend once.
- macOS: universal app signed + notarized, `.app.tar.gz` + `.sig`, DMG notarized + stapled (`../target`).
- Windows: NSIS setup `.exe` + `.sig` via cargo-xwin (`../target-win`; installer unsigned).
- Linux: AppImage via Docker (`../target-linux`): `scripts/docker/linux-cross.Dockerfile` (arm64) cross-compiles to x86_64 and lays out the AppDir, `linux-bundle.Dockerfile` (amd64) runs `linuxdeploy.sh`; the AppImage is then signed with `tauri signer sign`. Images and the `sd-cargo`/`sd-tauricache` volumes are created on demand; `docker rmi sd-linux-cross sd-linux-bundle; docker volume rm sd-cargo sd-tauricache` afterwards.
- Verifies every updater signature against the pubkey (`scripts/verify-updater-sig.ts`), writes `latest.json` (darwin-aarch64 + darwin-x86_64 -> universal `.app.tar.gz`, windows-x86_64 -> setup `.exe`, linux-x86_64 -> `.AppImage`) and `SHA256SUMS.txt` into `../release/X.Y.Z/`.
- `--publish` creates/updates release `vX.Y.Z` with `gh`, uploads everything, marks it latest. Commit the version bump.

Self-updater: installed apps poll `plugins.updater.endpoints` in tauri.conf.json (`.../releases/latest/download/latest.json`, the only place the URL lives) at launch and every 4 h, then download, verify and install silently. macOS/Linux replace the bundle/AppImage in place and relaunch once idle (no jobs or tool installs, window unfocused, checked twice 30 s apart); Windows runs the NSIS installer in quiet mode when idle (it relaunches the app) or on quit. Errors and a missing feed are only logged; the next launch shows "Updated to vX.Y.Z". The newest release must always be the `latest` GitHub release and carry `latest.json`, or updates stop.

Updater signing key: `~/.config/social-downloader/updater.key` + `updater.key.password` (never in the repo; back them up: losing the key means installed apps can never update again). The public key is in tauri.conf.json.

Local updater test: `--config <override.json> --no-notarize --out <dir> --base-url http://localhost:<port>` with an override that points `plugins.updater.endpoints` at the local server and sets `dangerousInsecureTransportProtocol: true` (test override only, never committed).
