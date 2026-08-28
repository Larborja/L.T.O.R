#!/bin/sh
# CI-safe validator for docs/private-alpha-local-release-candidate-build-record.md.
# No RC build, no network, no Tor, no CEF launch.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-release-candidate-build-record.md"
TEMPLATE="$ROOT/docs/private-alpha-local-release-candidate-build-record-template.md"
BATCH="$ROOT/docs/private-alpha-local-release-candidate-build-batch.md"
AUDIT="$ROOT/docs/private-alpha-release-safety-audit-batch.md"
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

require_file "$DOC" "RC build record doc"
require_file "$TEMPLATE" "RC build record template"
require_file "$BATCH" "RC build batch doc"
require_file "$AUDIT" "release safety audit doc"
require_file "$PROTOTYPE" "ltor-prototype"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> Lethe Browser private-alpha local release-candidate build record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha Local Release-Candidate Build Record"
require_heading "$doc_content" "## Status: Local RC Build Record EXECUTED — Result local_rc_build_created_blocked; Artifact Created Locally; BLOCKED"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "local_rc_build_created_blocked" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "build-private-alpha-local-rc.sh --build" \
  "build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip" \
  "unsigned" \
  "unnotarized" \
  "not uploaded" \
  "not a GitHub release" \
  "not public" \
  "not committed" \
  "repo remains private" \
  "public release remains BLOCKED" \
  "downloadable app/release remains blocked" \
  "release safety audit" \
  "external browsing/leak tests" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "BLOCKED" \
  "private"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "private-alpha-local-release-candidate-build-record-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-local-release-candidate-build-record-check" "prototype check"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "leak-proof browsing" \
  "CyberHealthScore"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha local RC build record validated (CI-safe; local_rc_build_created_blocked; unsigned/unnotarized; not uploaded; public release BLOCKED)."
