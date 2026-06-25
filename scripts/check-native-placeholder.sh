#!/bin/sh
# Build and smoke-run the native C++ placeholder shell.
# Required tools: CMake (preferred) or a C++17 compiler (c++, clang++, g++)
# Does not require CEF SDK or Tor.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
NATIVE_DIR="$ROOT/apps/desktop/native"
CMAKE_BUILD_DIR="$ROOT/build"
MANUAL_BUILD_DIR="$ROOT/build/check-native-placeholder"
BINARY=""

echo "==> L.T.O.R native placeholder check"
echo "Repository: $ROOT"

find_cxx() {
  if command -v c++ >/dev/null 2>&1; then
    printf '%s\n' c++
    return 0
  fi
  if command -v clang++ >/dev/null 2>&1; then
    printf '%s\n' clang++
    return 0
  fi
  if command -v g++ >/dev/null 2>&1; then
    printf '%s\n' g++
    return 0
  fi
  return 1
}

run_smoke_test() {
  exe="$1"
  if [ ! -x "$exe" ]; then
    echo "error: expected executable at $exe" >&2
    exit 1
  fi

  echo "==> Smoke-running native placeholder: $exe"
  cd "$ROOT"
  output="$(mktemp "${TMPDIR:-/tmp}/ltor-native-smoke.XXXXXX")"
  trap 'rm -f "$output"' EXIT INT TERM

  set +e
  "$exe" >"$output" 2>&1
  exit_code=$?
  set -e

  case "$exit_code" in
    0) ;;
    5)
      echo "Note: placeholder exited 5 (navigation blocked — expected without Tor)."
      ;;
    *)
      echo "error: native placeholder exited with status $exit_code." >&2
      cat "$output" >&2
      exit 1
      ;;
  esac

  if ! grep -q "placeholder" "$output"; then
    echo "error: native placeholder output did not mention placeholder lifecycle." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "prototype status dashboard" "$output"; then
    echo "error: native placeholder output did not include prototype status dashboard." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "cef_runtime_active: false" "$output"; then
    echo "error: runtime scaffold must report cef_runtime_active: false." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Navigation gating" "$output"; then
    echo "error: native placeholder output missing navigation gating summary." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "file:///etc/passwd" "$output"; then
    echo "error: navigation gating summary missing unsafe file URL sample." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "tor_not_ready" "$output"; then
    echo "error: navigation gating summary missing Tor-gated navigation note." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Download gating" "$output"; then
    echo "error: native placeholder output missing download gating summary." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "report.pdf" "$output"; then
    echo "error: download gating summary missing external download sample." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Permission gating" "$output"; then
    echo "error: native placeholder output missing permission gating summary." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Protocol gating" "$output"; then
    echo "error: native placeholder output missing protocol gating summary." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "sensitive_permission_blocked" "$output"; then
    echo "error: permission gating summary missing sensitive permission block sample." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Tor runtime planning:" "$output"; then
    echo "error: native placeholder output missing Tor runtime planning summary." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "runtime_disabled" "$output"; then
    echo "error: Tor runtime planning summary must report runtime_disabled by default." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Start page:" "$output"; then
    echo "error: native placeholder output missing start page status." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Start page reason: start_page_locked_waiting_for_tor" "$output"; then
    echo "error: start page summary must report locked_waiting_for_tor by default." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "Tor-first routing pending" "$output"; then
    echo "error: start page output missing Tor-first routing pending title." >&2
    cat "$output" >&2
    exit 1
  fi

  if ! grep -q "CEF runtime enforcement is not active" "$output"; then
    echo "error: navigation gating summary must state CEF enforcement is not active." >&2
    cat "$output" >&2
    exit 1
  fi

  echo "OK: native placeholder built and smoke-run succeeded."
}

build_with_cmake() {
  echo "==> Building native placeholder with CMake"
  cmake -S "$ROOT" -B "$CMAKE_BUILD_DIR"
  cmake --build "$CMAKE_BUILD_DIR"

  BINARY="$CMAKE_BUILD_DIR/apps/desktop/native/ltor-desktop"
  if [ ! -x "$BINARY" ]; then
    echo "error: CMake build did not produce $BINARY" >&2
    exit 1
  fi
}

build_with_compiler() {
  CXX="$(find_cxx)" || {
    echo "error: no C++ compiler found (need c++, clang++, or g++)." >&2
    echo "Install a C++ toolchain or CMake to build the native placeholder." >&2
    exit 1
  }

  echo "==> cmake not found; building native placeholder with $CXX"
  mkdir -p "$MANUAL_BUILD_DIR"

  POLICY_JSON="$NATIVE_DIR/generated/policy_summary.json"
  TOR_JSON="$NATIVE_DIR/generated/tor_status.json"
  TOR_RUNTIME_JSON="$NATIVE_DIR/generated/tor_runtime_summary.json"
  START_PAGE_JSON="$NATIVE_DIR/generated/start_page_summary.json"
  IDENTITY_JSON="$NATIVE_DIR/generated/new_identity_summary.json"
  ENFORCEMENT_JSON="$NATIVE_DIR/generated/enforcement_state.json"
  ACTION_GATE_JSON="$NATIVE_DIR/generated/action_gate_summary.json"

  for json in "$POLICY_JSON" "$TOR_JSON" "$TOR_RUNTIME_JSON" "$START_PAGE_JSON" "$IDENTITY_JSON" "$ENFORCEMENT_JSON" "$ACTION_GATE_JSON"; do
    if [ ! -f "$json" ]; then
      echo "error: missing generated bridge JSON: $json" >&2
      exit 1
    fi
  done

  BINARY="$MANUAL_BUILD_DIR/ltor-desktop"
  # shellcheck disable=SC2086
  "$CXX" -std=c++17 -Wall -Wextra -DLTOR_CEF_PLACEHOLDER=1 \
    -DLTOR_VERSION=\"0.1.0\" \
    -DLTOR_POLICY_SUMMARY_PATH=\"$POLICY_JSON\" \
    -DLTOR_TOR_STATUS_PATH=\"$TOR_JSON\" \
    -DLTOR_TOR_RUNTIME_SUMMARY_PATH=\"$TOR_RUNTIME_JSON\" \
    -DLTOR_START_PAGE_SUMMARY_PATH=\"$START_PAGE_JSON\" \
    -DLTOR_NEW_IDENTITY_SUMMARY_PATH=\"$IDENTITY_JSON\" \
    -DLTOR_ENFORCEMENT_STATE_PATH=\"$ENFORCEMENT_JSON\" \
    -DLTOR_ACTION_GATE_SUMMARY_PATH=\"$ACTION_GATE_JSON\" \
    -I"$NATIVE_DIR/include" \
    -o "$BINARY" \
    "$NATIVE_DIR/src/app_config.cpp" \
    "$NATIVE_DIR/src/application.cpp" \
    "$NATIVE_DIR/src/browser_shell.cpp" \
    "$NATIVE_DIR/src/main.cpp" \
    "$NATIVE_DIR/src/policy_bridge.cpp" \
    "$NATIVE_DIR/src/tor_status_bridge.cpp" \
    "$NATIVE_DIR/src/tor_runtime_bridge.cpp" \
    "$NATIVE_DIR/src/start_page_bridge.cpp" \
    "$NATIVE_DIR/src/enforcement_state_bridge.cpp" \
    "$NATIVE_DIR/src/action_gate_bridge.cpp" \
    "$NATIVE_DIR/src/new_identity_bridge.cpp" \
    "$NATIVE_DIR/src/navigation_bridge.cpp" \
    "$NATIVE_DIR/src/download_bridge.cpp" \
    "$NATIVE_DIR/src/cef_policy_enforcement.cpp" \
    "$NATIVE_DIR/src/cef_hook_interfaces.cpp" \
    "$NATIVE_DIR/src/navigation_gate.cpp" \
    "$NATIVE_DIR/src/download_gate.cpp" \
    "$NATIVE_DIR/src/permission_gate.cpp" \
    "$NATIVE_DIR/src/protocol_gate.cpp" \
    "$NATIVE_DIR/src/runtime_shell.cpp"
}

if command -v cmake >/dev/null 2>&1; then
  build_with_cmake
else
  build_with_compiler
fi

run_smoke_test "$BINARY"
