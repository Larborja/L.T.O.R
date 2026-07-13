#!/bin/sh
# CI-safe validator for docs/private-alpha-manual-run-results.md.
# Doc-check only. This script performs no network tests, Tor launch, CEF launch, signing,
# notarization, packaging, publishing, resource fetch, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-manual-run-results.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
MANUAL_RUN_ATTEMPT_DOC="$ROOT/docs/private-alpha-manual-run-attempt.md"
APP_CONFIRMATION_DOC="$ROOT/docs/private-alpha-local-app-confirmation.md"
VALIDATION_RESULTS_DOC="$ROOT/docs/private-alpha-local-package-validation-results.md"
FIRST_RUN_DOC="$ROOT/docs/private-alpha-local-package-first-run-notes.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha manual run results documentation and conservative safety boundaries.
CI-safe: no Tor, CEF, network, signing, notarization, packaging, publishing, or release actions.

See $DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}

require_heading() {
  content="$1"
  heading="$2"
  doc_label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: $doc_label missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "private-alpha manual run results doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
manual_run_attempt_content="$(cat "$MANUAL_RUN_ATTEMPT_DOC")"
app_confirmation_content="$(cat "$APP_CONFIRMATION_DOC")"
validation_results_content="$(cat "$VALIDATION_RESULTS_DOC")"
first_run_content="$(cat "$FIRST_RUN_DOC")"

echo "==> L.T.O.R private-alpha manual run results check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Manual Run Results" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Status: Manual Run Results Recorded" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## What Was Actually Run Manually" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## What Was Only Checked by Docs / Scripts" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Package Build / Open Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Tor Supplied / Detected Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Tor Runtime Manual Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## CEF / Private-Alpha Package Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## External Browsing Gate Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Browsing Smoke-Test Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Manual Leak-Review Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Shutdown Cleanup Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Stop / Fail-Closed Findings" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Decision: Local Private-Alpha App Status" "private-alpha-manual-run-results.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-manual-run-results.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "NOT CONFIRMED" \
  "NOT RUN" \
  "BLOCKED" \
  "PASS" \
  "What Was Actually Run Manually" \
  "What Was Only Checked by Docs / Scripts" \
  "does not fabricate" \
  "No PASS or CONFIRMED result is claimed unless the manual step was actually performed"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-manual-run-attempt.md" \
  "private-alpha-local-app-confirmation.md" \
  "private-alpha-local-package-validation-results.md" \
  "private-alpha-local-package-first-run-notes.md" \
  "tor-runtime.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

require_pattern_in "$doc_content" "private-alpha-manual-run-results-check" "doc check command"
require_pattern_in "$prototype_content" "private-alpha-manual-run-results-check" "prototype check command"
require_pattern_in "$manual_run_attempt_content" "private-alpha-manual-run-results.md" "manual run attempt cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-manual-run-results.md" "app confirmation cross-reference"
require_pattern_in "$validation_results_content" "private-alpha-manual-run-results.md" "validation results cross-reference"
require_pattern_in "$first_run_content" "private-alpha-manual-run-results.md" "first-run notes cross-reference"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "safe for high-risk" \
  "military-grade" \
  "untraceable" \
  "app confirmed for developer testing | **CONFIRMED**"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

echo "OK: private-alpha manual run results documentation validated (CI-safe; doc-check only)."
