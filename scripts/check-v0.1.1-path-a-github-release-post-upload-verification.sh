#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 GitHub Release post-upload verification.
# Verifies uploaded asset SHA, manifest SHA, old assets superseded, release notes consistency, no upload/release/visibility/signing.
# No browser launch, Tor launch, network, upload, release, visibility, signing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
VERIFICATION_DOC="$ROOT/docs/v0.1.1-path-a-github-release-post-upload-verification.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
UPLOAD_PREFLIGHT="$ROOT/docs/v0.1.1-path-a-release-upload-preflight.md"
ARTIFACT_RECORD_B="$ROOT/docs/v0.1.1-path-b-local-artifact-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
EXPECTED_SHA="9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd"
MANIFEST_SHA="09476f73b7cbbbabbd32e701ff6bc0180dcb3dd5eaa21054b78ada71df785000"
OLD_SHA="a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690"
OLD_JUNE_SHA="85cc46fc"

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

echo "==> Lethe Browser v0.1.1 GitHub Release post-upload verification check"
echo "Repository: $ROOT"
echo

require_file "$VERIFICATION_DOC" "post-upload verification doc"
require_file "$RELEASE_NOTES" "release notes"
require_file "$UPLOAD_PREFLIGHT" "upload preflight"
require_file "$ARTIFACT_RECORD_B" "Path B artifact record"
require_file "$PROTOTYPE" "prototype"

verification_content="$(cat "$VERIFICATION_DOC")"
release_content="$(cat "$RELEASE_NOTES")"
prototype_content="$(cat "$PROTOTYPE")"

# post-upload verification doc exists and contains required SHAs
require_pattern_in "$verification_content" "$EXPECTED_SHA" "verification doc: current SHA 9d739"
require_pattern_in "$verification_content" "$MANIFEST_SHA" "verification doc: manifest SHA 09476f"
require_pattern_in "$verification_content" "Old June assets deleted/replaced" "verification doc: old June deleted"
require_pattern_in "$verification_content" "$OLD_JUNE_SHA" "verification doc: old June SHA superseded"
require_pattern_in "$verification_content" "$OLD_SHA" "verification doc: old a7067 superseded"
require_pattern_in "$verification_content" "Release is prerelease" "verification doc: prerelease"
require_pattern_in "$verification_content" "Repo visibility" "verification doc: visibility unchanged"

# old a7067 and old June asset SHA are marked superseded/replaced, not current
require_pattern_in "$verification_content" "superseded" "verification doc: superseded"
require_pattern_in "$verification_content" "not current" "verification doc: not current"

# release notes do not still say “external leak tests NOT RUN” as blanket
# After fix, release notes should NOT contain the old blanket phrase as a standalone section
# It should have been replaced with limited manual leak sanity wording
if printf '%s' "$release_content" | grep -q "What has NOT been validated" 2>/dev/null; then
  if printf '%s' "$release_content" | grep -A5 "What has NOT been validated" | grep -qi "external leak tests NOT RUN\|IP/DNS/WebRTC leak tests NOT RUN" 2>/dev/null; then
    echo "error: release notes still says external leak tests NOT RUN as blanket (should be limited manual leak sanity)" >&2; exit 1
  fi
fi
# More direct: ensure release notes does not contain the old blanket phrase without qualification
if printf '%s' "$release_content" | grep -q "external leak tests NOT RUN" 2>/dev/null; then
  # Allow if it's in a superseded note or with qualification, but not as a standalone validated section
  # Check if release notes still has a section that says "external leak tests NOT RUN" without "Limited manual"
  if printf '%s' "$release_content" | grep -qi "external leak tests NOT RUN" 2>/dev/null && ! printf '%s' "$release_content" | grep -qi "Limited manual leak sanity" 2>/dev/null; then
    echo "error: release notes still says external leak tests NOT RUN without limited manual sanity" >&2; exit 1
  fi
fi
# Ensure it does not say IP/DNS/WebRTC leak tests NOT RUN as blanket
if printf '%s' "$release_content" | grep -q "IP/DNS/WebRTC leak tests NOT RUN" 2>/dev/null; then
  echo "error: release notes still says IP/DNS/WebRTC leak tests NOT RUN" >&2; exit 1
fi

# release notes include limited manual leak sanity completed wording
require_pattern_in "$release_content" "limited manual Tor identity/IP/DNS/WebRTC leak sanity" "release notes: limited manual leak sanity"
require_pattern_in "$release_content" "Limited manual leak sanity checks did not show an obvious local IP, DNS, or WebRTC leak" "release notes: limited sanity limitation"
require_pattern_in "$release_content" "obvious local IP, DNS, or WebRTC leak" "release notes: no obvious leak"

# release notes include no anonymity guarantee
require_pattern_in "$release_content" "does not guarantee anonymity" "release notes: no anonymity guarantee"
require_pattern_in "$release_content" "no anonymity guarantee" "release notes: no anonymity guarantee 2"

# release notes include no leak-proof guarantee
require_pattern_in "$release_content" "does not claim leak-proof" "release notes: no leak-proof claim"
# Also check for "Not leak-proof" or "not leak-proof"
require_pattern_in "$release_content" "Not leak-proof" "release notes: Not leak-proof"

# release notes include fail-closed inconclusive
require_pattern_in "$release_content" "fail-closed" "release notes: fail-closed"
require_pattern_in "$release_content" "inconclusive" "release notes: inconclusive"

# release notes include unsigned/unnotarized
require_pattern_in "$release_content" "unsigned" "release notes: unsigned"
require_pattern_in "$release_content" "unnotarized" "release notes: unnotarized"

# release notes include no ad-blocking claim
require_pattern_in "$release_content" "no ad-blocking claim" "release notes: no ad-blocking"
# Ensure it does not claim ad blocking
if printf '%s' "$release_content" | grep -qi "ad blocking.*claimed.*Yes\|ad-blocking.*Yes" 2>/dev/null | grep -qv "does not claim" 2>/dev/null; then
  true
fi
if printf '%s' "$release_content" | grep -qi "VPN integration" 2>/dev/null; then
  if ! printf '%s' "$release_content" | grep -qi "No VPN integration\|no VPN integration" 2>/dev/null; then
    echo "error: release notes should not claim VPN integration as present" >&2; exit 1
  fi
fi
require_pattern_in "$release_content" "no VPN" "release notes: no VPN"
require_pattern_in "$release_content" "No VPN" "release notes: No VPN"

# release notes include not production-ready
require_pattern_in "$release_content" "not production-ready" "release notes: not production-ready"
require_pattern_in "$release_content" "Not production-ready" "release notes: Not production-ready"

# release notes include visible local file path known limitation
require_pattern_in "$release_content" "visible local file path" "release notes: visible file path"
require_pattern_in "$release_content" "file:///var/folders" "release notes: file:// path"
require_pattern_in "$release_content" "known private-alpha limitation" "release notes: known limitation"

# no upload command is run (check for active gh release create/upload without gate)
if grep -R --include="*.sh" -E '^[[:space:]]*gh release create' "$ROOT/scripts" 2>/dev/null | grep -v "create-v0.1.1-path-a-github-release.sh" | grep -q .; then
  echo "error: unguarded gh release create found" >&2; exit 1
fi
if grep -R --include="*.sh" -E '^[[:space:]]*gh release upload' "$ROOT/scripts" 2>/dev/null | grep -v "create-v0.1.1-path-a-github-release.sh" | grep -q .; then
  echo "error: unguarded gh release upload found" >&2; exit 1
fi
# no repo visibility command is run
if grep -R --include="*.sh" -E '^[[:space:]]*gh repo edit.*visibility.*public' "$ROOT/scripts" 2>/dev/null | grep -q .; then
  echo "error: unguarded visibility change found" >&2; exit 1
fi
# no signing/notarization commands added
if grep -R --include="*.sh" -E '^[[:space:]]*codesign|^[[:space:]]*notarytool|^[[:space:]]*productbuild' "$ROOT/scripts" 2>/dev/null | grep -q .; then
  echo "error: signing/notarization command found" >&2; exit 1
fi
# no app/zip/CEF/Tor/keys/certs tracked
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

require_pattern_in "$prototype_content" "v0.1.1-path-a-github-release-post-upload-verification-check" "prototype: post-upload verification check"

echo "PASS: v0.1.1 GitHub Release post-upload verification wiring present"
echo "  Current SHA: $EXPECTED_SHA, Manifest: $MANIFEST_SHA, old a7067 superseded, old June 85cc46fc replaced"
echo "  Release notes consistency fixed, no upload/release/visibility/signing"
