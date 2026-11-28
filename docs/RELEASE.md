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
