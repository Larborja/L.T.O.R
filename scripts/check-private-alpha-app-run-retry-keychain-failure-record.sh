#!/bin/sh
# CI-safe validator for docs/private-alpha-app-run-retry-keychain-failure-record.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-app-run-retry-keychain-failure-record.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
APP_RUN_RETRY_DOC="$ROOT/docs/private-alpha-local-app-run-retry.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha app-run retry keychain failure record documentation and conservative
safety boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch,
app open, network, signing, notarization, packaging, publishing, download, or release actions.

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

require_file "$DOC" "private-alpha app-run retry keychain failure record doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$APP_RUN_RETRY_DOC" "private-alpha local app-run retry doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
app_run_retry_content="$(cat "$APP_RUN_RETRY_DOC")"

echo "==> L.T.O.R private-alpha app-run retry keychain failure record"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha App-Run Retry Keychain Failure Record" "keychain failure record"
require_heading "$doc_content" "## Status: Keychain Failure Record Only" "keychain failure record"
require_heading "$doc_content" "## Scope" "keychain failure record"
require_heading "$doc_content" "## What Happened (Recorded)" "keychain failure record"
require_heading "$doc_content" "## Log Evidence" "keychain failure record"
require_heading "$doc_content" "## Failure Interpretation" "keychain failure record"
require_heading "$doc_content" "## Conclusion" "keychain failure record"
require_heading "$doc_content" "## What This Record Does Not Confirm" "keychain failure record"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "keychain failure record"
require_heading "$doc_content" "## Follow-Up Fix Branch" "keychain failure record"
require_heading "$doc_content" "## Public Release Remains Blocked" "keychain failure record"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "keychain failure record only" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "docs/check-only" \
  "ATTEMPTED" \
  "Keychain" \
  "Chromium Safe Storage" \
  "DENIED" \
  "userCanceledErr" \
  "briefly opened then closed on its own" \
  "not running after the attempt" \
  "NOT CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "gated/fail-closed" \
  "keychain_integration_used_by_ltor: false" \
  "confirm the app" \
  "does not implement the fix" \
  "Stop / Fail-Closed Conditions" \
  "feature/cef-keychain-safe-storage-avoidance"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-local-app-run-retry.md" \
  "private-alpha-local-prereq-recheck.md" \
  "private-alpha-manual-run-results.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-app-run-retry-keychain-failure-record-check" \
  "private-alpha-local-app-run-retry-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-app-run-retry-keychain-failure-record-check" "prototype check command"
require_pattern_in "$app_run_retry_content" "feature/cef-keychain-safe-storage-avoidance" "app-run retry doc references fix branch"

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

echo "OK: private-alpha app-run retry keychain failure record documentation validated (CI-safe; doc-check only)."
