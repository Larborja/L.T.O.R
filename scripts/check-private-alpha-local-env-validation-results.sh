#!/bin/sh
# CI-safe validator for docs/private-alpha-local-env-validation-results.md.
# Doc-check only. This script performs no network tests, Tor launch, CEF launch, signing,
# notarization, packaging, publishing, resource fetch, download, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-env-validation-results.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
ENV_SETUP_DOC="$ROOT/docs/private-alpha-local-env-setup-guide.md"
MANUAL_RUN_RESULTS_DOC="$ROOT/docs/private-alpha-manual-run-results.md"
MANUAL_RUN_ATTEMPT_DOC="$ROOT/docs/private-alpha-manual-run-attempt.md"
APP_CONFIRMATION_DOC="$ROOT/docs/private-alpha-local-app-confirmation.md"
VALIDATION_RESULTS_DOC="$ROOT/docs/private-alpha-local-package-validation-results.md"
FIRST_RUN_DOC="$ROOT/docs/private-alpha-local-package-first-run-notes.md"
RUNBOOK_DOC="$ROOT/docs/private-alpha-local-package-runbook.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
LOCAL_PACKAGE_DOC="$ROOT/docs/local-macos-alpha-package.md"
LOCAL_ALPHA_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
CEF_WIRE_UP_DOC="$ROOT/docs/private-alpha-local-cef-env-wire-up.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha local environment validation-results documentation and conservative safety boundaries.
CI-safe: no Tor, CEF, network, signing, notarization, packaging, publishing, download, or release actions.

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

require_file "$DOC" "private-alpha local env validation results doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
env_setup_content="$(cat "$ENV_SETUP_DOC")"
manual_run_results_content="$(cat "$MANUAL_RUN_RESULTS_DOC")"
manual_run_attempt_content="$(cat "$MANUAL_RUN_ATTEMPT_DOC")"
app_confirmation_content="$(cat "$APP_CONFIRMATION_DOC")"
validation_results_content="$(cat "$VALIDATION_RESULTS_DOC")"
first_run_content="$(cat "$FIRST_RUN_DOC")"
runbook_content="$(cat "$RUNBOOK_DOC")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
tor_runtime_content="$(cat "$TOR_RUNTIME_DOC")"
local_package_content="$(cat "$LOCAL_PACKAGE_DOC")"
local_alpha_content="$(cat "$LOCAL_ALPHA_DOC")"
cef_wire_up_content="$(cat "$CEF_WIRE_UP_DOC")"

echo "==> L.T.O.R private-alpha local env validation results check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local Environment Validation Results" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Status: Local Environment Validation-Results Only" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Scope" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Previous Blockers" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Verification Commands Used" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Tor Environment Result" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## CEF Environment Result" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Package Artifact / Build Environment Result" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Environment Variable Summary" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Stop / Fail-Closed Findings" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Issues Found" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Follow-Up Actions" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Decision: Local Environment Readiness" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Impact on Local Private-Alpha App Status" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-local-env-validation-results.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-local-env-validation-results.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "local environment validation-results only" \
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
  "LTOR_TOR_BINARY" \
  "LTOR_CEF_ROOT" \
  "NOT RUN" \
  "PENDING" \
  "BLOCKED" \
  "PASS" \
  "FAIL" \
  "NEEDS REVIEW" \
  "CONFIRMED" \
  "NOT CONFIRMED" \
  "Passing env result docs/checks does not mean the app is confirmed" \
  "defaults to NOT RUN / PENDING unless real manual evidence exists" \
  "fabricate" \
  "Stop / Fail-Closed Findings"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-env-setup-guide.md" \
  "private-alpha-manual-run-results.md" \
  "private-alpha-manual-run-attempt.md" \
  "private-alpha-local-app-confirmation.md" \
  "private-alpha-local-package-runbook.md" \
  "local-macos-alpha-package.md" \
  "local-alpha-runtime-validation.md" \
  "tor-runtime.md" \
  "cef-enforcement-plan.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-local-env-validation-results-check" \
  "private-alpha-local-env-setup-guide-check" \
  "private-alpha-manual-run-results-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "feature/private-alpha-local-tor-env-wire-up" "next branch name"
require_pattern_in "$prototype_content" "private-alpha-local-env-validation-results-check" "prototype check command"
require_pattern_in "$env_setup_content" "private-alpha-local-env-validation-results.md" "env setup guide cross-reference"
require_pattern_in "$manual_run_results_content" "private-alpha-local-env-validation-results.md" "manual run results cross-reference"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-env-validation-results.md" "manual run attempt cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-local-env-validation-results.md" "app confirmation cross-reference"
require_pattern_in "$validation_results_content" "private-alpha-local-env-validation-results.md" "validation results cross-reference"
require_pattern_in "$first_run_content" "private-alpha-local-env-validation-results.md" "first-run notes cross-reference"
require_pattern_in "$runbook_content" "private-alpha-local-env-validation-results.md" "runbook cross-reference"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-env-validation-results.md" "cef enforcement cross-reference"
require_pattern_in "$tor_runtime_content" "private-alpha-local-env-validation-results.md" "tor runtime cross-reference"
require_pattern_in "$local_package_content" "private-alpha-local-env-validation-results.md" "local macos alpha package cross-reference"
require_pattern_in "$local_alpha_content" "private-alpha-local-env-validation-results.md" "local alpha runtime validation cross-reference"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-tor-env-wire-up.md" "cef wire-up cross-reference to tor wire-up"
require_pattern_in "$doc_content" "private-alpha-local-cef-env-wire-up.md" "env validation cross-reference to CEF wire-up"
require_pattern_in "$doc_content" "private-alpha-local-tor-env-wire-up.md" "env validation cross-reference to tor wire-up"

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

echo "OK: private-alpha local env validation results documentation validated (CI-safe; doc-check only)."
