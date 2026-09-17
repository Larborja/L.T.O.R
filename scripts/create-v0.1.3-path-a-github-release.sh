#!/bin/sh
# Manual human-approved GitHub Release upload for Lethe Browser v0.1.3 Path A ONLY.
# Refuses to run unless LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1
# Never run from CI, check scripts, tests, or normal validation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
OUTPUT_ROOT="$ROOT/build/v0.1.3-path-a"
ZIP_PATH="$OUTPUT_ROOT/Lethe-Browser-v0.1.3-private-alpha-macos-unsigned.zip"
MANIFEST_PATH="$OUTPUT_ROOT/RELEASE-MANIFEST.txt"
RELEASE_NOTES="$ROOT/docs/v0.1.3-path-a-github-release-notes.md"
TAG="v0.1.3-private-alpha"
TITLE="Lethe Browser v0.1.3 private alpha — macOS unsigned build"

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

if ! command -v gh >/dev/null 2>&1; then
  echo "error: gh CLI required for upload" >&2
  exit 1
fi

checksum="$(shasum -a 256 "$ZIP_PATH" | awk '{print $1}')"

cat <<EOF
Lethe Browser v0.1.3 Path A — GitHub Release upload (MANUAL)
============================================================
WARNING: unsigned/unnotarized private-alpha build
Does not guarantee anonymity. Not production ready. Not for high-risk browsing.

Tag: $TAG
Title: $TITLE
Asset: $ZIP_PATH
Manifest: $MANIFEST_PATH
SHA-256: $checksum
Notes: $RELEASE_NOTES

This will create a GitHub Release and upload the asset.
Repo visibility is NOT changed by this script.
EOF

echo
echo "Proceeding with GitHub release upload command (human-approved gate set)..."

PROVENANCE_PATH="$OUTPUT_ROOT/PROVENANCE.json"
ASSETS="$ZIP_PATH $MANIFEST_PATH"
if [ -f "$PROVENANCE_PATH" ]; then
  ASSETS="$ASSETS $PROVENANCE_PATH"
fi

# Refuse to touch historical private-alpha releases
case "$TAG" in
  v0.1.1-private-alpha | v0.1.2-private-alpha)
    echo "error: refused — this script must not target $TAG" >&2
    exit 1
    ;;
esac

gh release create "$TAG" \
  --title "$TITLE" \
  --notes-file "$RELEASE_NOTES" \
  --prerelease \
  $ASSETS

echo "Upload complete (if gh succeeded). Verify on GitHub."
