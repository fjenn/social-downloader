#!/usr/bin/env bash
# Builds the styled installer DMG (background, arrow, own volume icon) from a signed .app.
# Usage: scripts/make-dmg.sh "<path/to/Social Downloader.app>" <out.dmg>
set -euo pipefail
APP="$1"; OUT="$2"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CREATE_DMG="${CREATE_DMG:-$ROOT/../target/universal-apple-darwin/release/bundle/dmg/bundle_dmg.sh}"
STAGE="$(mktemp -d)"; trap 'rm -rf "$STAGE"' EXIT
cp -R "$APP" "$STAGE/"
rm -f "$OUT"
"$CREATE_DMG" \
  --volname "Social Downloader" \
  --volicon "$ROOT/src-tauri/dmg/volume.icns" \
  --background "$ROOT/src-tauri/dmg/background.tiff" \
  --window-size 660 420 --icon-size 112 --text-size 13 \
  --icon "Social Downloader.app" 180 212 --hide-extension "Social Downloader.app" \
  --app-drop-link 480 212 \
  "$OUT" "$STAGE"
codesign --force --sign "${APPLE_SIGNING_IDENTITY:-Developer ID Application: Finn Jennen (446XT9839S)}" "$OUT"
echo "built $OUT"
