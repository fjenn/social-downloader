#!/usr/bin/env bash
# Builds a full Social Downloader release with self-updater artifacts, on this Mac:
#   macOS universal (signed + notarized .app.tar.gz + stapled DMG), Windows x64 NSIS
#   (cargo-xwin) and Linux x86_64 AppImage (Docker cross build), one latest.json.
#
#   scripts/release.sh <version> [--publish <owner/repo>]
#
# Options:
#   --only <list>       comma list of mac,windows,linux (default: all three)
#   --config <file>     extra `tauri build --config` override (e.g. a local test endpoint)
#   --out <dir>         output dir (default: ../release/<version> next to the repo)
#   --base-url <url>    download base for latest.json (default: GitHub release of <repo>)
#   --no-notarize       sign only; skip app + DMG notarization
#
# Needs: updater key in ~/.config/social-downloader/ (updater.key, updater.key.password),
# Developer ID identity in the keychain, the App Store Connect key, cargo-xwin + makensis,
# Docker Desktop. Other files already in the out dir are kept.
set -euo pipefail

usage() { sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'; exit 1; }

VERSION="${1:-}"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || usage
shift

PUBLISH_REPO=""
EXTRA_CONFIG=""
OUT_DIR=""
BASE_URL=""
NOTARIZE=1
ONLY="mac,windows,linux"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --publish) PUBLISH_REPO="${2:?}"; shift 2 ;;
    --only) ONLY="${2:?}"; shift 2 ;;
    --config) EXTRA_CONFIG="$(cd "$(dirname "${2:?}")" && pwd)/$(basename "$2")"; shift 2 ;;
    --out) OUT_DIR="${2:?}"; shift 2 ;;
    --base-url) BASE_URL="${2:?}"; shift 2 ;;
    --no-notarize) NOTARIZE=0; shift ;;
    *) usage ;;
  esac
done
want() { [[ ",$ONLY," == *",$1,"* ]]; }

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(dirname "$ROOT")"
cd "$ROOT"
CONF="src-tauri/tauri.conf.json"

# Repo that serves the release files: --publish target, else the one in the updater endpoint.
ENDPOINT="$(node -e "console.log(require('./$CONF').plugins.updater.endpoints[0])")"
REPO="${PUBLISH_REPO:-$(sed -E 's#https://github.com/([^/]+/[^/]+)/.*#\1#' <<<"$ENDPOINT")}"
TAG="v$VERSION"
BASE_URL="${BASE_URL:-https://github.com/$REPO/releases/download/$TAG}"
OUT_DIR="${OUT_DIR:-$WORK/release/$VERSION}"
mkdir -p "$OUT_DIR"
OUT_DIR="$(cd "$OUT_DIR" && pwd)"
LOGS="$(mktemp -d)"

MAC_TARGET="${CARGO_TARGET_DIR:-$WORK/target}"
WIN_TARGET="$WORK/target-win"
LINUX_TARGET="$WORK/target-linux"
unset CARGO_TARGET_DIR

export APPLE_SIGNING_IDENTITY="${APPLE_SIGNING_IDENTITY:-Developer ID Application: Finn Jennen (446XT9839S)}"
API_KEY="${APPLE_API_KEY:-7PZNWV77XH}"
API_ISSUER="${APPLE_API_ISSUER:-b11fd488-c7c8-4f94-8020-65d06f1415a8}"
API_KEY_PATH="${APPLE_API_KEY_PATH:-$HOME/Desktop/AuthKey_$API_KEY.p8}"
unset APPLE_API_KEY APPLE_API_ISSUER APPLE_API_KEY_PATH
if [[ $NOTARIZE == 1 ]] && want mac; then
  [[ -f "$API_KEY_PATH" ]] || { echo "missing $API_KEY_PATH" >&2; exit 1; }
fi

KEY_DIR="$HOME/.config/social-downloader"
[[ -f "$KEY_DIR/updater.key" && -f "$KEY_DIR/updater.key.password" ]] || {
  echo "missing updater key in $KEY_DIR" >&2; exit 1; }
TAURI_SIGNING_PRIVATE_KEY="$(cat "$KEY_DIR/updater.key")"
TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$(cat "$KEY_DIR/updater.key.password")"
export TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD

echo "==> version $VERSION"
node - "$VERSION" <<'EOF'
const fs = require('fs');
const v = process.argv[2];
const conf = 'src-tauri/tauri.conf.json';
fs.writeFileSync(conf, fs.readFileSync(conf, 'utf8').replace(/("version":\s*")[^"]+(")/, `$1${v}$2`));
const cargo = 'src-tauri/Cargo.toml';
fs.writeFileSync(cargo, fs.readFileSync(cargo, 'utf8').replace(/^(version\s*=\s*")[^"]+(")/m, `$1${v}$2`));
EOF
npm version "$VERSION" --no-git-tag-version --allow-same-version >/dev/null

echo "==> frontend + licenses (once for all platforms)"
npm run build >"$LOGS/frontend.log" 2>&1 && npm run licenses >>"$LOGS/frontend.log" 2>&1 || {
  tail -30 "$LOGS/frontend.log"; exit 1; }

# The platform builds below run in parallel and reuse the frontend built above.
CFG=(--config '{"build":{"beforeBuildCommand":""}}')
[[ -n "$EXTRA_CONFIG" ]] && CFG+=(--config "$EXTRA_CONFIG")

build_mac() {
  local env=(CARGO_TARGET_DIR="$MAC_TARGET")
  [[ $NOTARIZE == 1 ]] && env+=(APPLE_API_KEY="$API_KEY" APPLE_API_ISSUER="$API_ISSUER" APPLE_API_KEY_PATH="$API_KEY_PATH")
  env "${env[@]}" npx tauri build --target universal-apple-darwin --bundles app,dmg "${CFG[@]}"
  local bundle="$MAC_TARGET/universal-apple-darwin/release/bundle" name="Social-Downloader-$VERSION-mac-universal"
  # Styled installer (background, arrow, own volume icon) instead of Tauri's plain DMG.
  CREATE_DMG="$bundle/dmg/bundle_dmg.sh" "$ROOT/scripts/make-dmg.sh" "$bundle/macos/Social Downloader.app" "$OUT_DIR/$name.dmg"
  cp "$bundle/macos/Social Downloader.app.tar.gz" "$OUT_DIR/$name.app.tar.gz"
  cp "$bundle/macos/Social Downloader.app.tar.gz.sig" "$OUT_DIR/$name.app.tar.gz.sig"
  if [[ $NOTARIZE == 1 ]]; then
    xcrun notarytool submit "$OUT_DIR/$name.dmg" --key "$API_KEY_PATH" --key-id "$API_KEY" \
      --issuer "$API_ISSUER" --wait
    xcrun stapler staple "$OUT_DIR/$name.dmg"
    xcrun stapler validate "$OUT_DIR/$name.dmg"
  fi
}

build_windows() {
  CARGO_TARGET_DIR="$WIN_TARGET" npx tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc \
    --bundles nsis "${CFG[@]}"
  local nsis="$WIN_TARGET/x86_64-pc-windows-msvc/release/bundle/nsis" name="Social-Downloader-$VERSION-windows-x64-setup.exe"
  cp "$nsis/Social Downloader_${VERSION}_x64-setup.exe" "$OUT_DIR/$name"
  cp "$nsis/Social Downloader_${VERSION}_x64-setup.exe.sig" "$OUT_DIR/$name.sig"
}

build_linux() {
  local dockerfiles="$ROOT/scripts/docker"
  docker image inspect sd-linux-cross >/dev/null 2>&1 ||
    docker build --platform linux/arm64 -t sd-linux-cross -f "$dockerfiles/linux-cross.Dockerfile" "$dockerfiles"
  docker image inspect sd-linux-bundle >/dev/null 2>&1 ||
    docker build --platform linux/amd64 -t sd-linux-bundle -f "$dockerfiles/linux-bundle.Dockerfile" "$dockerfiles"
  local appdir="$LINUX_TARGET/x86_64-unknown-linux-gnu/release/bundle/appimage"
  rm -rf "$appdir"
  local extra=() mounts=()
  if [[ -n "$EXTRA_CONFIG" ]]; then
    mounts=(-v "$EXTRA_CONFIG:/extra-config.json:ro"); extra=(--config /extra-config.json)
  fi
  # 1. arm64 container cross-compiles and lays out the AppDir. Its own linuxdeploy step
  #    can't run (x86_64 tool), so a failing exit here is expected; the AppDir is checked.
  docker run --rm --platform linux/arm64 -v "$ROOT:/src" -v "$LINUX_TARGET:/target" \
    -v sd-cargo:/root/.cargo/registry -v sd-tauricache:/root/.cache/tauri ${mounts[@]+"${mounts[@]}"} \
    -e CARGO_TARGET_DIR=/target -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=true -w /src sd-linux-cross \
    tauri build --target x86_64-unknown-linux-gnu --bundles appimage \
    --config '{"build":{"beforeBuildCommand":""},"bundle":{"createUpdaterArtifacts":false}}' ${extra[@]+"${extra[@]}"} || true
  [[ -x "$appdir/Social Downloader.AppDir/usr/bin/social-downloader" ]] || {
    echo "linux: AppDir missing" >&2; return 1; }
  # 2. amd64 container packages the AppImage with linuxdeploy.
  docker run --rm --platform linux/amd64 -v "$LINUX_TARGET:/target" -v sd-tauricache:/tools:ro \
    -v "$dockerfiles/linuxdeploy.sh:/linuxdeploy.sh:ro" -e NO_STRIP=true -e ARCH=x86_64 \
    -e LDAI_OUTPUT=/target/out.AppImage sd-linux-bundle bash /linuxdeploy.sh
  local name="Social-Downloader-$VERSION-linux-x86_64.AppImage"
  mv "$LINUX_TARGET/out.AppImage" "$OUT_DIR/$name"
  chmod +x "$OUT_DIR/$name"
  rm -f "$OUT_DIR/$name.sig"
  npx tauri signer sign "$OUT_DIR/$name" >/dev/null
}

echo "==> build: $ONLY (logs in $LOGS)"
pids=()
for p in mac windows linux; do
  want "$p" || continue
  ( set -e; "build_$p" ) >"$LOGS/$p.log" 2>&1 &
  pids+=("$p:$!")
done
failed=0
for entry in "${pids[@]}"; do
  p="${entry%%:*}"
  if wait "${entry#*:}"; then echo "    $p ok"; else echo "    $p FAILED"; tail -25 "$LOGS/$p.log"; failed=1; fi
done
[[ $failed == 0 ]] || exit 1

echo "==> verify updater signatures"
ARTIFACTS=()
want mac && ARTIFACTS+=("$OUT_DIR/Social-Downloader-$VERSION-mac-universal.app.tar.gz")
want windows && ARTIFACTS+=("$OUT_DIR/Social-Downloader-$VERSION-windows-x64-setup.exe")
want linux && ARTIFACTS+=("$OUT_DIR/Social-Downloader-$VERSION-linux-x86_64.AppImage")
node scripts/verify-updater-sig.ts "${ARTIFACTS[@]}"

echo "==> latest.json"
# Rebuilt from every artifact of this version in the out dir, so platforms built earlier stay.
node - "$OUT_DIR" "$VERSION" "$BASE_URL" <<'EOF'
const fs = require('fs');
const [outDir, version, base] = process.argv.slice(2);
const prefix = `Social-Downloader-${version}`;
const platforms = {};
const add = (keys, file) => {
  if (!fs.existsSync(`${outDir}/${file}`) || !fs.existsSync(`${outDir}/${file}.sig`)) return;
  const entry = { signature: fs.readFileSync(`${outDir}/${file}.sig`, 'utf8').trim(), url: `${base}/${file}` };
  for (const k of keys) platforms[k] = entry;
};
add(['darwin-aarch64', 'darwin-x86_64'], `${prefix}-mac-universal.app.tar.gz`);
add(['windows-x86_64'], `${prefix}-windows-x64-setup.exe`);
add(['linux-x86_64'], `${prefix}-linux-x86_64.AppImage`);
const manifest = {
  version,
  notes: `Social Downloader ${version}`,
  pub_date: new Date().toISOString().replace(/\.\d+Z$/, 'Z'),
  platforms,
};
fs.writeFileSync(`${outDir}/latest.json`, JSON.stringify(manifest, null, 2) + '\n');
console.log(`    platforms: ${Object.keys(platforms).join(', ')}`);
EOF

(cd "$OUT_DIR" && find . -maxdepth 1 -type f ! -name SHA256SUMS.txt ! -name '.*' -exec basename {} \; \
  | sort | xargs shasum -a 256 > SHA256SUMS.txt)

if [[ -n "$PUBLISH_REPO" ]]; then
  echo "==> publish $TAG to $PUBLISH_REPO"
  FILES=()
  for f in "$OUT_DIR"/Social-Downloader-"$VERSION"-* "$OUT_DIR/latest.json" "$OUT_DIR/SHA256SUMS.txt"; do FILES+=("$f"); done
  if gh release view "$TAG" --repo "$PUBLISH_REPO" >/dev/null 2>&1; then
    gh release upload "$TAG" "${FILES[@]}" --repo "$PUBLISH_REPO" --clobber
  else
    gh release create "$TAG" "${FILES[@]}" --repo "$PUBLISH_REPO" --title "Social Downloader $VERSION" \
      --notes "Social Downloader $VERSION" --latest
  fi
fi

rm -rf "$LOGS"
echo "==> done: $OUT_DIR"
ls -l "$OUT_DIR"
