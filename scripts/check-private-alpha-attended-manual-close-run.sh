#!/bin/sh
# CI-safe validator for docs/private-alpha-attended-manual-close-run.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-attended-manual-close-run.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
PLAN_DOC="$ROOT/docs/private-alpha-manual-close-path-plan.md"
CONFIRMATION_DOC="$ROOT/docs/private-alpha-local-first-window-confirmation.md"
RETRY_DOC="$ROOT/docs/private-alpha-app-run-retry-after-keychain-avoidance.md"
AVOIDANCE_DOC="$ROOT/docs/cef-keychain-safe-storage-avoidance.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha attended manual-close run status record and conservative safety
boundaries. CI-safe: no Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
network, signing, notarization, packaging, publishing, download, or release actions.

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

require_file "$DOC" "attended manual-close run doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$PLAN_DOC" "manual-close path plan doc"
require_file "$CONFIRMATION_DOC" "local first-window confirmation doc"
require_file "$RETRY_DOC" "app-run retry after keychain avoidance doc"
require_file "$AVOIDANCE_DOC" "cef keychain safe storage avoidance doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha attended manual-close run"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Attended Manual-Close Run" "attended manual-close record"
require_heading "$doc_content" "## Status: Attended Manual-Close Run Pending (Not Performed in This Session)" "attended manual-close record"
require_heading "$doc_content" "## Scope" "attended manual-close record"
require_heading "$doc_content" "## Environment Reconfirmed" "attended manual-close record"
require_heading "$doc_content" "## Local Diagnostics (Re-Confirmed)" "attended manual-close record"
require_heading "$doc_content" "## Attended Attempt Status" "attended manual-close record"
require_heading "$doc_content" "## Why Attended Manual-Close Confirmation Is Still Pending" "attended manual-close record"
require_heading "$doc_content" "## Sanctioned Attended Manual-Close Run Instructions" "attended manual-close record"
require_heading "$doc_content" "## Prior Evidence (Unattended Retry)" "attended manual-close record"
require_heading "$doc_content" "## Result Interpretation" "attended manual-close record"
require_heading "$doc_content" "## What This Record Does Not Confirm" "attended manual-close record"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "attended manual-close record"
require_heading "$doc_content" "## Follow-Up Branch" "attended manual-close record"
require_heading "$doc_content" "## Public Release Remains Blocked" "attended manual-close record"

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
  "--attempt-window-manual-close" \
  "shutdown_clean: true" \
  "limited local first-window" \
  "keychain_integration_used_by_ltor: false" \
  "Deny it" \
  "NOT CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "gated/fail-closed" \
  "does not mean the app is confirmed" \
  "feature/private-alpha-local-first-window-confirmation-summary" \
  "feature/private-alpha-keychain-avoidance-retry-failure-record" \
  "feature/private-alpha-manual-close-script-mode-follow-up"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-manual-close-path-plan.md" \
  "private-alpha-local-first-window-confirmation.md" \
  "private-alpha-app-run-retry-after-keychain-avoidance.md" \
  "cef-keychain-safe-storage-avoidance.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-attended-manual-close-run-check" \
  "private-alpha-manual-close-path-plan-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-attended-manual-close-run-check" "prototype check command"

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

echo "OK: private-alpha attended manual-close run status record validated (CI-safe; doc-check only)."
