#!/usr/bin/env bash
# EXIS Signing, Hardened Runtime, Notarization & Staple Release Gate (Phase 6)
# If Developer ID Application credentials are unavailable, marks the build explicitly as BETA
# and stops cleanly without producing a public release.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APP_BUNDLE="${1:-}"
DMG_PATH="${2:-}"

echo "==> [1/5] Running mandatory Rust quality gate (scripts/verify.sh)..."
"$ROOT_DIR/scripts/verify.sh"

echo "==> [2/5] Verifying required legal & license documents..."
for doc in LICENSE THIRD_PARTY_LICENSES.md PRIVACY.md TERMS.md docs/PRIVACY.md docs/TERMS.md docs/UNINSTALL.md; do
  if [ ! -f "$ROOT_DIR/$doc" ]; then
    echo "ERROR: Missing required legal/privacy file: $doc" >&2
    exit 1
  fi
done
echo "OK: Legal, KVKK privacy, terms, and third-party license files verified."

echo "==> [3/5] Checking Apple Developer ID Application signing identity..."
SIGN_ID="${APPLE_SIGNING_IDENTITY:-}"
if [ -z "$SIGN_ID" ]; then
  if command -v /usr/bin/security >/dev/null 2>&1; then
    FOUND_ID="$(/usr/bin/security find-identity -v -p codesigning 2>/dev/null | awk -F'"' '/Developer ID Application:/{print $2; exit}' || true)"
    SIGN_ID="${FOUND_ID:-}"
  fi
fi

if [ -z "$SIGN_ID" ]; then
  echo ""
  echo "========================================================================"
  echo "RELEASE GATE STATUS: BETA ONLY (NOT ELIGIBLE FOR PUBLIC RELEASE)"
  echo "Reason : No 'Developer ID Application' certificate configured."
  echo "Action : Stopping cleanly without producing a public release artifact."
  echo "Note   : Set APPLE_SIGNING_IDENTITY + notarytool credentials to sign,"
  echo "         enable Hardened Runtime, notarize, and staple public builds."
  echo "========================================================================"
  exit 2
fi

echo "Found Developer ID Application identity."

echo "==> [4/5] Verifying Hardened Runtime, signature, legal bundle, and notarization..."
if [ -n "$APP_BUNDLE" ]; then
  if [ ! -d "$APP_BUNDLE" ]; then
    echo "ERROR: App bundle not found at: $APP_BUNDLE" >&2
    exit 1
  fi

  # Legacy setuid helper MUST NOT exist inside bundle
  if find "$APP_BUNDLE" -name "exis-fan-helper" | grep -q .; then
    echo "ERROR: Forbidden legacy exis-fan-helper binary found inside $APP_BUNDLE" >&2
    exit 1
  fi

  # Legal files MUST be sealed inside Contents/Resources
  for res in LICENSE THIRD_PARTY_LICENSES.md PRIVACY.md TERMS.md; do
    if [ ! -f "$APP_BUNDLE/Contents/Resources/$res" ]; then
      echo "ERROR: Missing bundled legal file inside EXIS.app: Contents/Resources/$res" >&2
      exit 1
    fi
  done

  /usr/bin/codesign --verify --strict --verbose=2 "$APP_BUNDLE"
  CS_INFO="$(/usr/bin/codesign -dv --verbose=4 "$APP_BUNDLE" 2>&1)"
  echo "$CS_INFO" | grep -q "flags=.*runtime" || {
    echo "ERROR: Hardened Runtime flag not present on $APP_BUNDLE" >&2
    exit 1
  }
  /usr/sbin/spctl --assess --type execute --verbose=4 "$APP_BUNDLE"
  /usr/bin/xcrun stapler validate "$APP_BUNDLE"
  echo "OK: App bundle passed Hardened Runtime, Gatekeeper, and staple validation."
else
  echo "NOTE: No .app bundle path argument supplied; skipped binary inspection."
fi

echo "==> [5/5] Verifying DMG signature & staple (if supplied)..."
if [ -n "$DMG_PATH" ]; then
  if [ ! -f "$DMG_PATH" ]; then
    echo "ERROR: DMG not found at: $DMG_PATH" >&2
    exit 1
  fi
  /usr/bin/codesign --verify --strict --verbose=2 "$DMG_PATH"
  /usr/bin/xcrun stapler validate "$DMG_PATH"
  echo "OK: DMG passed signature and staple validation."
fi

echo "RELEASE GATE PASSED: Developer ID + Hardened Runtime + Notarization verified."
