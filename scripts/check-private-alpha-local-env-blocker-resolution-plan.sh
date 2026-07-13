#!/bin/sh
# CI-safe validator for docs/private-alpha-local-env-blocker-resolution-plan.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-env-blocker-resolution-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
ENV_RECHECK_DOC="$ROOT/docs/private-alpha-local-env-recheck.md"
TOR_WIRE_UP_DOC="$ROOT/docs/private-alpha-local-tor-env-wire-up.md"
CEF_WIRE_UP_DOC="$ROOT/docs/private-alpha-local-cef-env-wire-up.md"
ENV_VALIDATION_DOC="$ROOT/docs/private-alpha-local-env-validation-results.md"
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
MACOS_TOR_PACKAGE_DOC="$ROOT/docs/macos-private-alpha-tor-enabled-package.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha local environment blocker-resolution plan documentation and conservative safety boundaries.
CI-safe by default: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open, network,
signing, notarization, packaging, publishing, download, or release actions.

See $DOC
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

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

require_file "$DOC" "private-alpha local env blocker-resolution plan doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
env_recheck_content="$(cat "$ENV_RECHECK_DOC")"
tor_wire_up_content="$(cat "$TOR_WIRE_UP_DOC")"
cef_wire_up_content="$(cat "$CEF_WIRE_UP_DOC")"
env_validation_content="$(cat "$ENV_VALIDATION_DOC")"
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
macos_tor_package_content="$(cat "$MACOS_TOR_PACKAGE_DOC")"

echo "==> L.T.O.R private-alpha local env blocker-resolution plan"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local Environment Blocker-Resolution Plan" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Status: Blocker-Resolution Plan Only" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Scope" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Current Blockers" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Resolution Order" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## CEF Blocker Resolution Checklist" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Tor Blocker Resolution Checklist" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Artifact Review Checklist" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Local Diagnostics to Rerun" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## What Remains Manual" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Result Recording Rules" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Decision Gate for App-Run Retry" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-local-env-blocker-resolution-plan.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-local-env-blocker-resolution-plan.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "blocker-resolution plan only" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "developer-supplied" \
  "external" \
  "not bundled" \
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
  "no Tor download" \
  "no CEF download" \
  "Passing blocker-resolution plan docs/checks does not mean the app is confirmed" \
  "NOT RUN" \
  "PENDING" \
  "BLOCKED" \
  "PASS" \
  "FAIL" \
  "NEEDS REVIEW" \
  "CONFIRMED" \
  "NOT CONFIRMED" \
  "READY" \
  "NOT READY" \
  "fabricate" \
  "Stop / Fail-Closed Conditions" \
  "Decision Gate for App-Run Retry"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-env-recheck.md" \
  "private-alpha-local-tor-env-wire-up.md" \
  "private-alpha-local-cef-env-wire-up.md" \
  "private-alpha-local-env-validation-results.md" \
  "private-alpha-local-env-setup-guide.md" \
  "private-alpha-manual-run-results.md" \
  "private-alpha-local-app-confirmation.md" \
  "private-alpha-local-package-runbook.md" \
  "macos-private-alpha-tor-enabled-package.md" \
  "local-macos-alpha-package.md" \
  "local-alpha-runtime-validation.md" \
  "tor-runtime.md" \
  "cef-enforcement-plan.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-local-env-blocker-resolution-plan-check" \
  "private-alpha-local-env-recheck-check" \
  "private-alpha-local-tor-env-wire-up-check" \
  "private-alpha-local-cef-env-wire-up-check" \
  "private-alpha-local-env-validation-results-check" \
  "private-alpha-local-env-setup-guide-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "private-alpha-local-env-blocker-follow-up.md" "blocker plan cross-reference to follow-up"
require_pattern_in "$doc_content" "private-alpha-local-prereq-install-notes.md" "blocker plan cross-reference to prereq notes"
require_pattern_in "$doc_content" "private-alpha-local-prereq-blocked-record.md" "blocker plan cross-reference to blocked record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-local-setup-guide.md" "blocker plan cross-reference to setup guide"
require_pattern_in "$doc_content" "private-alpha-local-prereq-setup-status-record.md" "blocker plan cross-reference to setup status record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-manual-action-checklist.md" "blocker plan cross-reference to manual action checklist record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-action-status-record.md" "blocker plan cross-reference to action status record record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-final-blocked-summary.md" "blocker plan cross-reference to final blocked summary record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-recheck.md" "blocker plan cross-reference to prereq recheck record record"
require_pattern_in "$doc_content" "feature/private-alpha-app-run-retry" "next branch name prereq-recheck"
require_pattern_in "$doc_content" "Pause app-run work" "next branch name prereq-manual-action-checklist"
require_pattern_in "$prototype_content" "private-alpha-local-env-blocker-resolution-plan-check" "prototype check command"
require_pattern_in "$env_recheck_content" "private-alpha-local-env-blocker-resolution-plan.md" "env recheck cross-reference"
require_pattern_in "$tor_wire_up_content" "private-alpha-local-env-blocker-resolution-plan.md" "tor wire-up cross-reference"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-env-blocker-resolution-plan.md" "cef wire-up cross-reference"
require_pattern_in "$env_validation_content" "private-alpha-local-env-blocker-resolution-plan.md" "env validation results cross-reference"
require_pattern_in "$env_setup_content" "private-alpha-local-env-blocker-resolution-plan.md" "env setup guide cross-reference"
require_pattern_in "$manual_run_results_content" "private-alpha-local-env-blocker-resolution-plan.md" "manual run results cross-reference"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-env-blocker-resolution-plan.md" "manual run attempt cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-local-env-blocker-resolution-plan.md" "app confirmation cross-reference"
require_pattern_in "$validation_results_content" "private-alpha-local-env-blocker-resolution-plan.md" "validation results cross-reference"
require_pattern_in "$first_run_content" "private-alpha-local-env-blocker-resolution-plan.md" "first-run notes cross-reference"
require_pattern_in "$runbook_content" "private-alpha-local-env-blocker-resolution-plan.md" "runbook cross-reference"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-env-blocker-resolution-plan.md" "cef enforcement cross-reference"
require_pattern_in "$tor_runtime_content" "private-alpha-local-env-blocker-resolution-plan.md" "tor runtime cross-reference"
require_pattern_in "$local_package_content" "private-alpha-local-env-blocker-resolution-plan.md" "local macos alpha package cross-reference"
require_pattern_in "$local_alpha_content" "private-alpha-local-env-blocker-resolution-plan.md" "local alpha runtime validation cross-reference"
require_pattern_in "$macos_tor_package_content" "private-alpha-local-env-blocker-resolution-plan.md" "macos tor package cross-reference"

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

if git -C "$ROOT" ls-files | grep -Eiq '(^|/)tor-real$|(^|/)tor\.exe$|/tor-browser/|third_party_local/tor/'; then
  echo "error: tracked Tor binary files detected in git index" >&2
  exit 1
fi

if git -C "$ROOT" ls-files | grep -Eiq 'libcef\.(dylib|so|dll)$|Chromium Embedded Framework|cef_binary_.*/Release/'; then
  echo "error: tracked CEF SDK binary files detected in git index" >&2
  exit 1
fi

echo "OK: private-alpha local env blocker-resolution plan documentation validated (CI-safe; doc-check only)."
