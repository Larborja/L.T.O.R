#!/bin/sh
# CI-safe validator for the CEF Keychain / Chromium Safe Storage avoidance scaffold.
# Doc/check only. No Tor launch, connect, control port, SOCKS probe, CEF launch, app open,
# network tests, signing, notarization, packaging, publishing, downloading, or release actions.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/cef-keychain-safe-storage-avoidance.md"
HEADER="$ROOT/apps/desktop/cef/include/ltor_cef/cef_keychain_safe_storage_avoidance.hpp"
IMPL="$ROOT/apps/desktop/cef/src/cef_keychain_safe_storage_avoidance.cpp"
WINDOW_SRC="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
SHARED_CMD_SRC="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
RUNTIME_SRC="$ROOT/apps/desktop/cef/src/cef_browser_runtime.cpp"
CMAKE="$ROOT/apps/desktop/cef/CMakeLists.txt"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
FAILURE_RECORD_DOC="$ROOT/docs/private-alpha-app-run-retry-keychain-failure-record.md"
APP_RUN_RETRY_DOC="$ROOT/docs/private-alpha-local-app-run-retry.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the CEF Keychain / Chromium Safe Storage avoidance scaffold documentation, the C++
avoidance policy source, its wiring, and conservative safety boundaries. CI-safe: no Tor launch,
connect, control port, SOCKS probe, CEF launch, app open, network, signing, notarization,
packaging, publishing, download, or release actions.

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

require_file "$DOC" "CEF keychain/safe-storage avoidance doc"
require_file "$HEADER" "CEF keychain/safe-storage avoidance header"
require_file "$IMPL" "CEF keychain/safe-storage avoidance impl"
require_file "$WINDOW_SRC" "CEF first-window runtime source"
require_file "$SHARED_CMD_SRC" "CEF shared command-line app source"
require_file "$RUNTIME_SRC" "CEF browser runtime source"
require_file "$CMAKE" "CEF CMakeLists.txt"
require_file "$PROTOTYPE" "ltor-prototype script"
require_file "$FAILURE_RECORD_DOC" "keychain failure record doc"
require_file "$APP_RUN_RETRY_DOC" "private-alpha local app-run retry doc"

doc_content="$(cat "$DOC")"
header_content="$(cat "$HEADER")"
impl_content="$(cat "$IMPL")"
window_content="$(cat "$WINDOW_SRC")"
shared_cmd_content="$(cat "$SHARED_CMD_SRC")"
runtime_content="$(cat "$RUNTIME_SRC")"
cmake_content="$(cat "$CMAKE")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> L.T.O.R CEF Keychain / Chromium Safe Storage avoidance"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R CEF Keychain / Chromium Safe Storage Avoidance" "avoidance doc"
require_heading "$doc_content" "## Status: Keychain / Safe Storage Avoidance Scaffold" "avoidance doc"
require_heading "$doc_content" "## Background: The Previous Failure" "avoidance doc"
require_heading "$doc_content" "## Avoidance Principles" "avoidance doc"
require_heading "$doc_content" "## What This Scaffold Adds" "avoidance doc"
require_heading "$doc_content" "## Command-Line Switches (Exact, Documented, Not Invented)" "avoidance doc"
require_heading "$doc_content" "## Exposed Diagnostics" "avoidance doc"
require_heading "$doc_content" "## What This Scaffold Does Not Do" "avoidance doc"
require_heading "$doc_content" "## What This Scaffold Does Not Confirm" "avoidance doc"
require_heading "$doc_content" "## Stop / Fail-Closed Conditions" "avoidance doc"
require_heading "$doc_content" "## Follow-Up Branch" "avoidance doc"
require_heading "$doc_content" "## Public Release Remains Blocked" "avoidance doc"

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
  "DENIED" \
  "userCanceledErr" \
  "must not depend on the macOS Keychain" \
  "must not be requested intentionally" \
  "conservative and testable" \
  "store passwords, cookies, tokens" \
  "ephemeral profile/cache" \
  "default-deny CEF hardening" \
  "gated/fail-closed" \
  "NOT ATTEMPTED" \
  "NOT PERFORMED" \
  "NOT CONFIRMED" \
  "follow-up manual retry" \
  "does not mean the app is confirmed" \
  "password-store=basic" \
  "use-mock-keychain" \
  "feature/private-alpha-app-run-retry-after-keychain-avoidance"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording: $safe_phrase"
done

for diag in \
  "cef_keychain_safe_storage_avoidance_present: true" \
  "cef_keychain_safe_storage_avoidance_enabled: true" \
  "cef_keychain_safe_storage_prompt_expected: false" \
  "cef_keychain_access_requested_by_ltor: false" \
  "cef_keychain_secret_storage_allowed: false" \
  "cef_chromium_safe_storage_dependency_allowed: false" \
  "cef_keychain_safe_storage_handler_hook_wired" \
  "manual_validation_required: true"
do
  require_pattern_in "$doc_content" "$diag" "doc diagnostic: $diag"
done

for reference in \
  "private-alpha-local-app-run-retry.md" \
  "private-alpha-app-run-retry-keychain-failure-record.md"
do
  require_pattern_in "$doc_content" "$reference" "doc upstream reference: $reference"
done

for check_cmd in \
  "cef-keychain-safe-storage-avoidance-check" \
  "private-alpha-app-run-retry-keychain-failure-record-check"
do
  require_pattern_in "$doc_content" "$check_cmd" "doc check command: $check_cmd"
done

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "safe for high-risk" \
  "military-grade" \
  "untraceable" \
  "prompt can never occur\\." \
  "app confirmed successfully"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "doc overclaim guard: $forbidden"
done

# --- C++ scaffold validation ---------------------------------------------------

for header_symbol in \
  "struct CefKeychainSafeStorageAvoidanceSummary" \
  "cef_keychain_safe_storage_avoidance_present" \
  "cef_keychain_safe_storage_avoidance_enabled" \
  "cef_keychain_safe_storage_prompt_expected" \
  "cef_keychain_access_requested_by_ltor" \
  "cef_keychain_secret_storage_allowed" \
  "cef_chromium_safe_storage_dependency_allowed" \
  "cef_keychain_safe_storage_handler_hook_wired" \
  "manual_validation_required" \
  "cef_keychain_safe_storage_avoidance_switches" \
  "class CefKeychainSafeStorageAvoidanceScaffold"
do
  require_pattern_in "$header_content" "$header_symbol" "header symbol: $header_symbol"
done

for impl_symbol in \
  "password-store" \
  "\"basic\"" \
  "use-mock-keychain" \
  "print_cef_keychain_safe_storage_avoidance_report" \
  "avoids_keychain_by_default"
do
  require_pattern_in "$impl_content" "$impl_symbol" "impl symbol: $impl_symbol"
done

# The avoidance policy must not read/write the real Keychain or add custom crypto.
for impl_forbidden in \
  "SecKeychain" \
  "kSecClass" \
  "keychain_add" \
  "AES_encrypt"
do
  require_pattern_absent_in "$impl_content" "$impl_forbidden" "impl keychain/crypto guard: $impl_forbidden"
done

require_pattern_in "$shared_cmd_content" "OnBeforeCommandLineProcessing" "shared app command-line hook wired"
require_pattern_in "$shared_cmd_content" "cef_keychain_safe_storage_avoidance_switches" "shared app applies avoidance switches"
require_pattern_in "$cmake_content" "src/cef_keychain_safe_storage_avoidance.cpp" "cmake registers avoidance source"
require_pattern_in "$runtime_content" "print_cef_keychain_safe_storage_avoidance_report" "runtime prints avoidance report"
require_pattern_in "$prototype_content" "cef-keychain-safe-storage-avoidance-check" "prototype check command"

if git -C "$ROOT" ls-files | grep -Eiq '(^|/)tor-real$|(^|/)tor\.exe$|/tor-browser/|third_party_local/tor/'; then
  echo "error: tracked Tor binary files detected in git index" >&2
  exit 1
fi

if git -C "$ROOT" ls-files | grep -Eiq 'libcef\.(dylib|so|dll)$|Chromium Embedded Framework|cef_binary_.*/Release/'; then
  echo "error: tracked CEF SDK binary files detected in git index" >&2
  exit 1
fi

echo "OK: CEF Keychain / Chromium Safe Storage avoidance scaffold validated (CI-safe; doc/check only)."
