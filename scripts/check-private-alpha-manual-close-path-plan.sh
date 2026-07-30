#!/bin/sh
# CI-safe validator for docs/private-alpha-manual-close-path-plan.md and the local-only
# manual-close script mode. Doc/check only. No Tor launch, connect, control port, SOCKS probe,
# CEF launch, app open, network tests, signing, notarization, packaging, publishing, downloading,
# or release actions. Never launches the app.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-manual-close-path-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
RUN_SCRIPT="$ROOT/scripts/run-local-cef-demo.sh"
CONFIRMATION_DOC="$ROOT/docs/private-alpha-local-first-window-confirmation.md"
RETRY_DOC="$ROOT/docs/private-alpha-app-run-retry-after-keychain-avoidance.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha manual-close path plan, the local-only manual-close script mode, and
conservative safety boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF
launch, app open, network, signing, notarization, packaging, publishing, download, or release.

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
  if ! printf '%s' "$content" | grep -qi -e "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -qi -e "$pattern"; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "manual-close path plan doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$RUN_SCRIPT" "run-local-cef-demo script"
require_file "$CONFIRMATION_DOC" "local first-window confirmation doc"
require_file "$RETRY_DOC" "app-run retry after keychain avoidance doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
run_script_content="$(cat "$RUN_SCRIPT")"

echo "==> L.T.O.R private-alpha manual-close path plan"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Manual-Close Path Plan" "manual-close plan"
require_heading "$doc_content" "## Status: Manual-Close Path Planned + Minimal Local Scaffold" "manual-close plan"
require_heading "$doc_content" "## Why Timeout/SIGTERM Is Insufficient for Clean First-Window Confirmation" "manual-close plan"
require_heading "$doc_content" "## Target Manual-Close Flow" "manual-close plan"
require_heading "$doc_content" "## Exact Proposed / Implemented Command" "manual-close plan"
require_heading "$doc_content" "## Did This Branch Implement or Only Plan?" "manual-close plan"
require_heading "$doc_content" "## How to Interpret Future Results" "manual-close plan"
require_heading "$doc_content" "## Suggested Future Successful Confirmation Criteria" "manual-close plan"
require_heading "$doc_content" "## What This Plan Does Not Do / Does Not Confirm" "manual-close plan"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "manual-close plan"
require_heading "$doc_content" "## Follow-Up Branch" "manual-close plan"
require_heading "$doc_content" "## Public Release Remains Blocked" "manual-close plan"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "Keychain" \
  "Chromium Safe Storage" \
  "manual-close" \
  "--attempt-window-manual-close" \
  "shutdown_clean: true" \
  "timeout/SIGTERM" \
  "local-only" \
  "must not run in CI" \
  "AppleScript" \
  "System Events" \
  "Accessibility" \
  "Deny it" \
  "NOT CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "gated/fail-closed" \
  "does not mean the app is confirmed" \
  "feature/private-alpha-attended-manual-close-run" \
  "feature/private-alpha-manual-close-script-mode"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-first-window-confirmation.md" \
  "private-alpha-app-run-retry-after-keychain-avoidance.md" \
  "cef-keychain-safe-storage-avoidance.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-manual-close-path-plan-check" \
  "private-alpha-local-first-window-confirmation-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-manual-close-path-plan-check" "prototype check command"

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "safe for high-risk" \
  "military-grade" \
  "untraceable" \
  "app confirmed successfully" \
  "browsing confirmed" \
  "fully confirmed browser"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

# --- Local-only manual-close script mode validation ----------------------------

require_pattern_in "$run_script_content" "--attempt-window-manual-close" "run script manual-close mode"
require_pattern_in "$run_script_content" "MANUAL_CLOSE" "run script manual-close flag"
require_pattern_in "$run_script_content" "must not run in CI" "run script CI warning"
# Default timeout/SIGTERM behavior must remain available.
require_pattern_in "$run_script_content" "sending SIGTERM for graceful CEF shutdown" "run script retains SIGTERM timeout path"

# No GUI automation may be introduced.
# The osascript literal below is an absence guard only (not an invocation).
# check-open-source-readiness-security-review.sh allows this guard context.
require_pattern_absent_in "$run_script_content" "osascript" "run script GUI automation guard: osascript"

if git -C "$ROOT" ls-files | grep -Eiq '(^|/)tor-real$|(^|/)tor\.exe$|/tor-browser/|third_party_local/tor/'; then
  echo "error: tracked Tor binary files detected in git index" >&2
  exit 1
fi

if git -C "$ROOT" ls-files | grep -Eiq 'libcef\.(dylib|so|dll)$|Chromium Embedded Framework|cef_binary_.*/Release/'; then
  echo "error: tracked CEF SDK binary files detected in git index" >&2
  exit 1
fi

echo "OK: private-alpha manual-close path plan and local-only script mode validated (CI-safe; doc/check only)."
