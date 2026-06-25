#!/bin/sh
# Local-only fingerprint runtime preferences demo runner.
# Default --check-only mode is CI-safe (no CEF SDK or Tor required).
# Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/fingerprint-common.sh
. "$ROOT/scripts/lib/fingerprint-common.sh"

DOC="docs/fingerprint-runtime-preferences.md"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--summary|--help]

Modes:
  --check-only  Validate fingerprint runtime preferences report (default, CI-safe)
  --summary     Print human-readable fingerprint preferences report
  --help        Show this help

No CEF startup, Tor spawn, UI dev server, backend, database, or network calls.
See $DOC
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --summary)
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
    "fingerprint runtime preferences report" \
    "does not guarantee anonymity" \
    "not complete protection" \
    "fingerprint_mode: standard" \
    "security_level: standard" \
    "webrtc_policy: disabled" \
    "media_devices_policy: disabled" \
    "geolocation_policy: blocked_by_default" \
    "notifications_policy: blocked_by_default" \
    "fingerprint_surface_reduction_enabled: true" \
    "complete_protection_claimed: false" \
    "runtime_enforcement_active: false" \
    "enforcement_phase: not_complete_protection" \
    "intended_disable_webrtc_flag: --disable-webrtc"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: fingerprint report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: fingerprint report must not claim untraceability." >&2
    exit 1
  fi

  if printf '%s' "$report" | grep -qi "guaranteed anonymous"; then
    echo "error: fingerprint report must not claim guaranteed anonymity." >&2
    exit 1
  fi

  if printf '%s' "$report" | grep -Eqi 'complete fingerprint protection|fingerprint-proof'; then
    echo "error: fingerprint report must not claim complete fingerprint protection." >&2
    exit 1
  fi
}

run_check_only() {
  ltor_print_local_fingerprint_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: check-only (CI-safe)"
  echo

  if ! grep -q "mod fingerprint_runtime_preferences" "$ROOT/crates/ltor-native-bridge/src/lib.rs"; then
    echo "error: fingerprint runtime preferences module not wired in native bridge." >&2
    exit 1
  fi

  if ! grep -q "ltor-fingerprint-runtime-demo" "$ROOT/crates/ltor-native-bridge/Cargo.toml"; then
    echo "error: missing ltor-fingerprint-runtime-demo binary." >&2
    exit 1
  fi

  echo "==> Fingerprint runtime preferences report"
  report="$(ltor_run_fingerprint_runtime_report "$ROOT")"
  printf '%s\n' "$report"
  validate_report "$report"

  echo
  echo "OK: fingerprint runtime preferences dry-run completed."
  echo "See $DOC"
}

case "$MODE" in
  --check-only)
    run_check_only
    ;;
  --summary)
    ltor_run_fingerprint_runtime_report "$ROOT"
    ;;
esac
