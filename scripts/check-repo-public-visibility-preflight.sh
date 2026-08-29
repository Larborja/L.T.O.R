#!/bin/sh
# CI-safe validator for Lethe Browser repo-public visibility preflight.
# No network, Tor, CEF launch, signing, upload, release, or visibility change.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
PREFLIGHT="$ROOT/docs/repo-public-visibility-preflight.md"
SAFETY_CHECKLIST="$ROOT/docs/repo-public-source-artifact-safety-checklist.md"
DRAFT_CHECKLIST="$ROOT/docs/private-alpha-github-release-draft-checklist.md"
APPROVAL_GATES="$ROOT/docs/private-alpha-human-release-approval-gates.md"
READINESS="$ROOT/docs/open-source-public-release-readiness-final-pass.md"
RELEASE_NOTES="$ROOT/docs/private-alpha-release-notes-template.md"
DRAFT_BODY="$ROOT/docs/private-alpha-github-release-draft-body.md"
LICENSE_FILE="$ROOT/LICENSE"
README="$ROOT/README.md"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
DRAFT_CHECK="$ROOT/scripts/check-private-alpha-github-release-draft-checklist.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_heading() {
  content="$1"; heading="$2"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then echo "error: missing heading: $heading" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent_in() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|not claim|not production|no production|not intended|must not|forbidden|blocked|NOT RUN|NOT CREATED|NOT PERFORMED|DO NOT RUN|preflight only|checklist only|explicit human|not leak-proof|not for high-risk|not uploaded|not a GitHub release|not public|PREPARED|PENDING|no visibility change|remains private|requires explicit'
}

check_unsafe_line() {
  line="$1"; phrase="$2"
  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then return 0; fi
  if is_negated_context "$line"; then return 0; fi
  echo "error: unsafe standalone claim ($phrase): $line" >&2
  return 1
}

require_file "$PREFLIGHT" "visibility preflight doc"
require_file "$SAFETY_CHECKLIST" "source artifact safety checklist"
require_file "$DRAFT_CHECKLIST" "release draft checklist"
require_file "$APPROVAL_GATES" "human approval gates"
require_file "$READINESS" "public-release readiness doc"
require_file "$RELEASE_NOTES" "release notes template"
require_file "$DRAFT_BODY" "release draft body"
require_file "$LICENSE_FILE" "LICENSE"
require_file "$README" "README"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"
require_file "$DRAFT_CHECK" "release draft checklist check"

preflight_content="$(cat "$PREFLIGHT")"
safety_content="$(cat "$SAFETY_CHECKLIST")"
readme_content="$(cat "$README")"
approval_content="$(cat "$APPROVAL_GATES")"
prototype_content="$(cat "$PROTOTYPE")"
ui_app_content="$(cat "$UI_APP")"
ui_index_content="$(cat "$UI_INDEX")"

ui_brand_content="$ui_app_content
$ui_index_content"

echo "==> Lethe Browser repo-public visibility preflight"
echo "Repository: $ROOT"
echo

require_heading "$preflight_content" "# Lethe Browser Repo-Public Visibility Preflight"
require_heading "$preflight_content" "## Status: Repo-Public Visibility Preflight PREPARED — No Visibility Change; BLOCKED"
require_heading "$preflight_content" "## Visibility Preflight Checklist"
require_heading "$safety_content" "# Lethe Browser Repo-Public Source and Artifact Safety Checklist"

for phrase in \
  "does not make the repo public" \
  "does not create a GitHub release" \
  "does not upload" \
  "does not publish" \
  "repo remains private" \
  "explicit human approval" \
  "Public release" \
  "BLOCKED" \
  "generated/ignored/not committed" \
  "private-alpha only" \
  "unsigned" \
  "unnotarized" \
  "not production ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "external browsing/leak tests have not been run" \
  "repo-public-visibility-preflight-check" \
  "feature/repo-public-visibility-human-approved-action"
do
  require_pattern_in "$preflight_content" "$phrase" "preflight doc: $phrase"
done

require_pattern_in "$safety_content" "Local RC zip must not be committed" "safety: RC zip"
require_pattern_in "$safety_content" "Lethe Browser" "safety: Lethe Browser"
require_pattern_in "$safety_content" "internal \`ltor\`" "safety: internal ltor"
require_pattern_in "$readme_content" "MIT" "README MIT license reference"
require_pattern_in "$readme_content" "Lethe Browser" "README product name"
require_pattern_in "$approval_content" "Make the repository public" "approval gate public"
require_pattern_in "$prototype_content" "repo-public-visibility-preflight-check" "prototype check"

for forbidden in LetheSec CyberHealthScore cyberhealthscore.app lethesec; do
  require_pattern_absent_in "$ui_brand_content" "$forbidden" "browser UI: $forbidden"
done

if command -v git >/dev/null 2>&1; then
  tracked_files="$(git -C "$ROOT" ls-files 2>/dev/null || true)"
  for pattern in '\.pem$' '\.p12$' '\.key$' '\.mobileprovision$' 'id_rsa' 'id_ed25519'; do
    key_hits="$(printf '%s\n' "$tracked_files" | grep -Ei "$pattern" || true)"
    if [ -n "$key_hits" ]; then
      echo "error: possible private key/cert in tracked files:" >&2
      printf '%s\n' "$key_hits" >&2
      exit 1
    fi
  done
  staged_files="$(git -C "$ROOT" diff --cached --name-only 2>/dev/null || true)"
  staged_hits="$(printf '%s\n' "$staged_files" | grep -E '\.app(/|$)|private-alpha-release-candidate|Lethe-Browser-private-alpha.*\.zip|Chromium Embedded Framework|(^|/)tor$|\.pem$|\.key$|\.p12$' || true)"
  if [ -n "$staged_hits" ]; then
    echo "error: staged artifact/key detected:" >&2
    printf '%s\n' "$staged_hits" >&2
    exit 1
  fi
fi

unsafe_found=0
public_scan="$preflight_content
$safety_content
$readme_content
$approval_content"
while IFS= read -r line || [ -n "$line" ]; do
  [ -n "$line" ] || continue
  for phrase in \
    'anonymous browser' \
    'guaranteed privacy' \
    'secure dark-web browser' \
    'safe for high-risk browsing' \
    'production-ready release' \
    'leak-proof browser'
  do
    if ! check_unsafe_line "$line" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$public_scan
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo
echo "Running artifact boundary check..."
"$ARTIFACT_CHECK"

echo
echo "OK: repo-public visibility preflight validated (CI-safe; PREPARED; BLOCKED; private; no visibility change; no release; no upload)."
