#!/bin/sh
# Local runtime integration report for the L.T.O.R prototype.
# Ties together native policy, Tor/CEF planning, start page, and action gates.
# Default --check-only mode is CI-safe (no CEF, Tor spawn, UI dev server, or network).
# Not part of scripts/check-all.sh.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="docs/runtime-integration.md"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--summary|--json|--help]

Modes:
  --check-only  Validate integration report content (default, CI-safe)
  --summary     Print human-readable integration report
  --json        Print JSON integration summary
  --help        Show this help

No CEF startup, Tor spawn, UI dev server, backend, database, or network calls.
See $DOC
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --summary | --json)
      MODE="$1"
      ;;
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
fi

require_cargo() {
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the runtime integration report." >&2
    exit 1
  fi
}

run_report() {
  format="$1"
  require_cargo
  cd "$ROOT"
  case "$format" in
    json)
      cargo run -q -p ltor-native-bridge --bin ltor-runtime-integration -- --json
      ;;
    *)
      cargo run -q -p ltor-native-bridge --bin ltor-runtime-integration
      ;;
  esac
}

validate_report() {
  report="$1"

  for pattern in \
    "local runtime integration report" \
    "does not guarantee anonymity" \
    "tor_spawned: false" \
    "cef_runtime_active: false" \
    "cef_first_window_attempt_available: false" \
    "cef_start_page_source: about_blank" \
    "cef_start_page_load_mode: placeholder_only" \
    "cef_action_gate_before_start_page: true" \
    "cef_navigation_gate_available: true" \
    "cef_navigation_sample: defer (tor_not_ready)" \
    "cef_download_gate_available: true" \
    "cef_download_sample: defer (tor_not_ready)" \
    "cef_permission_gate_available: true" \
    "cef_permission_sample: block (sensitive_permission_blocked)" \
    "cef_protocol_gate_available: true" \
    "cef_protocol_sample: block (external_protocol_blocked)" \
    "cef_proxy_settings_available: true" \
    "cef_proxy_mode: tor_socks_planned (proxy_not_configured)" \
    "cef_proxy_clearnet_fallback_allowed: false" \
    "storage_isolation_available: true" \
    "storage_mode: ephemeral_session" \
    "storage_secure_deletion_claimed: false" \
    "storage_new_identity_cleanup_available: true" \
    "fingerprint_runtime_preferences_available: true" \
    "fingerprint_mode: standard (webrtc: disabled)" \
    "fingerprint_complete_protection_claimed: false" \
    "fingerprint_runtime_enforcement_active: false" \
    "runtime_leak_validation_available: true" \
    "leak_validation_anonymity_guaranteed: false" \
    "leak_validation_leak_free_claimed: false" \
    "leak_validation_ci_static_count:" \
    "browsing_locked: true" \
    "tor_readiness_state: not_configured" \
    "native_policy_bridge: available" \
    "action_gate: available"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: integration report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: integration report must not claim untraceability." >&2
    exit 1
  fi

  if printf '%s' "$report" | grep -qi "guaranteed anonymous"; then
    echo "error: integration report must not claim guaranteed anonymity." >&2
    exit 1
  fi
}

case "$MODE" in
  --check-only)
    echo "==> L.T.O.R local runtime integration check"
    echo "Repository: $ROOT"
    echo "Mode: check-only (CI-safe)"
    echo
    report="$(run_report summary)"
    printf '%s\n' "$report"
    validate_report "$report"
    echo
    echo "OK: runtime integration report validated."
    ;;
  --summary)
    run_report summary
    ;;
  --json)
    run_report json
    ;;
esac
