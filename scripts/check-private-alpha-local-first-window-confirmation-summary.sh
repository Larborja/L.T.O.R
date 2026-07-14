#!/bin/sh
# CI-safe validator for docs/private-alpha-local-first-window-confirmation-summary.md.
# Doc-check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-first-window-confirmation-summary.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
ATTENDED_DOC="$ROOT/docs/private-alpha-attended-manual-close-run.md"
PLAN_DOC="$ROOT/docs/private-alpha-manual-close-path-plan.md"
RETRY_DOC="$ROOT/docs/private-alpha-app-run-retry-after-keychain-avoidance.md"
AVOIDANCE_DOC="$ROOT/docs/cef-keychain-safe-storage-avoidance.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the private-alpha local first-window confirmation summary and conservative safety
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

require_file "$DOC" "local first-window confirmation summary doc"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$ATTENDED_DOC" "attended manual-close run doc"
require_file "$PLAN_DOC" "manual-close path plan doc"
require_file "$RETRY_DOC" "app-run retry after keychain avoidance doc"
require_file "$AVOIDANCE_DOC" "cef keychain safe storage avoidance doc"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R private-alpha local first-window confirmation summary"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Local First-Window Confirmation Summary" "confirmation summary"
require_heading "$doc_content" "## Status: Limited Local First-Window Confirmation (This Developer Machine)" "confirmation summary"
require_heading "$doc_content" "## Scope" "confirmation summary"
require_heading "$doc_content" "## Environment" "confirmation summary"
require_heading "$doc_content" "## Attended Manual-Close Run" "confirmation summary"
require_heading "$doc_content" "## Log Evidence" "confirmation summary"
require_heading "$doc_content" "## Chrome Debug Log" "confirmation summary"
require_heading "$doc_content" "## What This Summary Confirms" "confirmation summary"
require_heading "$doc_content" "## What This Summary Does Not Confirm" "confirmation summary"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "confirmation summary"
require_heading "$doc_content" "## Follow-Up Branch" "confirmation summary"
require_heading "$doc_content" "## Public Release Remains Blocked" "confirmation summary"

for safe_phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "public release remains not ready" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "Manual validation required" \
  "limited local first-window confirmation only" \
  "LIMITED CONFIRMED" \
  "Keychain" \
  "Chromium Safe Storage" \
  "NOT OBSERVED" \
  "attended" \
  "--attempt-window-manual-close" \
  "Browsing locked" \
  "Tor-first routing pending" \
  "shutdown_clean: true" \
  "shutdown_outcome: user_closed_window" \
  "user_closed_window" \
  "close_requested: true" \
  "cef_shutdown_called: true" \
  "browser_window_created: true" \
  "cef_message_loop_entered: true" \
  "local_launch_attempted: true" \
  "tor_spawn_attempted: false" \
  "cef_proxy_apply_performed: false" \
  "direct_clearnet_fallback_allowed: false" \
  "proxy_bypass_allowed: false" \
  "userCanceledErr" \
  "NOT CONFIRMED" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "NOT CLAIMED" \
  "gated/fail-closed" \
  "does not mean the full browser app is confirmed" \
  "feature/private-alpha-tor-launch-readiness-review"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for reference in \
  "private-alpha-attended-manual-close-run.md" \
  "private-alpha-manual-close-path-plan.md" \
  "private-alpha-local-first-window-confirmation.md" \
  "private-alpha-app-run-retry-after-keychain-avoidance.md" \
  "cef-keychain-safe-storage-avoidance.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "private-alpha-local-first-window-confirmation-summary-check" \
  "private-alpha-attended-manual-close-run-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-local-first-window-confirmation-summary-check" "prototype check command"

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
  "fully confirmed browser" \
  "browsing works"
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

echo "OK: private-alpha local first-window confirmation summary validated (CI-safe; doc-check only)."
