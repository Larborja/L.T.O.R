#!/bin/sh
# CI-safe validator for Lethe Browser open-source/public-release readiness final pass.
# No network, Tor, CEF launch, signing, upload, or visibility change.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
READINESS_DOC="$ROOT/docs/open-source-public-release-readiness-final-pass.md"
BRANDING_DOC="$ROOT/docs/lethe-browser-release-branding-final-pass.md"
RC_RECORD="$ROOT/docs/private-alpha-local-release-candidate-build-record.md"
AUDIT="$ROOT/docs/private-alpha-release-safety-audit-batch.md"
PACKAGING_WARNINGS="$ROOT/docs/private-alpha-standalone-packaging-warning-batch.md"
SMOKE_RECORD="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
CEF_RECORD="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
SOCKS_RECORD="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
BOOTSTRAP_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"
RELEASE_NOTES="$ROOT/docs/private-alpha-release-notes-template.md"
PACKAGING_CHECKLIST="$ROOT/docs/private-alpha-packaging-checklist.md"
BRAND_ASSETS_DOC="$ROOT/docs/lethe-browser-brand-assets.md"
README="$ROOT/README.md"
LICENSE_FILE="$ROOT/LICENSE"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
BRAND_DIR="$ROOT/assets/brand"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
BRANDING_CHECK="$ROOT/scripts/check-lethe-browser-brand-assets.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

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
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no guaranteed|no untraceable|no military-grade|no anonymity|not signed|not notarized|not intended|must not|forbidden|prohibited|blocked|deferred|not ready|private alpha|private testing|manual maintainer|manually|not a GitHub release|not uploaded|not public|not leak-proof|not for high-risk|NOT RUN|PREPARED|PENDING|explicit human'
}

check_unsafe_line() {
  line="$1"; phrase="$2"
  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then return 0; fi
  if is_negated_context "$line"; then return 0; fi
  echo "error: unsafe standalone claim ($phrase): $line" >&2
  return 1
}

require_file "$READINESS_DOC" "readiness final pass doc"
require_file "$BRANDING_DOC" "branding final pass doc"
require_file "$RC_RECORD" "RC build record"
require_file "$AUDIT" "release safety audit doc"
require_file "$PACKAGING_WARNINGS" "packaging warnings batch"
require_file "$SMOKE_RECORD" "smoke record"
require_file "$CEF_RECORD" "CEF proxy record"
require_file "$SOCKS_RECORD" "SOCKS record"
require_file "$BOOTSTRAP_RECORD" "bootstrap record"
require_file "$RELEASE_NOTES" "release notes template"
require_file "$PACKAGING_CHECKLIST" "packaging checklist"
require_file "$BRAND_ASSETS_DOC" "brand assets doc"
require_file "$README" "README"
require_file "$LICENSE_FILE" "LICENSE"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"
require_file "$BRANDING_CHECK" "brand assets check"
require_file "$PROTOTYPE" "ltor-prototype"

readiness_content="$(cat "$READINESS_DOC")"
branding_content="$(cat "$BRANDING_DOC")"
readme_content="$(cat "$README")"
release_notes_content="$(cat "$RELEASE_NOTES")"
rc_record_content="$(cat "$RC_RECORD")"
ui_app_content="$(cat "$UI_APP")"
ui_index_content="$(cat "$UI_INDEX")"
prototype_content="$(cat "$PROTOTYPE")"
ui_brand_content="$ui_app_content
$ui_index_content"

echo "==> Lethe Browser open-source/public-release readiness final pass"
echo "Repository: $ROOT"
echo

require_heading "$readiness_content" "# Lethe Browser Open-Source / Public-Release Readiness Final Pass"
require_heading "$readiness_content" "## Status: Open-Source/Public-Release Readiness Final Pass PREPARED — No Public Action; BLOCKED"
require_heading "$readiness_content" "## Public-Release Readiness Checklist"
require_heading "$readiness_content" "## Human Decision Handoff (Task 5)"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "does not make the repo public" \
  "does not create a GitHub release" \
  "does not upload" \
  "repo remains private" \
  "public release remains BLOCKED" \
  "downloadable app/release remains blocked" \
  "explicit human" \
  "local_rc_build_created_blocked" \
  "private-alpha only" \
  "unsigned" \
  "unnotarized" \
  "not production ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "external browsing/leak tests" \
  "NOT RUN" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "PREPARED" \
  "feature/private-alpha-github-release-draft-checklist" \
  "feature/repo-public-visibility-preflight" \
  "open-source-public-release-readiness-final-pass-check"
do
  require_pattern_in "$readiness_content" "$phrase" "readiness doc: $phrase"
done

require_pattern_in "$rc_record_content" "local_rc_build_created_blocked" "RC record category"
require_pattern_in "$branding_content" "PREPARED" "branding final pass PREPARED"
require_pattern_in "$prototype_content" "open-source-public-release-readiness-final-pass-check" "prototype check"

for asset in \
  lethe-browser-symbol.svg \
  lethe-browser-logo.svg \
  lethe-browser-favicon.svg \
  lethe-browser-icon-128.png
do
  require_file "$BRAND_DIR/$asset" "brand asset $asset"
done

for forbidden in \
  LetheSec \
  CyberHealthScore \
  cyberhealthscore.app \
  lethesec
do
  require_pattern_absent_in "$ui_brand_content" "$forbidden" "browser UI: $forbidden"
done

if command -v git >/dev/null 2>&1; then
  tracked_files="$(git -C "$ROOT" ls-files 2>/dev/null || true)"
  for pattern in '\.pem$' '\.p12$' '\.key$' 'id_rsa' 'id_ed25519'; do
    key_hits="$(printf '%s\n' "$tracked_files" | grep -Ei "$pattern" || true)"
    if [ -n "$key_hits" ]; then
      echo "error: possible private key/cert in tracked files:" >&2
      printf '%s\n' "$key_hits" >&2
      exit 1
    fi
  done
fi

secret_hits=""
while IFS= read -r f; do
  [ -n "$f" ] || continue
  case "$f" in
    *.md|*.sh|*.yml|*.yaml|*.toml|*.json|*.ts|*.tsx|*.rs|*.cpp|*.h) ;;
    *) continue ;;
  esac
  grep -Eqi 'ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|AKIA[0-9A-Z]{16}|-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----' "$f" 2>/dev/null || continue
  secret_hits="${secret_hits}${f}
"
done <<EOF
$(git -C "$ROOT" ls-files 2>/dev/null || true)
EOF

if [ -n "$secret_hits" ]; then
  echo "error: possible secret/token pattern in tracked files:" >&2
  printf '%s' "$secret_hits" >&2
  exit 1
fi

unsafe_found=0
public_scan="$readiness_content
$readme_content
$release_notes_content
$rc_record_content"
while IFS= read -r line || [ -n "$line" ]; do
  [ -n "$line" ] || continue
  for phrase in \
    untraceable \
    'guaranteed anonymous' \
    'guaranteed privacy' \
    'military-grade' \
    'fully secure' \
    'safe dark-web' \
    'anonymous browser' \
    'leak-proof browser' \
    'production-ready release'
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

if ! printf '%s' "$readme_content" | grep -q "ltor"; then
  echo "note: README may omit internal ltor identifiers (allowed)"
fi

echo
echo "Running artifact boundary check..."
"$ARTIFACT_CHECK"

echo
echo "OK: open-source/public-release readiness final pass validated (CI-safe; PREPARED; BLOCKED; private; no release; no visibility change)."
