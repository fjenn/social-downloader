#!/usr/bin/env bash
# Usage: scripts/set-ci-secrets.sh <owner/repo>
# Sets the Mac signing + notarization secrets from the same local material as Tubeless:
#   MACOS_CERTIFICATE / MACOS_CERTIFICATE_PASSWORD  the "Developer ID Application" identity in the login
#                                                   keychain, exported as a .p12 with a fresh random password
#   APPLE_API_KEY / APPLE_API_KEY_ID / APPLE_API_ISSUER_ID  the App Store Connect key (.p8, base64)
# Overrides: ASC_KEY_ID, ASC_KEY_PATH, ASC_ISSUER, SIGN_IDENTITY.
# Defaults come from youtube-app/app/scripts/release-ios-testflight.sh (the team's Admin key).
# macOS shows a keychain prompt when the private key is exported: allow it.
set -euo pipefail
repo="${1:?usage: $0 <owner/repo>}"

: "${ASC_KEY_ID:=7PZNWV77XH}"
: "${ASC_KEY_PATH:=$HOME/Desktop/AuthKey_$ASC_KEY_ID.p8}"
: "${ASC_ISSUER:=b11fd488-c7c8-4f94-8020-65d06f1415a8}"
: "${SIGN_IDENTITY:=Developer ID Application: Finn Jennen (446XT9839S)}"
[ -f "$ASC_KEY_PATH" ] || { echo "missing $ASC_KEY_PATH (set ASC_KEY_PATH / ASC_KEY_ID)" >&2; exit 1; }

tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
pw="$(openssl rand -base64 24)"
security export -k login.keychain-db -t identities -f pkcs12 -P "$pw" -o "$tmp/id.p12" >/dev/null
# the export holds every identity; keep only the Developer ID one
openssl pkcs12 -in "$tmp/id.p12" -passin "pass:$pw" -nodes -legacy 2>/dev/null > "$tmp/all.pem" || \
  openssl pkcs12 -in "$tmp/id.p12" -passin "pass:$pw" -nodes > "$tmp/all.pem"
security find-identity -v -p codesigning | grep -q "$SIGN_IDENTITY" || { echo "identity not found: $SIGN_IDENTITY" >&2; exit 1; }

b64() { base64 < "$1" | tr -d '\n'; }
gh secret set MACOS_CERTIFICATE --repo "$repo" --body "$(b64 "$tmp/id.p12")"
gh secret set MACOS_CERTIFICATE_PASSWORD --repo "$repo" --body "$pw"
gh secret set APPLE_API_KEY --repo "$repo" --body "$(b64 "$ASC_KEY_PATH")"
gh secret set APPLE_API_KEY_ID --repo "$repo" --body "$ASC_KEY_ID"
gh secret set APPLE_API_ISSUER_ID --repo "$repo" --body "$ASC_ISSUER"
echo "5 secrets set on $repo"
