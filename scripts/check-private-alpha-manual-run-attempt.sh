#!/bin/sh
# CI-safe validator for docs/private-alpha-manual-run-attempt.md.
# Doc-check only. This script performs no network tests, Tor launch, CEF launch, signing,
# notarization, packaging, publishing, resource fetch, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-manual-run-attempt.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
APP_CONFIRMATION_DOC="$ROOT/docs/private-alpha-local-app-confirmation.md"
FIRST_RUN_DOC="$ROOT/docs/private-alpha-local-package-first-run-notes.md"
VALIDATION_RESULTS_DOC="$ROOT/docs/private-alpha-local-package-validation-results.md"
RUNBOOK_DOC="$ROOT/docs/private-alpha-local-package-runbook.md"
USAGE_DOC="$ROOT/docs/private-alpha-usage.md"
LOCAL_PACKAGE_DOC="$ROOT/docs/private-alpha-local-package-manual-validation.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha manual run attempt checkpoint and conservative safety boundaries.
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

require_file "$DOC" "private-alpha manual run attempt doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
app_confirmation_content="$(cat "$APP_CONFIRMATION_DOC")"
first_run_content="$(cat "$FIRST_RUN_DOC")"
validation_results_content="$(cat "$VALIDATION_RESULTS_DOC")"
runbook_content="$(cat "$RUNBOOK_DOC")"
usage_content="$(cat "$USAGE_DOC")"
local_package_content="$(cat "$LOCAL_PACKAGE_DOC")"

echo "==> L.T.O.R private-alpha manual run attempt check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Manual Run Attempt" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Status: Manual Run Attempt Checkpoint Only" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Scope" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Required Upstream Checks" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Local Environment Prerequisites" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Required Local Inputs" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Manual Run Attempt Plan" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Manual Command Checklist" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Package Build / Open Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Tor Supplied / Detected Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Tor Runtime Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## CEF / Private-Alpha Package Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## External Browsing Gate Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Browsing Smoke-Test Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Manual Leak-Review Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Shutdown Cleanup Observation" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Stop / Fail-Closed Findings" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Issues Found" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Follow-Up Actions" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Decision: Local Private-Alpha App Status" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-manual-run-attempt.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-manual-run-attempt.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "manual run attempt checkpoint only" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "developer-supplied" \
  "not bundled" \
  "external" \
  "not added" \
  "notarization" \
  "GitHub release automation" \
  "third-party binary downloads" \
  "manual/out-of-band" \
  "gated and fail-closed" \
  "Clearnet fallback" \
  "denied" \
  "proxy bypass" \
  "PASS" \
  "FAIL" \
  "NOT RUN" \
  "BLOCKED" \
  "NEEDS REVIEW" \
  "PENDING" \
  "CONFIRMED" \
  "NOT CONFIRMED" \
  "No PASS or CONFIRMED result may be marked unless the manual step was actually performed and observed" \
  "Passing doc checks does not mean the app was built or opened" \
  "defaults to NOT RUN / PENDING unless real manual evidence exists" \
  "fabricate"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-app-confirmation.md" \
  "private-alpha-local-package-first-run-notes.md" \
  "private-alpha-local-package-validation-results.md" \
  "private-alpha-local-package-runbook.md" \
  "private-alpha-final-review-notes.md" \
  "private-alpha-distribution-blockers.md" \
  "private-alpha-release-readiness-review.md" \
  "private-alpha-usage.md" \
  "private-alpha-local-package-manual-validation.md" \
  "private-alpha-network-leak-manual-validation.md" \
  "private-alpha-tor-browsing-smoke-test.md" \
  "local-macos-alpha-package.md" \
  "local-alpha-runtime-validation.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-manual-run-attempt-check" \
  "private-alpha-local-app-confirmation-check" \
  "private-alpha-local-package-first-run-notes-check" \
  "private-alpha-local-package-validation-results-check" \
  "private-alpha-local-package-runbook-check" \
  "private-alpha-final-review-notes-check" \
  "private-alpha-distribution-blockers-check" \
  "private-alpha-release-readiness-review-check" \
  "private-alpha-usage-docs-check" \
  "private-alpha-tor-runtime-safety-review-check" \
  "macos-private-alpha-tor-enabled-package-check" \
  "private-alpha-local-package-manual-validation-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "Stop / Fail-Closed Findings" "stop/fail-closed findings section"
require_pattern_in "$doc_content" "feature/private-alpha-local-env-validation-results" "next branch name"
require_pattern_in "$prototype_content" "private-alpha-manual-run-attempt-check" "prototype check command"
require_pattern_in "$cef_enforcement_content" "private-alpha-manual-run-attempt.md" "cef enforcement cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-manual-run-attempt.md" "app confirmation cross-reference"
require_pattern_in "$first_run_content" "private-alpha-manual-run-attempt.md" "first-run notes cross-reference"
require_pattern_in "$validation_results_content" "private-alpha-manual-run-attempt.md" "validation results cross-reference"
require_pattern_in "$runbook_content" "private-alpha-manual-run-attempt.md" "runbook cross-reference"
require_pattern_in "$usage_content" "private-alpha-manual-run-attempt.md" "usage doc cross-reference"
require_pattern_in "$local_package_content" "private-alpha-manual-run-attempt.md" "local package manual validation cross-reference"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "safe for high-risk" \
  "military-grade" \
  "untraceable"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

echo "OK: private-alpha manual run attempt checkpoint validated (CI-safe; doc-check only)."
