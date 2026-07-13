#!/bin/sh
# CI-safe validator for docs/private-alpha-local-app-run-retry.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-app-run-retry.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
PREREQ_RECHECK_DOC="$ROOT/docs/private-alpha-local-prereq-recheck.md"
FINAL_BLOCKED_DOC="$ROOT/docs/private-alpha-local-prereq-final-blocked-summary.md"
MANUAL_RUN_RESULTS_DOC="$ROOT/docs/private-alpha-manual-run-results.md"
MANUAL_RUN_ATTEMPT_DOC="$ROOT/docs/private-alpha-manual-run-attempt.md"
APP_CONFIRMATION_DOC="$ROOT/docs/private-alpha-local-app-confirmation.md"
RUNBOOK_DOC="$ROOT/docs/private-alpha-local-package-runbook.md"
TOR_WIRE_UP_DOC="$ROOT/docs/private-alpha-local-tor-env-wire-up.md"
CEF_WIRE_UP_DOC="$ROOT/docs/private-alpha-local-cef-env-wire-up.md"
ENV_RECHECK_DOC="$ROOT/docs/private-alpha-local-env-recheck.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
LOCAL_ALPHA_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
LOCAL_DIAGNOSTICS=0

usage() {
  cat <<EOF
Usage: $0 [--help] [--local-diagnostics]

Validates private-alpha local app-run retry documentation and conservative safety boundaries.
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
    --local-diagnostics)
      LOCAL_DIAGNOSTICS=1
      shift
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

require_file "$DOC" "private-alpha local app-run retry doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
prereq_recheck_content="$(cat "$PREREQ_RECHECK_DOC")"
final_blocked_content="$(cat "$FINAL_BLOCKED_DOC")"
manual_run_results_content="$(cat "$MANUAL_RUN_RESULTS_DOC")"
manual_run_attempt_content="$(cat "$MANUAL_RUN_ATTEMPT_DOC")"
app_confirmation_content="$(cat "$APP_CONFIRMATION_DOC")"
runbook_content="$(cat "$RUNBOOK_DOC")"
tor_wire_up_content="$(cat "$TOR_WIRE_UP_DOC")"
cef_wire_up_content="$(cat "$CEF_WIRE_UP_DOC")"
env_recheck_content="$(cat "$ENV_RECHECK_DOC")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
tor_runtime_content="$(cat "$TOR_RUNTIME_DOC")"
local_alpha_content="$(cat "$LOCAL_ALPHA_DOC")"

echo "==> L.T.O.R private-alpha local app-run retry"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local App-Run Retry" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Status: App-Run Retry Only" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Scope" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Branch Discipline" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Prerequisite State (From Previous Branch)" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Pre-Run Diagnostics Actually Run" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Build Blocker Findings (Pre-Retry)" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## App-Run Retry Path Selected" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## What Was Actually Run Manually" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## First-Window Attempt Summary (Recorded)" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Tor / CEF / Package Status" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## What This Retry Does Not Confirm" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Result Recording Rules" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-local-app-run-retry.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-local-app-run-retry.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "app-run retry only" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "developer-supplied" \
  "external" \
  "not bundled" \
  "LTOR_TOR_BINARY" \
  "LTOR_CEF_ROOT" \
  "attempt-window" \
  "L.T.O.R CEF Dev.app" \
  "tor_spawn_attempted" \
  "Keychain" \
  "Chromium Safe Storage" \
  "userCanceledErr" \
  "ATTEMPTED" \
  "DENIED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "keychain_integration_used_by_ltor: false" \
  "confirm the app" \
  "Browsing works" \
  "Tor bootstrap" \
  "Proxy application" \
  "Leak safety" \
  "NOT RUN" \
  "PENDING" \
  "BLOCKED" \
  "PASS" \
  "FAIL" \
  "NEEDS REVIEW" \
  "CONFIRMED" \
  "NOT CONFIRMED" \
  "Fabricating" \
  "Stop / Fail-Closed Conditions"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-prereq-recheck.md" \
  "private-alpha-local-prereq-final-blocked-summary.md" \
  "private-alpha-manual-run-attempt.md" \
  "private-alpha-manual-run-results.md" \
  "private-alpha-local-app-confirmation.md" \
  "private-alpha-local-package-runbook.md" \
  "private-alpha-local-tor-env-wire-up.md" \
  "private-alpha-local-cef-env-wire-up.md" \
  "private-alpha-local-env-recheck.md" \
  "local-alpha-runtime-validation.md" \
  "cef-enforcement-plan.md" \
  "tor-runtime.md" \
  "run-local-cef-demo.sh"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-local-app-run-retry-check" \
  "private-alpha-local-prereq-recheck-check" \
  "private-alpha-manual-run-attempt-check" \
  "private-alpha-manual-run-results-check" \
  "private-alpha-local-app-confirmation-check" \
  "private-alpha-local-package-runbook-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "feature/private-alpha-app-run-retry-keychain-failure-record" "next branch name keychain-failure-record"
require_pattern_in "$doc_content" "feature/cef-keychain-safe-storage-avoidance" "follow-up fix branch keychain-safe-storage-avoidance"
require_pattern_in "$prototype_content" "private-alpha-local-app-run-retry-check" "prototype check command"

require_pattern_in "$prereq_recheck_content" "feature/private-alpha-app-run-retry" "prereq recheck next branch cross-reference"
require_pattern_in "$manual_run_results_content" "private-alpha-local-app-run-retry.md" "manual run results cross-reference"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-app-run-retry.md" "manual run attempt cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-local-app-run-retry.md" "app confirmation cross-reference"
require_pattern_in "$runbook_content" "private-alpha-local-app-run-retry.md" "runbook cross-reference"
require_pattern_in "$tor_wire_up_content" "private-alpha-local-app-run-retry.md" "tor wire-up cross-reference"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-app-run-retry.md" "cef wire-up cross-reference"
require_pattern_in "$env_recheck_content" "private-alpha-local-app-run-retry.md" "env recheck cross-reference"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-app-run-retry.md" "cef enforcement cross-reference"
require_pattern_in "$tor_runtime_content" "private-alpha-local-app-run-retry.md" "tor runtime cross-reference"
require_pattern_in "$local_alpha_content" "private-alpha-local-app-run-retry.md" "local alpha runtime validation cross-reference"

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

if [ "$LOCAL_DIAGNOSTICS" -eq 1 ]; then
  echo "--> Optional local diagnostics (non-failing)"
  if [ -n "${LTOR_TOR_BINARY:-}" ] && [ -x "${LTOR_TOR_BINARY}" ]; then
    echo "LTOR_TOR_BINARY executable (PASS — diagnostics only)"
  else
    echo "LTOR_TOR_BINARY missing or not executable (BLOCKED — diagnostics only; non-failing)"
  fi
  if [ -n "${LTOR_CEF_ROOT:-}" ] && [ -d "${LTOR_CEF_ROOT}" ]; then
    echo "LTOR_CEF_ROOT directory exists (PASS — diagnostics only)"
  else
    echo "LTOR_CEF_ROOT missing (BLOCKED — diagnostics only; non-failing)"
  fi
  if [ -d "$ROOT/build/local-cef-attempt-window/L.T.O.R CEF Dev.app" ]; then
    echo "build/local-cef-attempt-window/L.T.O.R CEF Dev.app present (NEEDS REVIEW — diagnostics only)"
  else
    echo "build/local-cef-attempt-window/L.T.O.R CEF Dev.app absent (NOT RUN — diagnostics only)"
  fi
  if [ -d "$ROOT/build/local-macos-alpha-package/L.T.O.R.app" ]; then
    echo "build/local-macos-alpha-package/L.T.O.R.app present (NEEDS REVIEW — diagnostics only)"
  else
    echo "build/local-macos-alpha-package/L.T.O.R.app absent (NOT RUN — diagnostics only)"
  fi
fi

echo "OK: private-alpha local app-run retry documentation validated (CI-safe; doc-check only)."
