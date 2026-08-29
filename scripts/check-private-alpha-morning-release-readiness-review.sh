#!/bin/sh
# CI-safe validator for Lethe Browser private-alpha morning release readiness review.
# No network, Tor, CEF launch, signing, upload, release, or visibility change.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
REVIEW="$ROOT/docs/private-alpha-morning-release-readiness-review.md"
TESTING_PLAN="$ROOT/docs/private-alpha-private-testing-plan.md"
DECISION_MATRIX="$ROOT/docs/private-alpha-release-public-decision-matrix.md"
BOOTSTRAP="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"
SOCKS="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
CEF_PROXY="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
SMOKE="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
PACKAGING="$ROOT/docs/private-alpha-standalone-packaging-warning-batch.md"
RC_RECORD="$ROOT/docs/private-alpha-local-release-candidate-build-record.md"
SAFETY_AUDIT="$ROOT/docs/private-alpha-release-safety-audit-batch.md"
BRANDING="$ROOT/docs/lethe-browser-release-branding-final-pass.md"
READINESS="$ROOT/docs/open-source-public-release-readiness-final-pass.md"
DRAFT_CHECKLIST="$ROOT/docs/private-alpha-github-release-draft-checklist.md"
APPROVAL_GATES="$ROOT/docs/private-alpha-human-release-approval-gates.md"
VISIBILITY_PREFLIGHT="$ROOT/docs/repo-public-visibility-preflight.md"
SAFETY_CHECKLIST="$ROOT/docs/repo-public-source-artifact-safety-checklist.md"
README="$ROOT/README.md"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
VISIBILITY_CHECK="$ROOT/scripts/check-repo-public-visibility-preflight.sh"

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
    'does not guarantee|does not claim|not claim|not production|no production|not intended|must not|forbidden|blocked|NOT RUN|NOT CREATED|NOT PERFORMED|DO NOT RUN|review only|checklist only|plan only|matrix only|explicit human|not leak-proof|not for high-risk|not uploaded|not a GitHub release|not public|PREPARED|PENDING|no visibility change|remains private|requires explicit|continue private testing'
}

check_unsafe_line() {
  line="$1"; phrase="$2"
  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then return 0; fi
  if is_negated_context "$line"; then return 0; fi
  echo "error: unsafe standalone claim ($phrase): $line" >&2
  return 1
}

require_file "$REVIEW" "morning review doc"
require_file "$TESTING_PLAN" "private testing plan"
require_file "$DECISION_MATRIX" "decision matrix"
require_file "$BOOTSTRAP" "bootstrap record"
require_file "$SOCKS" "SOCKS record"
require_file "$CEF_PROXY" "CEF proxy record"
require_file "$SMOKE" "smoke record"
require_file "$PACKAGING" "packaging batch"
require_file "$RC_RECORD" "RC record"
require_file "$SAFETY_AUDIT" "safety audit"
require_file "$BRANDING" "branding final pass"
require_file "$READINESS" "public readiness"
require_file "$DRAFT_CHECKLIST" "draft checklist"
require_file "$APPROVAL_GATES" "approval gates"
require_file "$VISIBILITY_PREFLIGHT" "visibility preflight"
require_file "$SAFETY_CHECKLIST" "artifact safety checklist"
require_file "$README" "README"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"
require_file "$VISIBILITY_CHECK" "visibility preflight check"

review_content="$(cat "$REVIEW")"
plan_content="$(cat "$TESTING_PLAN")"
matrix_content="$(cat "$DECISION_MATRIX")"
readme_content="$(cat "$README")"
prototype_content="$(cat "$PROTOTYPE")"
ui_brand_content="$(cat "$UI_APP")
$(cat "$UI_INDEX")"

echo "==> Lethe Browser private-alpha morning release readiness review"
echo "Repository: $ROOT"
echo

require_heading "$review_content" "# Lethe Browser Private-Alpha Morning Release Readiness Review"
require_heading "$review_content" "## Status: Morning Release Readiness Review PREPARED — Default Continue Private Testing; BLOCKED"
require_heading "$review_content" "## 1. Readiness-chain review"
require_heading "$review_content" "## 2. Local RC artifact and boundary review"
require_heading "$review_content" "## 3. Release wording and warning review"
require_heading "$review_content" "## 4. Brand and UI separation review"
require_heading "$review_content" "## 5. Source-control, secrets, and public-visibility review"

require_heading "$plan_content" "# Lethe Browser Private-Alpha Private Testing Plan"
require_heading "$matrix_content" "# Lethe Browser Private-Alpha Release / Public Decision Matrix"

for phrase in \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "local_rc_build_created_blocked" \
  "PREPARED" \
  "Continue private testing" \
  "does not guarantee anonymity" \
  "external browsing/leak tests have not been run" \
  "not production ready" \
  "repo remains private" \
  "Public release" \
  "BLOCKED" \
  "generated/ignored/not committed" \
  "private-alpha-morning-release-readiness-review-check" \
  "feature/private-alpha-github-release-draft-preflight" \
  "feature/repo-public-visibility-human-approved-action" \
  "feature/private-alpha-controlled-leak-test-plan"
do
  require_pattern_in "$review_content" "$phrase" "morning review: $phrase"
done

require_pattern_in "$plan_content" "What Must Not Be Tested Yet" "testing plan: forbidden section"
require_pattern_in "$plan_content" "external browsing/leak testing requires" "testing plan: leak test separate"
require_pattern_in "$matrix_content" "Option A" "matrix: Option A"
require_pattern_in "$matrix_content" "Continue private testing" "matrix: default"
require_pattern_in "$matrix_content" "feature/private-alpha-github-release-draft-preflight" "matrix: release preflight branch"
require_pattern_in "$prototype_content" "private-alpha-morning-release-readiness-review-check" "prototype check"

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
scan_content="$review_content
$plan_content
$matrix_content
$readme_content"
while IFS= read -r line || [ -n "$line" ]; do
  [ -n "$line" ] || continue
  for phrase in \
    'anonymous browser' \
    'guaranteed privacy' \
    'secure dark-web browser' \
    'safe for high-risk browsing' \
    'production-ready release' \
    'leak-proof browser' \
    'military-grade' \
    'fully secure' \
    'impossible to track'
  do
    if ! check_unsafe_line "$line" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$scan_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo
echo "Running artifact boundary check..."
"$ARTIFACT_CHECK"

echo
echo "OK: private-alpha morning release readiness review validated (CI-safe; PREPARED; BLOCKED; private; default continue private testing; no release; no upload)."
