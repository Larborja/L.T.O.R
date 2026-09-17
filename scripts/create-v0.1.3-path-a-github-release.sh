#!/bin/sh
# Manual human-approved GitHub Release upload for Lethe Browser v0.1.3 Path A ONLY.
# Refuses to run unless LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1
# Never run from CI, check scripts, tests, or normal validation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
OUTPUT_ROOT="$ROOT/build/v0.1.3-path-a"
ZIP_PATH="$OUTPUT_ROOT/Lethe-Browser-v0.1.3-private-alpha-macos-unsigned.zip"
MANIFEST_PATH="$OUTPUT_ROOT/RELEASE-MANIFEST.txt"
PROVENANCE_PATH="$OUTPUT_ROOT/PROVENANCE.json"
CHECKSUM_PATH="$ZIP_PATH.sha256"
RELEASE_NOTES="$ROOT/docs/v0.1.3-path-a-github-release-notes.md"
TAG="v0.1.3-private-alpha"
TITLE="Lethe Browser v0.1.3 private alpha — macOS unsigned build"
REQUIRED_ZIP_SHA="7b7f926fe9d6da450cbc4ff42ae92b694997a55361170648c97237f0f9875866"

usage() {
  cat <<EOF
Usage: $0 [--help]

MANUAL ONLY — creates GitHub Release and uploads Path A zip when explicitly approved.

Required environment:
  LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1

Does NOT run in CI. Does NOT make repo public. Does NOT sign/notarize.

See docs/v0.1.3-path-a-github-release-app.md
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

if [ "${LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD:-0}" != "1" ]; then
  echo "error: refused — set LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1 to proceed" >&2
  echo "This script is manual human-approved only. Not for CI or automated validation." >&2
  exit 1
fi

if [ -n "${CI:-}" ]; then
  echo "error: refused in CI environment" >&2
  exit 1
fi

if [ ! -f "$ZIP_PATH" ]; then
  echo "error: release zip missing: $ZIP_PATH" >&2
  echo "Run: ./scripts/build-v0.1.3-path-a-release-app.sh --build" >&2
  exit 1
fi

if [ ! -f "$MANIFEST_PATH" ]; then
  echo "error: manifest missing: $MANIFEST_PATH" >&2
  exit 1
fi

if [ ! -f "$RELEASE_NOTES" ]; then
  echo "error: release notes missing: $RELEASE_NOTES" >&2
  exit 1
fi

if [ ! -f "$PROVENANCE_PATH" ]; then
  echo "error: provenance missing: $PROVENANCE_PATH" >&2
  exit 1
fi

if ! command -v gh >/dev/null 2>&1; then
  echo "error: gh CLI required for upload" >&2
  exit 1
fi

checksum="$(shasum -a 256 "$ZIP_PATH" | awk '{print $1}')"
if [ "$checksum" != "$REQUIRED_ZIP_SHA" ]; then
  echo "error: ZIP SHA-256 mismatch" >&2
  echo "  expected: $REQUIRED_ZIP_SHA" >&2
  echo "  actual:   $checksum" >&2
  echo "Refusing to upload a non-validated archive. Do not rebuild silently." >&2
  exit 1
fi

target_sha="$(
  python3 - "$PROVENANCE_PATH" <<'PY'
import json, sys
print(json.load(open(sys.argv[1]))["git_sha"])
PY
)"
if [ -z "$target_sha" ] || [ "$target_sha" = "unknown" ]; then
  echo "error: could not read git_sha from provenance" >&2
  exit 1
fi

printf '%s  %s\n' "$checksum" "$(basename "$ZIP_PATH")" >"$CHECKSUM_PATH"

# Refuse to touch historical private-alpha releases
case "$TAG" in
  v0.1.1-private-alpha | v0.1.2-private-alpha)
    echo "error: refused — this script must not target $TAG" >&2
    exit 1
    ;;
esac

if gh release view "$TAG" >/dev/null 2>&1; then
  echo "error: refused — release $TAG already exists; will not overwrite" >&2
  exit 1
fi

cat <<EOF
Lethe Browser v0.1.3 Path A — GitHub Release upload (MANUAL)
============================================================
WARNING: unsigned/unnotarized private-alpha build
Does not guarantee anonymity. Not production ready. Not for high-risk browsing.

Tag: $TAG
Title: $TITLE
Target: $target_sha
Asset: $ZIP_PATH
Manifest: $MANIFEST_PATH
Provenance: $PROVENANCE_PATH
Checksum: $CHECKSUM_PATH
SHA-256: $checksum
Notes: $RELEASE_NOTES

This will create a NEW GitHub Release and upload the validated assets.
Repo visibility is NOT changed by this script.
EOF

echo
echo "Proceeding with GitHub release upload command (human-approved gate set)..."

gh release create "$TAG" \
  --title "$TITLE" \
  --notes-file "$RELEASE_NOTES" \
  --prerelease \
  --target "$target_sha" \
  "$ZIP_PATH" \
  "$MANIFEST_PATH" \
  "$PROVENANCE_PATH" \
  "$CHECKSUM_PATH"

echo "Upload complete (if gh succeeded). Verify on GitHub."
