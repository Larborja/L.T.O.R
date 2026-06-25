#!/bin/sh
# Runtime leak validation planner — CI-safe static checks by default.
# Manual runtime plan mode documents local CEF/Tor validation steps.
# Not part of check-all.sh or CI live network tests.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/leak-validation-common.sh
. "$ROOT/scripts/lib/leak-validation-common.sh"

DOC="docs/runtime-leak-validation.md"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--summary|--manual-plan|--json|--help]

Modes:
  --check-only   Validate leak validation report (default, CI-safe)
  --summary      Print human-readable leak validation report
  --manual-plan  Print manual runtime validation plan (no live tests run)
  --json         Print JSON leak validation summary
  --help         Show this help

No live leak tests, network calls, CEF startup, or Tor spawn in default modes.
Manual runtime checks require local CEF SDK and Tor (documented only).
See $DOC
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --summary | --manual-plan | --json)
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

validate_report() {
  report="$1"

  for pattern in \
    "runtime leak validation report" \
    "does not guarantee anonymity" \
    "does not prove absence of network leaks" \
    "anonymity_guaranteed: false" \
    "leak_free_claimed: false" \
    "complete_protection_claimed: false" \
    "secure_deletion_claimed: false" \
    "ci_static_check_count:" \
    "manual_runtime_check_count:" \
    "category: tor_readiness_proxy" \
    "category: dns_host_resolver" \
    "category: clearnet_fallback" \
    "category: webrtc_local_ip" \
    "category: external_navigation_gate" \
    "category: download_gate_metadata" \
    "category: permission_gate" \
    "category: external_protocol_gate" \
    "category: storage_profile_cache" \
    "category: cookies_local_storage_session" \
    "category: fingerprint_preferences" \
    "category: new_identity_cleanup" \
    "category: runtime_integration_consistency" \
    "check_type: ci_static" \
    "check_type: manual_runtime" \
    "current_status: blocked_by_default" \
    "live_network_required: false"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: leak validation report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if ! printf '%s' "$report" | grep -q "cef_proxy_clearnet_fallback_allowed: false"; then
    if ! printf '%s' "$report" | grep -q "clearnet_fallback_allowed: false"; then
      echo "error: leak validation must record clearnet fallback disabled." >&2
      exit 1
    fi
  fi

  for phrase in untraceable "guaranteed anonymous" leak-free fingerprint-proof; do
    if printf '%s' "$report" | grep -qi "$phrase"; then
      if ! printf '%s' "$report" | grep -Eqi "(must not|does not claim|does not prove|forbidden|prohibited).*$phrase"; then
        echo "error: leak validation report must not claim: $phrase" >&2
        exit 1
      fi
    fi
  done

  if printf '%s' "$report" | grep -Eqi '(claim|guarantee|perform).*secure deletion'; then
    echo "error: leak validation report must not claim secure deletion." >&2
    exit 1
  fi
}

validate_manual_plan() {
  plan="$1"

  for pattern in \
    "manual runtime leak validation plan" \
    "Requires local CEF SDK and Tor" \
    "Does not prove anonymity" \
    "Confirm CEF/Chromium uses the configured Tor SOCKS endpoint" \
    "Confirm DNS does not use the system resolver" \
    "Confirm WebRTC is disabled or restricted" \
    "not secure deletion"
  do
    if ! printf '%s' "$plan" | grep -q "$pattern"; then
      echo "error: manual plan missing expected line: $pattern" >&2
      exit 1
    fi
  done
}

ltor_print_local_leak_validation_intro

case "$MODE" in
  --check-only)
    report="$(ltor_run_runtime_leak_validation_report "$ROOT")"
    validate_report "$report"
    echo ""
    echo "Local CEF SDK: $(ltor_detect_local_cef_sdk "$ROOT")"
    echo "Local Tor: $(ltor_detect_local_tor)"
    echo "Runtime leak validation check passed (CI-safe static report)."
    ;;
  --summary)
    ltor_run_runtime_leak_validation_report "$ROOT"
    ;;
  --manual-plan)
    plan="$(ltor_run_runtime_leak_validation_report "$ROOT" --manual-plan)"
    validate_manual_plan "$plan"
    printf '%s\n' "$plan"
    echo ""
    echo "Local CEF SDK: $(ltor_detect_local_cef_sdk "$ROOT")"
    echo "Local Tor: $(ltor_detect_local_tor)"
    echo "Manual plan validated (no live leak tests were run)."
    ;;
  --json)
    ltor_run_runtime_leak_validation_report "$ROOT" --json
    ;;
esac
