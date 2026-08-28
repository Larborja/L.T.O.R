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
Usage: $0 [--check-only|--plan|--with-binary|--readiness|--manual-live-spawn-plan|--manual-live-spawn|--manual-bootstrap-plan|--manual-bootstrap-run|--manual-cef-proxy-readiness-plan|--manual-cef-proxy-readiness-run|--help]

Modes:
  --check-only  Print runtime demo report from current env (default, CI-safe)
  --plan        Regenerate tor_runtime_summary.json and print demo report
  --with-binary Require LTOR_TOR_BINARY; print binary-aware planning report
  --readiness   Prepare demo ready status file and print readiness wiring report
  --manual-live-spawn-plan  Local-only dry-run of the gated live spawn harness (no attempt; CI-safe)
  --manual-live-spawn       Local-only human-attended gated live spawn attempt (refuses unless ALL gates set)
  --manual-bootstrap-plan   Local-only dry-run of the bootstrap live-run command harness (no daemon start; CI-safe)
  --manual-bootstrap-run    Local-only human-attended bootstrap live-run command (refuses unless ALL gates set; gated execution scaffold)
  --manual-cef-proxy-readiness-plan  Local-only dry-run of CEF Tor-proxy readiness harness (no CEF apply; CI-safe)
  --manual-cef-proxy-readiness-run   Local-only human-attended CEF Tor-proxy readiness attempt (refuses unless ALL gates set; no browsing)
  --help        Show this help

Environment:
  LTOR_RUN_TOR_RUNTIME_TESTS      Opt in to launch planning (1, true, yes)
  LTOR_TOR_BINARY                 Path to developer-installed Tor binary
  LTOR_TOR_SOCKS_HOST             Default 127.0.0.1
  LTOR_TOR_SOCKS_PORT             Default 9050
  LTOR_TOR_DATA_DIR               Approved temp path only (see $DOC)
  LTOR_TOR_READINESS_FROM_STATUS  Opt in to load readiness from status file (1, true, yes)
  LTOR_TOR_STATUS_PATH            Tor status JSON path (default generated/tor_status.json)

Tor is never spawned by this scaffold. See $DOC and docs/local-demo.md.
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --plan | --with-binary | --readiness | --manual-live-spawn-plan | --manual-live-spawn | --manual-bootstrap-plan | --manual-bootstrap-run | --manual-cef-proxy-readiness-plan | --manual-cef-proxy-readiness-run)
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
    "socks_endpoint: 127.0.0.1:9050" \
    "readiness_state:"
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

run_readiness() {
  ltor_print_local_tor_demo_intro
  echo
  ltor_require_cargo
  cd "$ROOT"

  echo "==> Preparing local Tor readiness demo status (no spawn)"
  ltor_prepare_tor_readiness_demo_status "$ROOT"

  echo
  echo "==> Tor readiness wiring report (opt-in status file)"
  export LTOR_TOR_READINESS_FROM_STATUS=1
  export LTOR_TOR_STATUS_PATH="$ROOT/build/local-tor-demo/tor_status_ready.json"
  report="$(ltor_run_tor_readiness_demo_report "$ROOT")"
  unset LTOR_TOR_READINESS_FROM_STATUS
  unset LTOR_TOR_STATUS_PATH
  printf '%s\n' "$report"

  for pattern in \
    "local Tor readiness wiring report" \
    "readiness_state: ready_from_opt_in_check" \
    "can_browse: true" \
    "tor_spawned: false"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: readiness report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  echo
  echo "OK: local Tor readiness demo completed (Tor was not spawned)."
  echo "To wire readiness in other demos:"
  echo "  export LTOR_TOR_READINESS_FROM_STATUS=1"
  echo "  export LTOR_TOR_STATUS_PATH=$ROOT/build/local-tor-demo/tor_status_ready.json"
}

run_manual_live_spawn_plan() {
  ltor_print_local_tor_demo_intro
  echo
  ltor_require_cargo
  cd "$ROOT"

  echo "==> Gated live Tor spawn harness (plan / dry-run; no attempt; CI-safe)"
  echo "This mode never spawns Tor, never launches CEF, never applies proxy, never unlocks browsing."
  echo
  cargo run -q -p ltor-native-bridge --bin ltor-tor-manual-live-spawn -- --plan
}

run_manual_live_spawn() {
  ltor_print_local_tor_demo_intro
  echo

  if [ -n "${CI:-}" ]; then
    echo "error: --manual-live-spawn is local-only and must never run in CI." >&2
    exit 1
  fi

  ltor_require_cargo
  cd "$ROOT"

  echo "==> Gated live Tor spawn harness (--execute; human-attended, local-only)"
  echo "WARNING: this may spawn a fixed 'tor --version' via the existing gated implementation if"
  echo "         every explicit gate is satisfied. It does not start the Tor daemon, connect,"
  echo "         probe SOCKS, query the control port, launch CEF, apply proxy, or unlock browsing."
  echo "WARNING: it refuses to proceed unless ALL required gates are set (see --help)."
  echo
  cargo run -q -p ltor-native-bridge --bin ltor-tor-manual-live-spawn -- --execute
}

run_manual_bootstrap_plan() {
  ltor_print_local_tor_demo_intro
  echo
  ltor_require_cargo
  cd "$ROOT"

  echo "==> Bootstrap live-run command harness (plan / dry-run; no daemon start; CI-safe)"
  echo "This mode never spawns Tor, never launches CEF, never applies proxy, never unlocks browsing."
  echo
  cargo run -q -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --plan
}

run_manual_bootstrap_run() {
  ltor_print_local_tor_demo_intro
  echo

  if [ -n "${CI:-}" ]; then
    echo "error: --manual-bootstrap-run is local-only and must never run in CI." >&2
    exit 1
  fi

  ltor_require_cargo
  cd "$ROOT"

  echo "==> Bootstrap live-run command harness (--execute; human-attended, local-only)"
  echo "WARNING: this evaluates execute mode for the fixed daemon argv shape if every gate is satisfied."
  echo "WARNING: live daemon execution uses the gated bounded execution scaffold (human-attended only; not for CI)."
  echo "WARNING: it does not connect, probe SOCKS, query the control port, launch CEF, apply proxy, or unlock browsing."
  echo
  cargo run -q -p ltor-native-bridge --bin ltor-tor-bootstrap-manual-run -- --execute
}

run_manual_cef_proxy_readiness_plan() {
  ltor_print_local_tor_demo_intro
  echo
  ltor_require_cargo
  cd "$ROOT"

  echo "==> CEF Tor-proxy readiness harness (plan / dry-run; no CEF apply; CI-safe)"
  echo "This mode never spawns Tor, never probes SOCKS, never launches CEF, never applies proxy, never unlocks browsing."
  echo
  cargo run -q -p ltor-native-bridge --bin ltor-cef-tor-proxy-readiness-manual-run -- --plan
}

run_manual_cef_proxy_readiness_run() {
  ltor_print_local_tor_demo_intro
  echo

  if [ -n "${CI:-}" ]; then
    echo "error: --manual-cef-proxy-readiness-run is local-only and must never run in CI." >&2
    exit 1
  fi

  ltor_require_cargo
  cd "$ROOT"

  echo "==> CEF Tor-proxy readiness harness (--execute; human-attended, local-only)"
  echo "WARNING: this evaluates CEF proxy readiness for 127.0.0.1:9050 if bootstrap and SOCKS preconditions pass."
  echo "WARNING: it does not browse, does not run leak tests, does not query control port, does not add clearnet fallback or proxy bypass."
  echo
  cargo run -q -p ltor-native-bridge --bin ltor-cef-tor-proxy-readiness-manual-run -- --execute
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
  --readiness)
    run_readiness
    ;;
  --manual-live-spawn-plan)
    run_manual_live_spawn_plan
    ;;
  --manual-live-spawn)
    run_manual_live_spawn
    ;;
  --manual-bootstrap-plan)
    run_manual_bootstrap_plan
    ;;
  --manual-bootstrap-run)
    run_manual_bootstrap_run
    ;;
  --manual-cef-proxy-readiness-plan)
    run_manual_cef_proxy_readiness_plan
    ;;
  --manual-cef-proxy-readiness-run)
    run_manual_cef_proxy_readiness_run
    ;;
esac
