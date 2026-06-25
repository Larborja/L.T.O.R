#!/bin/sh
# Local-only Tor runtime demo runner.
# Default --check-only mode is CI-safe (no Tor binary required).
# Does not spawn Tor. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/tor-common.sh
. "$ROOT/scripts/lib/tor-common.sh"

DOC="docs/tor-runtime.md"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--plan|--with-binary|--help]

Modes:
  --check-only  Print runtime demo report from current env (default, CI-safe)
  --plan        Regenerate tor_runtime_summary.json and print demo report
  --with-binary Require LTOR_TOR_BINARY; print binary-aware planning report
  --help        Show this help

Environment:
  LTOR_RUN_TOR_RUNTIME_TESTS   Opt in to launch planning (1, true, yes)
  LTOR_TOR_BINARY              Path to developer-installed Tor binary
  LTOR_TOR_SOCKS_HOST          Default 127.0.0.1
  LTOR_TOR_SOCKS_PORT          Default 9050
  LTOR_TOR_DATA_DIR            Approved temp path only (see $DOC)

Tor is never spawned by this scaffold. See $DOC and docs/local-demo.md.
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --plan | --with-binary)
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

validate_demo_report() {
  report="$1"

  for pattern in \
    "local-only Tor runtime demo" \
    "does not guarantee anonymity" \
    "tor_spawn_enabled: false" \
    "socks_endpoint: 127.0.0.1:9050"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: demo report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: demo report must not claim untraceability." >&2
    exit 1
  fi

  if printf '%s' "$report" | grep -qi "guaranteed anonymous"; then
    echo "error: demo report must not claim guaranteed anonymity." >&2
    exit 1
  fi
}

run_check_only() {
  ltor_print_local_tor_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: check-only (CI-safe)"
  echo

  if ! "$ROOT/scripts/check-tor-runtime.sh"; then
    exit 1
  fi

  echo
  echo "==> Tor runtime demo report"
  report="$(ltor_run_tor_runtime_demo_report "$ROOT")"
  printf '%s\n' "$report"
  validate_demo_report "$report"

  echo
  echo "OK: local Tor runtime demo check completed."
  ltor_print_tor_setup_instructions "$DOC"
}

run_plan() {
  ltor_print_local_tor_demo_intro
  echo
  ltor_require_cargo
  cd "$ROOT"

  echo "==> Regenerating tor_runtime_summary.json"
  cargo run -q -p ltor-native-bridge --bin ltor-tor-runtime-summary

  echo
  echo "==> Tor runtime demo report"
  report="$(cargo run -q -p ltor-native-bridge --bin ltor-tor-runtime-demo)"
  printf '%s\n' "$report"
  validate_demo_report "$report"

  echo
  echo "OK: Tor runtime plan summary regenerated."
}

run_with_binary() {
  ltor_print_local_tor_demo_intro
  echo

  if [ -z "${LTOR_TOR_BINARY:-}" ]; then
    echo "error: --with-binary requires LTOR_TOR_BINARY." >&2
    echo "Example: LTOR_TOR_BINARY=/usr/bin/tor $0 --with-binary" >&2
    ltor_print_tor_setup_instructions "$DOC" >&2
    exit 1
  fi

  if [ ! -f "$LTOR_TOR_BINARY" ]; then
    echo "warning: configured Tor binary was not found at the provided path." >&2
    echo "The demo report will use tor_binary_path_label=configured_missing." >&2
    echo
  fi

  echo "==> Tor runtime demo report (binary-aware)"
  report="$(ltor_run_tor_runtime_demo_report "$ROOT")"
  printf '%s\n' "$report"
  validate_demo_report "$report"

  if [ "${LTOR_RUN_TOR_RUNTIME_TESTS:-0}" != "1" ]; then
    echo
    echo "Note: LTOR_RUN_TOR_RUNTIME_TESTS is not enabled."
    echo "Set LTOR_RUN_TOR_RUNTIME_TESTS=1 to validate launch planning with the configured binary."
  fi

  echo
  echo "OK: binary-aware Tor runtime demo check completed."
  echo "Tor was not spawned. Process supervision is future work."
}

case "$MODE" in
  --check-only)
    run_check_only
    ;;
  --plan)
    run_plan
    ;;
  --with-binary)
    run_with_binary
    ;;
esac
