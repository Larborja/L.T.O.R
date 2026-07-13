#!/bin/sh
# CI-safe validator for docs/private-alpha-local-prereq-blocked-record.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-prereq-blocked-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
INSTALL_NOTES_DOC="$ROOT/docs/private-alpha-local-prereq-install-notes.md"
BLOCKER_FOLLOW_UP_DOC="$ROOT/docs/private-alpha-local-env-blocker-follow-up.md"
BLOCKER_PLAN_DOC="$ROOT/docs/private-alpha-local-env-blocker-resolution-plan.md"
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
LOCAL_DIAGNOSTICS=0

usage() {
  cat <<EOF
Usage: $0 [--help] [--local-diagnostics]

Validates private-alpha local prerequisite blocked record documentation and conservative safety boundaries.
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

require_file "$DOC" "private-alpha local prereq blocked record doc"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
install_notes_content="$(cat "$INSTALL_NOTES_DOC")"
blocker_follow_up_content="$(cat "$BLOCKER_FOLLOW_UP_DOC")"
blocker_plan_content="$(cat "$BLOCKER_PLAN_DOC")"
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

echo "==> L.T.O.R private-alpha local prereq blocked record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local Prerequisite Blocked Record" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Status: Prerequisite Blocked Record Only" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Scope" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Previous Prerequisite Install Notes Summary" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Local Commands Actually Run" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Tor PATH Result" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## \`LTOR_TOR_BINARY\` Result" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## \`LTOR_CEF_ROOT\` Result" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## CEF SDK Layout Result" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Package / App Artifact Result" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Prerequisite Change Summary" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Local Environment Readiness Decision" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## App-Run Retry Decision" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Result Recording Rules" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Public Release Remains Blocked" "private-alpha-local-prereq-blocked-record.md"
require_heading "$doc_content" "## Next Recommended Branch" "private-alpha-local-prereq-blocked-record.md"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "prerequisite blocked record only" \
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
  "signing/notarization" \
  "GitHub release automation" \
  "third-party binary downloads" \
  "manual/out-of-band" \
  "gated and fail-closed" \
  "Clearnet fallback" \
  "denied" \
  "proxy bypass" \
  "LTOR_TOR_BINARY" \
  "LTOR_CEF_ROOT" \
  "no Tor download is added to scripts/CI" \
  "no CEF download is added to scripts/CI" \
  "Passing prerequisite blocked-record checks does not mean the app is confirmed" \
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
  "App-Run Retry Decision"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-prereq-install-notes.md" \
  "private-alpha-local-env-blocker-follow-up.md" \
  "private-alpha-local-env-blocker-resolution-plan.md" \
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
  "private-alpha-local-prereq-blocked-record-check" \
  "private-alpha-local-prereq-install-notes-check" \
  "private-alpha-local-env-blocker-follow-up-check" \
  "private-alpha-local-env-blocker-resolution-plan-check" \
  "private-alpha-local-env-recheck-check" \
  "private-alpha-local-tor-env-wire-up-check" \
  "private-alpha-local-cef-env-wire-up-check" \
  "private-alpha-local-env-validation-results-check" \
  "private-alpha-local-env-setup-guide-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$doc_content" "feature/private-alpha-app-run-retry" "next branch name prereq-recheck"
require_pattern_in "$doc_content" "Pause app-run work" "next branch name prereq-manual-action-checklist"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-blocked-record-check" "prototype check command"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-local-setup-guide-check" "prototype setup-guide check command"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-setup-status-record-check" "prototype setup-status-record check command"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-manual-action-checklist-check" "prototype manual-action-checklist check command"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-action-status-record-check" "prototype action-status-record check command"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-final-blocked-summary-check" "prototype final-blocked-summary check command"
require_pattern_in "$prototype_content" "private-alpha-local-prereq-recheck-check" "prototype prereq-recheck check command"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-blocked-record.md" "install notes cross-reference"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-local-setup-guide.md" "install notes cross-reference to setup guide"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-setup-status-record.md" "install notes cross-reference to setup status record"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-manual-action-checklist.md" "install notes cross-reference to manual action checklist"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-action-status-record.md" "install notes cross-reference to action status record"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-final-blocked-summary.md" "install notes cross-reference to final blocked summary"
require_pattern_in "$install_notes_content" "private-alpha-local-prereq-recheck.md" "install notes cross-reference to prereq recheck record"
require_pattern_in "$blocker_follow_up_content" "private-alpha-local-prereq-blocked-record.md" "blocker follow-up cross-reference"
require_pattern_in "$blocker_plan_content" "private-alpha-local-prereq-blocked-record.md" "blocker plan cross-reference"
require_pattern_in "$env_recheck_content" "private-alpha-local-prereq-blocked-record.md" "env recheck cross-reference"
require_pattern_in "$tor_wire_up_content" "private-alpha-local-prereq-blocked-record.md" "tor wire-up cross-reference"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-prereq-blocked-record.md" "cef wire-up cross-reference"
require_pattern_in "$env_validation_content" "private-alpha-local-prereq-blocked-record.md" "env validation results cross-reference"
require_pattern_in "$env_setup_content" "private-alpha-local-prereq-blocked-record.md" "env setup guide cross-reference"
require_pattern_in "$manual_run_results_content" "private-alpha-local-prereq-blocked-record.md" "manual run results cross-reference"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-prereq-blocked-record.md" "manual run attempt cross-reference"
require_pattern_in "$app_confirmation_content" "private-alpha-local-prereq-blocked-record.md" "app confirmation cross-reference"
require_pattern_in "$validation_results_content" "private-alpha-local-prereq-blocked-record.md" "validation results cross-reference"
require_pattern_in "$first_run_content" "private-alpha-local-prereq-blocked-record.md" "first-run notes cross-reference"
require_pattern_in "$runbook_content" "private-alpha-local-prereq-blocked-record.md" "runbook cross-reference"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-prereq-blocked-record.md" "cef enforcement cross-reference"
require_pattern_in "$tor_runtime_content" "private-alpha-local-prereq-blocked-record.md" "tor runtime cross-reference"
require_pattern_in "$local_package_content" "private-alpha-local-prereq-blocked-record.md" "local macos alpha package cross-reference"
require_pattern_in "$local_alpha_content" "private-alpha-local-prereq-blocked-record.md" "local alpha runtime validation cross-reference"
require_pattern_in "$macos_tor_package_content" "private-alpha-local-prereq-blocked-record.md" "macos tor package cross-reference"
require_pattern_in "$blocker_follow_up_content" "private-alpha-local-prereq-local-setup-guide.md" "blocker follow-up cross-reference to setup guide"
require_pattern_in "$blocker_plan_content" "private-alpha-local-prereq-local-setup-guide.md" "blocker plan cross-reference to setup guide"
require_pattern_in "$env_recheck_content" "private-alpha-local-prereq-local-setup-guide.md" "env recheck cross-reference to setup guide"
require_pattern_in "$tor_wire_up_content" "private-alpha-local-prereq-local-setup-guide.md" "tor wire-up cross-reference to setup guide"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-prereq-local-setup-guide.md" "cef wire-up cross-reference to setup guide"
require_pattern_in "$env_validation_content" "private-alpha-local-prereq-local-setup-guide.md" "env validation results cross-reference to setup guide"
require_pattern_in "$env_setup_content" "private-alpha-local-prereq-local-setup-guide.md" "env setup guide cross-reference to setup guide"
require_pattern_in "$manual_run_results_content" "private-alpha-local-prereq-local-setup-guide.md" "manual run results cross-reference to setup guide"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-prereq-local-setup-guide.md" "manual run attempt cross-reference to setup guide"
require_pattern_in "$app_confirmation_content" "private-alpha-local-prereq-local-setup-guide.md" "app confirmation cross-reference to setup guide"
require_pattern_in "$validation_results_content" "private-alpha-local-prereq-local-setup-guide.md" "validation results cross-reference to setup guide"
require_pattern_in "$first_run_content" "private-alpha-local-prereq-local-setup-guide.md" "first-run notes cross-reference to setup guide"
require_pattern_in "$runbook_content" "private-alpha-local-prereq-local-setup-guide.md" "runbook cross-reference to setup guide"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-prereq-local-setup-guide.md" "cef enforcement cross-reference to setup guide"
require_pattern_in "$tor_runtime_content" "private-alpha-local-prereq-local-setup-guide.md" "tor runtime cross-reference to setup guide"
require_pattern_in "$local_package_content" "private-alpha-local-prereq-local-setup-guide.md" "local macos alpha package cross-reference to setup guide"
require_pattern_in "$local_alpha_content" "private-alpha-local-prereq-local-setup-guide.md" "local alpha runtime validation cross-reference to setup guide"
require_pattern_in "$macos_tor_package_content" "private-alpha-local-prereq-local-setup-guide.md" "macos tor package cross-reference to setup guide"
require_pattern_in "$blocker_follow_up_content" "private-alpha-local-prereq-setup-status-record.md" "blocker follow-up cross-reference to setup status record"
require_pattern_in "$blocker_plan_content" "private-alpha-local-prereq-setup-status-record.md" "blocker plan cross-reference to setup status record"
require_pattern_in "$env_recheck_content" "private-alpha-local-prereq-setup-status-record.md" "env recheck cross-reference to setup status record"
require_pattern_in "$tor_wire_up_content" "private-alpha-local-prereq-setup-status-record.md" "tor wire-up cross-reference to setup status record"
require_pattern_in "$cef_wire_up_content" "private-alpha-local-prereq-setup-status-record.md" "cef wire-up cross-reference to setup status record"
require_pattern_in "$env_validation_content" "private-alpha-local-prereq-setup-status-record.md" "env validation results cross-reference to setup status record"
require_pattern_in "$env_setup_content" "private-alpha-local-prereq-setup-status-record.md" "env setup guide cross-reference to setup status record"
require_pattern_in "$manual_run_results_content" "private-alpha-local-prereq-setup-status-record.md" "manual run results cross-reference to setup status record"
require_pattern_in "$manual_run_attempt_content" "private-alpha-local-prereq-setup-status-record.md" "manual run attempt cross-reference to setup status record"
require_pattern_in "$app_confirmation_content" "private-alpha-local-prereq-setup-status-record.md" "app confirmation cross-reference to setup status record"
require_pattern_in "$validation_results_content" "private-alpha-local-prereq-setup-status-record.md" "validation results cross-reference to setup status record"
require_pattern_in "$first_run_content" "private-alpha-local-prereq-setup-status-record.md" "first-run notes cross-reference to setup status record"
require_pattern_in "$runbook_content" "private-alpha-local-prereq-setup-status-record.md" "runbook cross-reference to setup status record"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-prereq-setup-status-record.md" "cef enforcement cross-reference to setup status record"
require_pattern_in "$tor_runtime_content" "private-alpha-local-prereq-setup-status-record.md" "tor runtime cross-reference to setup status record"
require_pattern_in "$local_package_content" "private-alpha-local-prereq-setup-status-record.md" "local macos alpha package cross-reference to setup status record"
require_pattern_in "$local_alpha_content" "private-alpha-local-prereq-setup-status-record.md" "local alpha runtime validation cross-reference to setup status record"
require_pattern_in "$macos_tor_package_content" "private-alpha-local-prereq-setup-status-record.md" "macos tor package cross-reference to setup status record"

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
  if [ -n "${LTOR_CEF_ROOT:-}" ]; then
    echo "LTOR_CEF_ROOT=$LTOR_CEF_ROOT"
    if [ -d "$LTOR_CEF_ROOT" ]; then
      echo "LTOR_CEF_ROOT directory exists"
      framework_hits="$(find "$LTOR_CEF_ROOT" -maxdepth 3 -name "Chromium Embedded Framework.framework" -print 2>/dev/null | head -5 || true)"
      if [ -n "$framework_hits" ]; then
        printf '%s\n' "$framework_hits"
      else
        echo "Chromium Embedded Framework.framework not found within maxdepth 3"
      fi
    else
      echo "LTOR_CEF_ROOT directory missing"
    fi
  else
    echo "LTOR_CEF_ROOT not set (BLOCKED — diagnostics only; non-failing)"
  fi
  if [ -d "$ROOT/build/local-macos-alpha-package/L.T.O.R.app" ]; then
    echo "build/local-macos-alpha-package/L.T.O.R.app present (NEEDS REVIEW — diagnostics only)"
  else
    echo "build/local-macos-alpha-package/L.T.O.R.app absent (NOT RUN — diagnostics only)"
  fi
fi

echo "OK: private-alpha local prereq blocked record documentation validated (CI-safe; doc-check only)."
