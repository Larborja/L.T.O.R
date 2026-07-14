#!/bin/sh
# CI-safe validator for docs/private-alpha-local-first-window-confirmation.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-first-window-confirmation.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
RETRY_DOC="$ROOT/docs/private-alpha-app-run-retry-after-keychain-avoidance.md"
AVOIDANCE_DOC="$ROOT/docs/cef-keychain-safe-storage-avoidance.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha local first-window confirmation status record and conservative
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

require_file "$DOC" "local first-window confirmation doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$RETRY_DOC" "app-run retry after keychain avoidance doc"
require_file "$AVOIDANCE_DOC" "cef keychain safe storage avoidance doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha local first-window confirmation"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local First-Window Confirmation" "confirmation record"
require_heading "$doc_content" "## Status: Attended Confirmation Pending (Not Performed in This Session)" "confirmation record"
require_heading "$doc_content" "## Scope" "confirmation record"
require_heading "$doc_content" "## Environment Reconfirmed" "confirmation record"
require_heading "$doc_content" "## Local Diagnostics (Re-Confirmed)" "confirmation record"
require_heading "$doc_content" "## Attended Attempt Status" "confirmation record"
require_heading "$doc_content" "## Why Attended Confirmation Is Still Pending" "confirmation record"
require_heading "$doc_content" "## Sanctioned Attended Run Instructions" "confirmation record"
require_heading "$doc_content" "## Prior Evidence (Unattended Retry)" "confirmation record"
require_heading "$doc_content" "## Result Interpretation" "confirmation record"
require_heading "$doc_content" "## What This Record Does Not Confirm" "confirmation record"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "confirmation record"
require_heading "$doc_content" "## Follow-Up Branch" "confirmation record"
require_heading "$doc_content" "## Public Release Remains Blocked" "confirmation record"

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
  "attended" \
  "PENDING" \
  "not performed in this session" \
  "shutdown_clean: true" \
  "limited local first-window" \
  "keychain_integration_used_by_ltor: false" \
  "NOT CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "gated/fail-closed" \
  "does not mean the app is confirmed" \
  "run-local-cef-demo.sh --attempt-window" \
  "feature/private-alpha-manual-close-path-plan" \
  "feature/private-alpha-local-first-window-confirmation-summary" \
  "feature/private-alpha-keychain-avoidance-retry-failure-record"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-app-run-retry-after-keychain-avoidance.md" \
  "cef-keychain-safe-storage-avoidance.md" \
  "private-alpha-app-run-retry-keychain-failure-record.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-local-first-window-confirmation-check" \
  "private-alpha-app-run-retry-after-keychain-avoidance-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-local-first-window-confirmation-check" "prototype check command"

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

echo "OK: private-alpha local first-window confirmation status record validated (CI-safe; doc-check only)."
