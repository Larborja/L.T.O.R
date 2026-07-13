#!/bin/sh
# CI-safe validator for docs/private-alpha-local-tor-env-wire-up.md.
# Doc-check only by default. Optional --local-diagnostics prints PATH/LTOR_TOR_BINARY status
# without launching Tor, connecting, querying control port, probing SOCKS, launching CEF,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-tor-env-wire-up.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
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
LOCAL_DIAGNOSTICS=0

usage() {
  cat <<EOF
Usage: $0 [--help] [--local-diagnostics]

Validates private-alpha local Tor environment wire-up documentation and conservative safety boundaries.
CI-safe by default: no Tor launch, connect, control port, SOCKS probe, CEF launch, network, signing,
notarization, packaging, publishing, download, or release actions.
--local-diagnostics prints optional PATH/LTOR_TOR_BINARY diagnostics only (non-failing when unset).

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

require_file "$DOC" "private-alpha local Tor env wire-up doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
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

echo "==> L.T.O.R private-alpha local Tor env wire-up check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local Tor Environment Wire-Up" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Status: Local Tor Environment Wire-Up Only" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Scope" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Previous Tor Blocker" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Required External Tor Input" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## PATH Tor Expectations" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## \`LTOR_TOR_BINARY\` Expectations" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## CI-Safe Verification Checks" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Developer-Only Manual Verification Commands" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## What These Checks Do Not Prove" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Result Recording Guidance" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Next Manual Validation Attempt" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-local-tor-env-wire-up.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-local-tor-env-wire-up.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "local Tor environment wire-up" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "developer-supplied" \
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
  "no Tor download" \
  "Passing Tor env docs/checks does not mean the app is confirmed" \
  "NOT RUN" \
  "PENDING" \
  "BLOCKED" \
  "PASS" \
  "FAIL" \
  "NEEDS REVIEW" \
  "CONFIRMED" \
  "NOT CONFIRMED" \
  "defaults to NOT RUN / PENDING unless real manual evidence exists" \
  "fabricate" \
  "Stop / Fail-Closed Conditions"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-env-validation-results.md" \
  "private-alpha-local-env-setup-guide.md" \
  "private-alpha-local-cef-env-wire-up.md" \
  "private-alpha-manual-run-results.md" \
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
  "private-alpha-local-tor-env-wire-up-check" \
  "private-alpha-local-cef-env-wire-up-check" \
  "private-alpha-local-env-validation-results-check" \
  "private-alpha-local-env-setup-guide-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "private-alpha-local-env-blocker-follow-up.md" "tor wire-up cross-reference to blocker follow-up"
require_pattern_in "$doc_content" "private-alpha-local-prereq-install-notes.md" "tor wire-up cross-reference to prereq notes"
require_pattern_in "$doc_content" "private-alpha-local-prereq-blocked-record.md" "tor wire-up cross-reference to blocked record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-local-setup-guide.md" "tor wire-up cross-reference to setup guide"
require_pattern_in "$doc_content" "private-alpha-local-prereq-setup-status-record.md" "tor wire-up cross-reference to setup status record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-manual-action-checklist.md" "tor wire-up cross-reference to manual action checklist record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-action-status-record.md" "tor wire-up cross-reference to action status record record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-final-blocked-summary.md" "tor wire-up cross-reference to final blocked summary record"
require_pattern_in "$doc_content" "private-alpha-local-prereq-recheck.md" "tor wire-up cross-reference to prereq recheck record record"
require_pattern_in "$doc_content" "feature/private-alpha-app-run-retry" "next branch name prereq-recheck"
require_pattern_in "$doc_content" "Pause app-run work" "next branch name prereq-manual-action-checklist"
require_pattern_in "$prototype_content" "private-alpha-local-tor-env-wire-up-check" "prototype check command"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-tor-env-wire-up.md" "cef wire-up cross-reference"
require_pattern_in "$env_validation_content" "private-alpha-local-tor-env-wire-up.md" "env validation results cross-reference"
require_pattern_in "$env_setup_content" "private-alpha-local-tor-env-wire-up.md" "env setup guide cross-reference"
require_pattern_in "$manual_run_results_content" "private-alpha-local-tor-env-wire-up.md" "manual run results cross-reference"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-tor-env-wire-up.md" "manual run attempt cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-local-tor-env-wire-up.md" "app confirmation cross-reference"
require_pattern_in "$validation_results_content" "private-alpha-local-tor-env-wire-up.md" "validation results cross-reference"
require_pattern_in "$first_run_content" "private-alpha-local-tor-env-wire-up.md" "first-run notes cross-reference"
require_pattern_in "$runbook_content" "private-alpha-local-tor-env-wire-up.md" "runbook cross-reference"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-tor-env-wire-up.md" "cef enforcement cross-reference"
require_pattern_in "$tor_runtime_content" "private-alpha-local-tor-env-wire-up.md" "tor runtime cross-reference"
require_pattern_in "$local_package_content" "private-alpha-local-tor-env-wire-up.md" "local macos alpha package cross-reference"
require_pattern_in "$local_alpha_content" "private-alpha-local-tor-env-wire-up.md" "local alpha runtime validation cross-reference"
require_pattern_in "$macos_tor_package_content" "private-alpha-local-tor-env-wire-up.md" "macos tor package cross-reference"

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

if [ "$LOCAL_DIAGNOSTICS" -eq 1 ]; then
  echo "--> Optional local diagnostics (non-failing)"
  path_tor="$(command -v tor 2>/dev/null || true)"
  if [ -n "$path_tor" ]; then
    echo "tor on PATH: $path_tor"
  else
    echo "tor not on PATH (BLOCKED — diagnostics only; non-failing)"
  fi
  if [ -n "${LTOR_TOR_BINARY:-}" ]; then
    echo "LTOR_TOR_BINARY=$LTOR_TOR_BINARY"
    if [ -x "$LTOR_TOR_BINARY" ]; then
      echo "LTOR_TOR_BINARY is executable"
    else
      echo "LTOR_TOR_BINARY not executable or missing"
    fi
  else
    echo "LTOR_TOR_BINARY not set (BLOCKED — diagnostics only; non-failing)"
  fi
  echo
fi

echo "OK: private-alpha local Tor env wire-up documentation validated (CI-safe; doc-check only)."
