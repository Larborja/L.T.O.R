#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path B artifact SHA supersession.
# Verifies old a7067b... is marked superseded and new 9d739... is current candidate.
# No browser launch, Tor launch, network, upload, release, signing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
OLD_SHA="a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690"
NEW_SHA="9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd"
ARTIFACT_RECORD_A="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
ARTIFACT_RECORD_B="$ROOT/docs/v0.1.1-path-b-local-artifact-record.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
UPLOAD_PREFLIGHT="$ROOT/docs/v0.1.1-path-a-release-upload-preflight.md"
UPLOAD_INSTRUCTIONS="$ROOT/docs/v0.1.1-path-a-release-upload-instructions.md"
STATUS_RECOVERY="$ROOT/docs/v0.1.1-path-b-status-recovery-blocker.md"
README="$ROOT/README.md"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: must not contain $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path B artifact SHA check"
echo "Repository: $ROOT"
echo

require_file "$ARTIFACT_RECORD_A" "Path A artifact record"
require_file "$ARTIFACT_RECORD_B" "Path B artifact record"
require_file "$RELEASE_NOTES" "release notes"
require_file "$UPLOAD_PREFLIGHT" "upload preflight"
require_file "$STATUS_RECOVERY" "status recovery blocker"

record_a="$(cat "$ARTIFACT_RECORD_A")"
record_b="$(cat "$ARTIFACT_RECORD_B")"
notes="$(cat "$RELEASE_NOTES")"
preflight="$(cat "$UPLOAD_PREFLIGHT")"
recovery="$(cat "$STATUS_RECOVERY")"

# Old SHA must be marked superseded in both artifact records
require_pattern_in "$record_a" "$OLD_SHA" "Path A record: old SHA present"
require_pattern_in "$record_a" "superseded" "Path A record: superseded note"
require_pattern_in "$record_b" "$OLD_SHA" "Path B record: old SHA present"
require_pattern_in "$record_b" "superseded" "Path B record: superseded"
require_pattern_in "$record_b" "do not upload" "Path B record: do not upload old"
# New SHA must appear as current candidate
require_pattern_in "$record_a" "$NEW_SHA" "Path A record: new SHA"
require_pattern_in "$record_b" "$NEW_SHA" "Path B record: new SHA"
require_pattern_in "$record_b" "Current Path B" "Path B record: current candidate"
require_pattern_in "$notes" "$NEW_SHA" "release notes: new SHA"
require_pattern_in "$preflight" "$NEW_SHA" "preflight: new SHA"
require_pattern_in "$recovery" "$NEW_SHA" "recovery doc: new SHA"

# Docs must not instruct upload of superseded artifact as final
# Check that no doc says "upload.*a7067b" without "do not upload" or "superseded"
# We allow mentioning old SHA only if accompanied by superseded/do not upload
for doc in "$ARTIFACT_RECORD_A" "$ARTIFACT_RECORD_B" "$RELEASE_NOTES" "$UPLOAD_PREFLIGHT" "$STATUS_RECOVERY"; do
  content="$(cat "$doc")"
  if printf '%s' "$content" | grep -q "$OLD_SHA" 2>/dev/null; then
    if ! printf '%s' "$content" | grep -qi "superseded.*$OLD_SHA\|$OLD_SHA.*superseded\|do not upload.*$OLD_SHA" 2>/dev/null; then
      # Allow if doc is the status recovery blocker observed section which mentions old as observed but also has superseded note elsewhere
      if ! printf '%s' "$content" | grep -qi "superseded" 2>/dev/null; then
        echo "error: doc $doc contains old SHA without superseded note" >&2; exit 1
      fi
    fi
  fi
done

# Ensure release notes and preflight do not list old SHA as current (should be new)
# They should contain new as current, old only as superseded
if printf '%s' "$notes" | grep -q "Current.*$OLD_SHA" 2>/dev/null; then
  echo "error: release notes still lists old SHA as current" >&2; exit 1
fi

# No tracked app/zip/CEF/Tor/keys
if git -C "$ROOT" ls-files | grep -qE '\.app($|/)' 2>/dev/null; then
  echo "error: tracked .app found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE '\.zip$' 2>/dev/null; then
  echo "error: tracked .zip found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE 'cef_binary_|Chromium Embedded Framework' 2>/dev/null; then
  echo "error: tracked CEF file found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE '\.key$|\.pem$|\.p12$|\.mobileprovision$' 2>/dev/null; then
  echo "error: tracked keys/certs found" >&2; exit 1
fi

# Ensure no upload/release/visibility/signing
if grep -R --include="*.sh" -E '^[[:space:]]*gh release create' "$ROOT/scripts" 2>/dev/null | grep -v "create-v0.1.1-path-a-github-release.sh" | grep -q .; then
  echo "error: unguarded gh release create found" >&2; exit 1
fi

echo "PASS: v0.1.1 Path B artifact SHA supersession verified"
echo "  Old: $OLD_SHA superseded"
echo "  New: $NEW_SHA current Path B candidate"
echo "  No upload, no release, no tracked artifacts"
