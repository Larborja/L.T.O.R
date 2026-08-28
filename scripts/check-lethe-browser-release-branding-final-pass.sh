#!/bin/sh
# CI-safe validator for Lethe Browser release branding final pass.
# No network, Tor, CEF launch, signing, upload, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BRANDING_DOC="$ROOT/docs/lethe-browser-release-branding-final-pass.md"
BRAND_ASSETS_DOC="$ROOT/docs/lethe-browser-brand-assets.md"
README="$ROOT/README.md"
RELEASE_NOTES="$ROOT/docs/private-alpha-release-notes-template.md"
RC_RECORD="$ROOT/docs/private-alpha-local-release-candidate-build-record.md"
PACKAGING_CHECKLIST="$ROOT/docs/private-alpha-packaging-checklist.md"
AUDIT="$ROOT/docs/private-alpha-release-safety-audit-batch.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
BRAND_DIR="$ROOT/assets/brand"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"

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

require_file "$BRANDING_DOC" "branding final pass doc"
require_file "$BRAND_ASSETS_DOC" "brand assets doc"
require_file "$README" "README"
require_file "$RELEASE_NOTES" "release notes template"
require_file "$RC_RECORD" "RC build record"
require_file "$PACKAGING_CHECKLIST" "packaging checklist"
require_file "$AUDIT" "release safety audit doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"

branding_content="$(cat "$BRANDING_DOC")"
readme_content="$(cat "$README")"
release_notes_content="$(cat "$RELEASE_NOTES")"
rc_record_content="$(cat "$RC_RECORD")"
packaging_content="$(cat "$PACKAGING_CHECKLIST")"
audit_content="$(cat "$AUDIT")"
prototype_content="$(cat "$PROTOTYPE")"
ui_app_content="$(cat "$UI_APP")"
ui_index_content="$(cat "$UI_INDEX")"

ui_brand_content="$ui_app_content
$ui_index_content"

echo "==> Lethe Browser release branding final pass"
echo "Repository: $ROOT"
echo

require_heading "$branding_content" "# Lethe Browser Release Branding Final Pass"
require_heading "$branding_content" "## Status: Release Branding Final Pass PREPARED — No Public Release; BLOCKED"

TAGLINE="Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind."

for asset in \
  lethe-browser-symbol.svg \
  lethe-browser-wordmark.svg \
  lethe-browser-logo.svg \
  lethe-browser-favicon.svg \
  lethe-browser-icon-512.png \
  lethe-browser-icon-128.png
do
  require_file "$BRAND_DIR/$asset" "Lethe Browser asset $asset"
done

for doc_content in "$branding_content" "$readme_content" "$release_notes_content" "$rc_record_content"; do
  require_pattern_in "$doc_content" "Lethe Browser" "Lethe Browser identity"
done

require_pattern_in "$readme_content" "$TAGLINE" "README tagline exact"
require_pattern_in "$branding_content" "$TAGLINE" "branding doc tagline exact"
require_pattern_in "$ui_app_content" "$TAGLINE" "UI tagline exact"

for phrase in \
  "private alpha" \
  "local testing only" \
  "unsigned" \
  "unnotarized" \
  "not uploaded" \
  "not a GitHub release" \
  "not public" \
  "not production ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "external browsing/leak tests" \
  "NOT RUN" \
  "local_rc_build_created_blocked" \
  "public release remains BLOCKED" \
  "downloadable app/release remains blocked" \
  "repo remains private" \
  "feature/open-source-public-release-readiness-final-pass"
do
  require_pattern_in "$branding_content" "$phrase" "branding doc: $phrase"
done

require_pattern_in "$release_notes_content" "## Private-Alpha Warning" "release notes warning section"
require_pattern_in "$rc_record_content" "local_rc_build_created_blocked" "RC record category"
require_pattern_in "$branding_content" "L.T.O.R.app" "internal bundle name documented"
require_pattern_in "$branding_content" "internal" "internal identifier note"
require_pattern_in "$readme_content" "Formerly known as" "README historical note"
require_pattern_in "$prototype_content" "lethe-browser-release-branding-final-pass-check" "prototype check"

for forbidden in \
  LetheSec \
  CyberHealthScore \
  cyberhealthscore.app \
  lethesec
do
  require_pattern_absent_in "$ui_brand_content" "$forbidden" "browser UI: $forbidden"
done

for doc_scan in "$readme_content" "$release_notes_content" "$rc_record_content"; do
  for forbidden in \
    "anonymous browser" \
    "guaranteed privacy" \
    "guarantees anonymity" \
    "impossible to track" \
    "leak-proof browser" \
    "production-ready release" \
    "secure for high-risk browsing" \
    "military-grade" \
    "fully secure" \
    "safe dark-web browser"
  do
    require_pattern_absent_in "$doc_scan" "$forbidden" "overclaim in branding docs: $forbidden"
  done
done

if ! printf '%s' "$readme_content" | grep -q "ltor"; then
  echo "note: README may omit internal ltor identifiers (allowed)"
fi
if ! printf '%s' "$ui_app_content" | grep -q "ltor"; then
  echo "note: UI may omit internal ltor identifiers (allowed for display layer)"
fi

require_pattern_in "$branding_content" "LetheSec UI" "LetheSec exclusion documented"
require_pattern_in "$branding_content" "CyberHealthScore" "CyberHealthScore exclusion documented"
require_pattern_in "$branding_content" "telemetry" "telemetry boundary"
require_pattern_in "$branding_content" "not committed" "artifact not committed"

echo
echo "Running artifact boundary check..."
"$ARTIFACT_CHECK"

echo
echo "OK: Lethe Browser release branding final pass validated (CI-safe; PREPARED; BLOCKED; private; no release; LetheSec/CyberHealthScore excluded)."
