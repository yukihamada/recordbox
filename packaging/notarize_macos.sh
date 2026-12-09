#!/usr/bin/env bash
# Sign, notarize and staple SOLUNA.app, then repackage the release zips.
#
# This machine has no "Developer ID Application" certificate, so the shipped
# builds are ad-hoc signed and Gatekeeper warns on first launch. Once a
# Developer ID Application certificate exists in the login keychain and
# notarytool credentials are stored, run this script to produce notarized
# archives that open with no warning.
#
# Prerequisites (one-time):
#   1. Developer ID Application certificate in the keychain:
#        security find-identity -v -p codesigning | grep "Developer ID Application"
#   2. Notary credentials stored in the keychain profile:
#        xcrun notarytool store-credentials soluna-notary \
#          --apple-id <apple-id> --team-id 5BV85JW8US --password <app-specific-password>
#
# Usage:
#   packaging/notarize_macos.sh <path-to-SOLUNA.app> <output-zip>
#
# Example:
#   packaging/notarize_macos.sh /tmp/soluna-arm64/SOLUNA.app \
#     /tmp/soluna-arm64/SOLUNA-0.10.9-macos-arm64.zip
set -euo pipefail

APP="${1:?usage: notarize_macos.sh <SOLUNA.app> <output-zip>}"
OUT="${2:?usage: notarize_macos.sh <SOLUNA.app> <output-zip>}"
IDENTITY="${SOLUNA_SIGN_IDENTITY:-Developer ID Application}"
PROFILE="${SOLUNA_NOTARY_PROFILE:-soluna-notary}"

if ! security find-identity -v -p codesigning | grep -q "$IDENTITY"; then
  echo "ERROR: no '$IDENTITY' certificate in the keychain." >&2
  echo "Create one in the Apple Developer portal (Certificates > + > Developer ID Application)," >&2
  echo "download and double-click it, then re-run this script." >&2
  exit 1
fi

echo "==> Signing $APP with '$IDENTITY' (hardened runtime + timestamp)"
codesign --force --deep --options runtime --timestamp \
  --sign "$IDENTITY" "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"

echo "==> Zipping for notarization"
WORK="$(mktemp -d)"
ZIP="$WORK/SOLUNA.zip"
ditto -c -k --keepParent "$APP" "$ZIP"

echo "==> Submitting to Apple notary service (profile: $PROFILE)"
xcrun notarytool submit "$ZIP" --keychain-profile "$PROFILE" --wait

echo "==> Stapling the ticket"
xcrun stapler staple "$APP"
xcrun stapler validate "$APP"
spctl --assess --type execute --verbose=2 "$APP"

echo "==> Repackaging release zip -> $OUT"
rm -f "$OUT"
ditto -c -k --keepParent "$APP" "$OUT"
shasum -a 256 "$OUT" | tee "$OUT.sha256"

echo "Done. Notarized build at $OUT"
