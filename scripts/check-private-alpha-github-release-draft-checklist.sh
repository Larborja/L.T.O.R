#!/bin/sh
# CI-safe validator for private-alpha GitHub release draft checklist batch.
# No network, Tor, CEF launch, signing, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
CHECKLIST="$ROOT/docs/private-alpha-github-release-draft-checklist.md"
DRAFT_BODY="$ROOT/docs/private-alpha-github-release-draft-body.md"
ARTIFACT_INSTRUCTIONS="$ROOT/docs/private-alpha-github-release-artifact-instructions.md"
APPROVAL_GATES="$ROOT/docs/private-alpha-human-release-approval-gates.md"
READINESS="$ROOT/docs/open-source-public-release-readiness-final-pass.md"
BRANDING="$ROOT/docs/lethe-browser-release-branding-final-pass.md"
RC_RECORD="$ROOT/docs/private-alpha-local-release-candidate-build-record.md"
AUDIT="$ROOT/docs/private-alpha-release-safety-audit-batch.md"
SMOKE="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
CEF_RECORD="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
SOCKS_RECORD="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
BOOTSTRAP_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"
PACKAGING_WARNINGS="$ROOT/docs/private-alpha-standalone-packaging-warning-batch.md"
RELEASE_NOTES="$ROOT/docs/private-alpha-release-notes-template.md"
PACKAGING_CHECKLIST="$ROOT/docs/private-alpha-packaging-checklist.md"
README="$ROOT/README.md"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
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

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|not claim|not production|no production|not intended|must not|forbidden|blocked|NOT RUN|NOT CREATED|NOT PERFORMED|DO NOT RUN|draft only|checklist only|explicit human|negative warning|not leak-proof|not for high-risk|not uploaded|not a GitHub release|not public|PREPARED|PENDING'
}

check_unsafe_line() {
  line="$1"; phrase="$2"
  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then return 0; fi
  if is_negated_context "$line"; then return 0; fi
  echo "error: unsafe standalone claim ($phrase): $line" >&2
  return 1
}

require_file "$CHECKLIST" "release draft checklist"
require_file "$DRAFT_BODY" "release draft body"
require_file "$ARTIFACT_INSTRUCTIONS" "artifact instructions"
require_file "$APPROVAL_GATES" "human approval gates"
require_file "$READINESS" "public-release readiness doc"
require_file "$BRANDING" "branding final pass doc"
require_file "$RC_RECORD" "RC build record"
require_file "$AUDIT" "release safety audit"
require_file "$SMOKE" "smoke record"
require_file "$CEF_RECORD" "CEF proxy record"
require_file "$SOCKS_RECORD" "SOCKS record"
require_file "$BOOTSTRAP_RECORD" "bootstrap record"
require_file "$PACKAGING_WARNINGS" "packaging warnings batch"
require_file "$RELEASE_NOTES" "release notes template"
require_file "$PACKAGING_CHECKLIST" "packaging checklist"
require_file "$README" "README"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"

checklist_content="$(cat "$CHECKLIST")"
draft_body_content="$(cat "$DRAFT_BODY")"
artifact_instructions_content="$(cat "$ARTIFACT_INSTRUCTIONS")"
approval_gates_content="$(cat "$APPROVAL_GATES")"
bootstrap_content="$(cat "$BOOTSTRAP_RECORD")"
socks_content="$(cat "$SOCKS_RECORD")"
cef_content="$(cat "$CEF_RECORD")"
smoke_content="$(cat "$SMOKE")"
rc_record_content="$(cat "$RC_RECORD")"
readme_content="$(cat "$README")"
ui_app_content="$(cat "$UI_APP")"
ui_index_content="$(cat "$UI_INDEX")"
prototype_content="$(cat "$PROTOTYPE")"

ui_brand_content="$ui_app_content
$ui_index_content"

echo "==> Lethe Browser private-alpha GitHub release draft checklist"
echo "Repository: $ROOT"
echo

require_heading "$checklist_content" "# Lethe Browser Private-Alpha GitHub Release Draft Checklist"
require_heading "$checklist_content" "## Status: Private-Alpha GitHub Release Draft Checklist PREPARED — No Release; BLOCKED"
require_heading "$draft_body_content" "## Title suggestion"
require_heading "$artifact_instructions_content" "## Future Manual Commands — Do Not Run On This Branch"
require_heading "$approval_gates_content" "## Actions Requiring Explicit Maintainer Approval"

for phrase in \
  "does not create a GitHub release" \
  "does not upload" \
  "does not make the repo public" \
  "does not sign or notarize" \
  "GitHub release draft checklist only" \
  "draft/checklist only" \
  "Release remains blocked" \
  "repo remains private" \
  "generated/ignored/not committed" \
  "unsigned" \
  "unnotarized" \
  "private-alpha only" \
  "local testing only" \
  "not production ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "external browsing/leak tests have not been run" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "local_rc_build_created_blocked" \
  "human approval required" \
  "artifact checksum verification" \
  "Public release" \
  "until explicit human approval" \
  "explicit human approval" \
  "private-alpha-github-release-draft-checklist-check"
do
  require_pattern_in "$checklist_content" "$phrase" "checklist doc: $phrase"
done

require_pattern_in "$draft_body_content" "Lethe Browser private alpha RC — unsigned local test build" "draft title"
require_pattern_in "$draft_body_content" "DRAFT TEMPLATE ONLY" "draft template marker"
require_pattern_in "$artifact_instructions_content" "build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip" "artifact path"
require_pattern_in "$artifact_instructions_content" "DO NOT RUN ON THIS BRANCH" "do not run marker"
require_pattern_in "$artifact_instructions_content" "# gh release create" "commented gh release create"
require_pattern_in "$approval_gates_content" "keep repo private" "default keep private"
require_pattern_in "$approval_gates_content" "do not release" "default do not release"
require_pattern_in "$prototype_content" "private-alpha-github-release-draft-checklist-check" "prototype check"

require_pattern_in "$bootstrap_content" "pass_limited_bootstrap_observed" "bootstrap record"
require_pattern_in "$socks_content" "pass_socks_ready" "SOCKS record"
require_pattern_in "$cef_content" "pass_cef_proxy_ready" "CEF record"
require_pattern_in "$smoke_content" "pass_local_app_tor_proxy_smoke" "smoke record"
require_pattern_in "$rc_record_content" "local_rc_build_created_blocked" "RC record"

for forbidden in LetheSec CyberHealthScore cyberhealthscore.app lethesec; do
  require_pattern_absent_in "$ui_brand_content" "$forbidden" "browser UI: $forbidden"
done

unsafe_found=0
public_scan="$checklist_content
$draft_body_content
$artifact_instructions_content
$approval_gates_content"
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
echo "OK: private-alpha GitHub release draft checklist validated (CI-safe; PREPARED; BLOCKED; private; no release; no upload)."
