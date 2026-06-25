#!/bin/sh
# Local-only CEF runtime demo runner.
# Default --check-only mode is CI-safe (no CEF SDK required).
# --build and --run require a local CEF SDK (LTOR_CEF_ROOT).
# Does not download CEF. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"

DOC="docs/cef-local-build.md"
BUILD_DIR="$ROOT/build/local-cef-demo"
MODE="--check-only"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--build|--run|--help]

Modes:
  --check-only  Validate scaffold + explain requirements (default, CI-safe)
  --build       Configure and build ltor-cef-runtime (requires local CEF SDK)
  --run         Build (if needed) and run the local CEF runtime demo scaffold
  --help        Show this help

Environment:
  LTOR_CEF_ROOT   Path to unpacked CEF SDK (optional if under third_party_local/cef/)

No Tor, backend, or database required. This is not a fully functional browser.
See docs/local-demo.md and $DOC
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  case "$1" in
    --check-only | --build | --run)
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
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: check-only (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  if CEF_ROOT="$(ltor_find_cef_root "$ROOT")"; then
    echo "Local CEF SDK detected:"
    echo "  $CEF_ROOT"
    echo
    echo "Next steps (developer machine only):"
    echo "  ./scripts/run-local-cef-demo.sh --build"
    echo "  ./scripts/run-local-cef-demo.sh --run"
  else
    echo "Local CEF SDK: not detected"
    ltor_print_cef_sdk_missing "$DOC"
    exit 0
  fi
}

require_cef_sdk() {
  if ! command -v cmake >/dev/null 2>&1; then
    echo "error: cmake is required for --build and --run modes." >&2
    exit 1
  fi

  if ! CEF_ROOT="$(ltor_find_cef_root "$ROOT")"; then
    echo "error: local CEF SDK not found for $MODE mode." >&2
    echo >&2
    ltor_print_cef_sdk_missing "$DOC" >&2
    exit 1
  fi

  export LTOR_CEF_ROOT="$CEF_ROOT"
}

build_runtime() {
  require_cef_sdk
  ltor_print_local_cef_demo_intro
  echo
  echo "==> Configuring local CEF runtime demo"
  echo "LTOR_CEF_ROOT=$LTOR_CEF_ROOT"
  echo "Build directory: $BUILD_DIR"
  echo

  rm -rf "$BUILD_DIR"
  cmake -S "$ROOT" -B "$BUILD_DIR" \
    -DLTOR_ENABLE_LOCAL_CEF=ON \
    -DLTOR_CEF_ROOT="$LTOR_CEF_ROOT"
  cmake --build "$BUILD_DIR" --target ltor-cef-runtime

  BINARY="$(ltor_cef_runtime_binary_path "$BUILD_DIR")"
  if [ ! -x "$BINARY" ]; then
    echo "error: expected executable at $BINARY" >&2
    exit 1
  fi

  echo
  echo "OK: built ltor-cef-runtime at $BINARY"
}

run_runtime() {
  BINARY="$(ltor_cef_runtime_binary_path "$BUILD_DIR")"
  if [ ! -x "$BINARY" ]; then
    build_runtime
    BINARY="$(ltor_cef_runtime_binary_path "$BUILD_DIR")"
  fi

  echo
  echo "==> Running local CEF runtime demo scaffold"
  echo "No real browser window is created. CefInitialize is not called."
  echo "Tor is not launched. Runtime privacy enforcement is not complete."
  echo

  set +e
  "$BINARY" >"$BUILD_DIR/run-local-cef-demo.log" 2>&1
  exit_code=$?
  set -e

  cat "$BUILD_DIR/run-local-cef-demo.log"

  case "$exit_code" in
    0|4)
      ;;
    *)
      echo "error: ltor-cef-runtime exited with status $exit_code" >&2
      exit 1
      ;;
  esac

  if ! grep -q "local-only CEF runtime demo" "$BUILD_DIR/run-local-cef-demo.log"; then
    echo "error: demo output missing expected banner." >&2
    exit 1
  fi

  if ! grep -q "CEF runtime config summary" "$BUILD_DIR/run-local-cef-demo.log"; then
    echo "error: demo output missing CEF runtime config summary." >&2
    exit 1
  fi

  echo
  echo "OK: local CEF runtime demo scaffold completed."
  echo "Note: browser_window_launch remains placeholder_only; this is not a fully functional browser."
}

case "$MODE" in
  --check-only)
    run_check_only
    ;;
  --build)
    build_runtime
    ;;
  --run)
    run_runtime
    ;;
esac
