#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.3 Path A GitHub Release app prep.
# No network, browser, Tor, CEF launch, app launch, upload, release, or visibility change.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DECISION="$ROOT/docs/v0.1.3-path-a-github-release-app.md"
RELEASE_NOTES="$ROOT/docs/v0.1.3-path-a-github-release-notes.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.3-path-a-local-artifact-record.md"
BUILD_SCRIPT="$ROOT/scripts/build-v0.1.3-path-a-release-app.sh"
UPLOAD_SCRIPT="$ROOT/scripts/create-v0.1.3-path-a-github-release.sh"
BOUNDARIES="$ROOT/docs/v0.1.1-path-a-runtime-packaging-boundaries.md"
INSTALL_GUIDE="$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
GITIGNORE="$ROOT/.gitignore"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_executable() {
  path="$1"; label="$2"
  if [ ! -x "$path" ]; then echo "error: not executable $label: $path" >&2; exit 1; fi
}

require_file "$DECISION" "Path A decision doc"
require_file "$RELEASE_NOTES" "release notes"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$BUILD_SCRIPT" "build script"
require_file "$UPLOAD_SCRIPT" "upload script"
require_file "$BOUNDARIES" "runtime boundaries doc"
require_file "$INSTALL_GUIDE" "install guide"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$GITIGNORE" ".gitignore"
require_executable "$BUILD_SCRIPT" "build script"
require_executable "$UPLOAD_SCRIPT" "upload script"

decision_content="$(cat "$DECISION")"
notes_content="$(cat "$RELEASE_NOTES")"
record_content="$(cat "$ARTIFACT_RECORD")"
build_content="$(cat "$BUILD_SCRIPT")"
upload_content="$(cat "$UPLOAD_SCRIPT")"
prototype_content="$(cat "$PROTOTYPE")"
gitignore_content="$(cat "$GITIGNORE")"

echo "==> Lethe Browser v0.1.3 Path A GitHub Release app check"
echo "Repository: $ROOT"
echo

require_pattern_in "$gitignore_content" "build/v0.1.3-path-a/" "gitignore Path A v0.1.3 output"
require_pattern_in "$decision_content" "v0.1.3-private-alpha" "decision version"
require_pattern_in "$decision_content" "Lethe-Browser-v0.1.3-private-alpha-macos-unsigned.zip" "decision zip name"
require_pattern_in "$decision_content" "unsigned" "decision unsigned"
require_pattern_in "$decision_content" "unnotarized" "decision unnotarized"
require_pattern_in "$decision_content" "does not guarantee anonymity" "decision anonymity disclaimer"
require_pattern_in "$notes_content" "v0.1.3-private-alpha" "notes tag"
require_pattern_in "$notes_content" "unsigned" "notes unsigned"
require_pattern_in "$notes_content" "unnotarized" "notes unnotarized"
require_pattern_in "$notes_content" "does not guarantee anonymity" "notes anonymity disclaimer"
require_pattern_in "$notes_content" "not production ready" "notes production disclaimer"
require_pattern_in "$notes_content" "no VPN" "notes no VPN"
require_pattern_in "$notes_content" "ad-blocking" "notes no ad-blocking claim"
require_pattern_in "$notes_content" "lethe://home" "notes lethe home"
require_pattern_in "$decision_content" "lethe://home" "decision lethe home"
require_pattern_in "$notes_content" "file://" "notes file:// known limitation"
require_pattern_in "$build_content" "Lethe-Browser-v0.1.3-private-alpha-macos-unsigned.zip" "build zip name"
require_pattern_in "$build_content" "build/v0.1.3-path-a" "build output root"
require_pattern_in "$build_content" "VERSION=\"v0.1.3-private-alpha\"" "build VERSION"
require_pattern_in "$upload_content" "LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1" "upload human gate"
require_pattern_in "$upload_content" "v0.1.3-private-alpha" "upload tag"
require_pattern_in "$upload_content" "Lethe-Browser-v0.1.3-private-alpha-macos-unsigned.zip" "upload zip"
require_pattern_in "$prototype_content" "v0.1.3-path-a-github-release-app-check" "prototype check command"
require_pattern_in "$prototype_content" "v0.1.3-path-a-github-release-app-plan" "prototype plan command"
require_pattern_in "$record_content" "v0.1.3" "artifact record version"

# Must not invent prior privacy PASS transfer
if printf '%s' "$notes_content" | grep -qiE '64845f19d7732d172b6ad32cd7072b0a84d3735de440e62fcb260345d6e89e86|9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd'; then
  if ! printf '%s' "$notes_content" | grep -qiE 'do not transfer|not transferred|different artifact|pending|NOT RUN'; then
    echo "error: release notes appear to transfer prior artifact privacy PASS without pending disclaimer" >&2
    exit 1
  fi
fi

# Upload script must refuse without gate
if ! grep -q 'LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD' "$UPLOAD_SCRIPT"; then
  echo "error: upload script missing human approval gate" >&2
  exit 1
fi

echo "OK: v0.1.3 Path A GitHub Release app docs/scripts (check-only; no build; no upload)."
