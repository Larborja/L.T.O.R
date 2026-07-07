#!/bin/sh
# CI-safe validator for local Tor binary detection docs and diagnostics.
# No Tor execution, spawn, connect, network, DNS/leak tests, CEF proxy apply, or browsing unlock.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-local-binary-detection.md"
DETECTION_RS="$ROOT/crates/ltor-tor/src/local_binary_detection.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
LOCAL_ALPHA_DOC="$ROOT/docs/local-alpha-runtime-validation.md"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
README="$ROOT/README.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates local Tor binary detection documentation and scaffold boundaries.
CI-safe: no Tor execution, spawn, connect, network, CEF proxy apply, or browsing unlock.

See $DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "local binary detection doc"
require_file "$DETECTION_RS" "local binary detection rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
detection_rs_content="$(cat "$DETECTION_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R Tor runtime local binary detection check"
echo "Repository: $ROOT"
echo

for field in \
  "tor_local_binary_detection_enabled" \
  "tor_local_binary_detection_diagnostics_only" \
  "tor_binary_bundled" \
  "tor_binary_path_required_by_default" \
  "tor_binary_path_configured" \
  "tor_binary_path_source" \
  "tor_binary_path_label" \
  "tor_binary_exists_checked" \
  "tor_binary_executed" \
  "tor_binary_version_probed_by_execution" \
  "tor_spawn_attempted" \
  "tor_connect_attempted" \
  "tor_control_port_used" \
  "network_validation_performed" \
  "cef_proxy_apply_performed" \
  "external_browsing_unlocked" \
  "manual_validation_required"
do
  require_pattern_in "$detection_rs_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "not_configured" \
  "configured_label_only" \
  "missing" \
  "present_label_only" \
  "manual_validation_required"
do
  require_pattern_in "$detection_rs_content" "$state" "rust state $state"
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for env_label in \
  "LTOR_TOR_BINARY" \
  "LTOR_RUN_TOR_RUNTIME_TESTS"
do
  require_pattern_in "$doc_content" "$env_label" "doc env label $env_label"
done

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording $safe_phrase"
done

for forbidden in \
  "does not execute Tor" \
  "does not spawn Tor" \
  "does not connect to Tor" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing"
do
  require_pattern_in "$doc_content" "$forbidden" "doc boundary $forbidden"
done

require_pattern_in "$detection_rs_content" "plan_tor_runtime_local_binary_detection" "rust plan function"
require_pattern_in "$detection_rs_content" "TorRuntimeLocalBinaryDetectionScaffold" "rust scaffold class"
require_pattern_in "$session_content" "tor_runtime_local_binary_detection_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "tor-runtime-local-binary-detection-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/tor-runtime-local-binary-detection" "cef enforcement branch ref"

echo "OK: Tor runtime local binary detection validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, or network."
