#!/bin/sh
# Local developer runner for the L.T.O.R visible prototype dashboards.
# Guides native shell output and/or React UI dev server.
# Does not require CEF SDK, Tor, backend services, or a database.
# Not part of scripts/check-all.sh.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/demo-common.sh
. "$ROOT/scripts/lib/demo-common.sh"

usage() {
  cat <<EOF
Usage: $0 [--all|--native|--ui|--check-only|--help]

Modes:
  --all         Native dashboard excerpt, then React UI dev server (default)
  --native      Print native placeholder status dashboard only
  --ui          Build UI if needed and start Vite dev server on 127.0.0.1
  --check-only  Verify demo prerequisites without starting servers
  --help        Show this help

No CEF SDK, Tor binary, backend, or database required.
See docs/local-demo.md for details.
EOF
}

MODE=""

if [ "$#" -eq 0 ]; then
  MODE="--all"
else
  case "$1" in
    --all | --native | --ui | --check-only)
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

run_check_only() {
  echo "==> L.T.O.R local demo prerequisite check"
  echo "Repository: $ROOT"
  ltor_print_prototype_intro
  echo
  ltor_require_node
  ltor_require_native_toolchain
  "$ROOT/scripts/check-ui.sh"
  "$ROOT/scripts/check-native-placeholder.sh"
  echo
  echo "OK: demo prerequisites satisfied."
  echo "Run: ./scripts/run-local-demo.sh --all"
}

run_native_demo() {
  ltor_require_native_toolchain
  "$ROOT/scripts/run-visible-shell-demo.sh"
}

run_ui_demo() {
  ltor_require_node
  echo "==> React UI dashboard"
  echo "Building UI (via scripts/check-ui.sh)..."
  "$ROOT/scripts/check-ui.sh"
  echo
  echo "Starting Vite dev server on http://127.0.0.1:5173"
  echo "Open that URL in your browser to inspect the React prototype status dashboard."
  echo "Press Ctrl+C to stop the dev server."
  cd "$ROOT/apps/desktop/ui"
  exec npm run dev
}

case "$MODE" in
  --check-only)
    run_check_only
    ;;
  --native)
    ltor_print_prototype_intro
    echo
    run_native_demo
    ;;
  --ui)
    ltor_print_prototype_intro
    echo
    run_ui_demo
    ;;
  --all)
    ltor_print_prototype_intro
    echo
    run_native_demo
    echo
    echo "============================================================"
    echo "Next: React UI dashboard"
    echo "============================================================"
    echo
    run_ui_demo
    ;;
esac
