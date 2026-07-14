#!/bin/sh
# CI-safe validator for docs/private-alpha-app-run-retry-after-keychain-avoidance.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-app-run-retry-after-keychain-avoidance.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
AVOIDANCE_DOC="$ROOT/docs/cef-keychain-safe-storage-avoidance.md"
FAILURE_RECORD_DOC="$ROOT/docs/private-alpha-app-run-retry-keychain-failure-record.md"
APP_RUN_RETRY_DOC="$ROOT/docs/private-alpha-local-app-run-retry.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha app-run retry after keychain avoidance result record and conservative
safety boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app
open, network, signing, notarization, packaging, publishing, download, or release actions.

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

require_file "$DOC" "app-run retry after keychain avoidance doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$AVOIDANCE_DOC" "cef keychain safe storage avoidance doc"
require_file "$FAILURE_RECORD_DOC" "keychain failure record doc"
require_file "$APP_RUN_RETRY_DOC" "private-alpha local app-run retry doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha app-run retry after keychain avoidance"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha App-Run Retry After Keychain Avoidance" "retry result record"
require_heading "$doc_content" "## Status: App-Run Retry Result Record" "retry result record"
require_heading "$doc_content" "## Scope" "retry result record"
require_heading "$doc_content" "## Environment Used" "retry result record"
require_heading "$doc_content" "## Local Diagnostics (Re-Confirmed)" "retry result record"
require_heading "$doc_content" "## Exact Command Used" "retry result record"
require_heading "$doc_content" "## What Happened (Recorded)" "retry result record"
require_heading "$doc_content" "## Log Evidence" "retry result record"
require_heading "$doc_content" "## Keychain Avoidance Diagnostics Observed" "retry result record"
require_heading "$doc_content" "## Result Interpretation" "retry result record"
require_heading "$doc_content" "## What This Retry Does Not Confirm" "retry result record"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "retry result record"
require_heading "$doc_content" "## Follow-Up Branch" "retry result record"
require_heading "$doc_content" "## Public Release Remains Blocked" "retry result record"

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
  "ATTEMPTED" \
  "did not appear" \
  "close on its own" \
  "stayed open" \
  "not running" \
  "limited local first-window run" \
  "keychain_integration_used_by_ltor: false" \
  "browser_window_created: true" \
  "cef_message_loop_entered: true" \
  "cef_keychain_safe_storage_handler_hook_wired: true" \
  "NOT CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "gated/fail-closed" \
  "does not mean the app is confirmed" \
  "run-local-cef-demo.sh --attempt-window" \
  "feature/private-alpha-local-first-window-confirmation" \
  "feature/private-alpha-keychain-avoidance-retry-failure-record"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "cef-keychain-safe-storage-avoidance.md" \
  "private-alpha-app-run-retry-keychain-failure-record.md" \
  "private-alpha-local-app-run-retry.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-app-run-retry-after-keychain-avoidance-check" \
  "cef-keychain-safe-storage-avoidance-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-app-run-retry-after-keychain-avoidance-check" "prototype check command"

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

if git -C "$ROOT" ls-files | grep -Eiq '(^|/)tor-real$|(^|/)tor\.exe$|/tor-browser/|third_party_local/tor/'; then
  echo "error: tracked Tor binary files detected in git index" >&2
  exit 1
fi

if git -C "$ROOT" ls-files | grep -Eiq 'libcef\.(dylib|so|dll)$|Chromium Embedded Framework|cef_binary_.*/Release/'; then
  echo "error: tracked CEF SDK binary files detected in git index" >&2
  exit 1
fi

echo "OK: private-alpha app-run retry after keychain avoidance result record validated (CI-safe; doc-check only)."
