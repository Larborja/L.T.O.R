#!/bin/sh
# CI-safe validator for docs/private-alpha-local-release-candidate-build-record-template.md.
# No RC build, no signing, no upload.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-release-candidate-build-record-template.md"
BATCH="$ROOT/docs/private-alpha-local-release-candidate-build-batch.md"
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

require_file "$DOC" "RC build record template"
require_file "$BATCH" "RC build batch doc"
require_file "$PROTOTYPE" "ltor-prototype"

doc_content="$(cat "$DOC")"
batch_content="$(cat "$BATCH")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> Lethe Browser private-alpha local RC build record template"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha Local Release-Candidate Build Record — Template"
require_heading "$doc_content" "## Status: Local RC Build Record TEMPLATE — NOT YET BUILT; BLOCKED"
require_heading "$doc_content" "## Commands To Be Used (When Record Branch Runs)"
require_heading "$doc_content" "## Gates To Be Used (All Must Be Satisfied)"
require_heading "$doc_content" "## Evidence Fields To Record (Fill When Record Branch Executes)"
require_heading "$doc_content" "## Strict Safety (Template Must Preserve)"
require_heading "$doc_content" "## Next-Run Checklist"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "template only" \
  "NOT YET BUILT" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "PREPARED" \
  "BLOCKED" \
  "private" \
  "NOT RUN" \
  "unsigned" \
  "unnotarized" \
  "not_uploaded" \
  "not_github_release" \
  "not_committed" \
  "release_safety_audit" \
  "local_rc_build_created_blocked" \
  "inconclusive_rc_not_built" \
  "fail_precondition" \
  "fail_build" \
  "fail_safety" \
  "Do not fill in fake live results" \
  "TBD" \
  "build-private-alpha-local-rc.sh" \
  "build/private-alpha-release-candidate" \
  "private-alpha-local-release-candidate-build-record-template-check"
do
  require_pattern_in "$doc_content" "$phrase" "template wording: $phrase"
done

require_pattern_in "$batch_content" "private-alpha-local-release-candidate-build-record-template.md" "batch template ref"
require_pattern_in "$prototype_content" "private-alpha-local-release-candidate-build-record-template-check" "prototype template check"

echo
echo "OK: private-alpha local RC build record template validated (CI-safe; template only; BLOCKED; private)."
