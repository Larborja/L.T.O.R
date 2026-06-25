#!/bin/sh
# Optional local CEF browser runtime scaffold check.
# Default --dry-run mode is CI-safe (no CEF SDK required).
# Does not download anything. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="docs/cef-local-build.md"
DRY_RUN=1

if [ "${1:-}" = "--build" ]; then
  DRY_RUN=0
fi

echo "==> L.T.O.R CEF browser runtime scaffold check"
echo "Repository: $ROOT"
echo ""

required_files="
apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp
apps/desktop/cef/src/cef_browser_runtime.cpp
apps/desktop/cef/src/cef_browser_runtime_local.cpp
apps/desktop/cef/src/main.cpp
apps/desktop/cef/CMakeLists.txt
apps/desktop/native/include/ltor_desktop/navigation_gate.hpp
apps/desktop/native/src/navigation_gate.cpp
"

missing=0
for file in $required_files; do
  if [ ! -f "$ROOT/$file" ]; then
    echo "error: missing scaffold file: $file" >&2
    missing=1
  fi
done

if [ "$missing" -ne 0 ]; then
  exit 1
fi

echo "OK: CEF browser runtime scaffold source files present."

if ! grep -q "LTOR_ENABLE_LOCAL_CEF" "$ROOT/CMakeLists.txt"; then
  echo "error: root CMakeLists.txt missing LTOR_ENABLE_LOCAL_CEF option." >&2
  exit 1
fi

if ! grep -q "ltor-cef-runtime" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: apps/desktop/cef/CMakeLists.txt missing ltor-cef-runtime target." >&2
  exit 1
fi

if ! grep -q "LTOR_CEF_NAVIGATION_GATE_WIRED" "$ROOT/apps/desktop/cef/CMakeLists.txt"; then
  echo "error: CEF runtime scaffold missing navigation gate wiring define." >&2
  exit 1
fi

if [ -f "$ROOT/.github/workflows/ci.yml" ]; then
  if grep -q "LTOR_ENABLE_LOCAL_CEF" "$ROOT/.github/workflows/ci.yml"; then
    echo "error: CI workflow must not enable LTOR_ENABLE_LOCAL_CEF." >&2
    exit 1
  fi
  echo "OK: CI workflow does not require CEF runtime scaffold."
fi

if [ "$DRY_RUN" -eq 1 ]; then
  if command -v cmake >/dev/null 2>&1; then
    CMAKE_TEST_DIR="$ROOT/build/check-cef-runtime-scaffold-dry"
    rm -rf "$CMAKE_TEST_DIR"
    cmake -S "$ROOT" -B "$CMAKE_TEST_DIR" -DLTOR_ENABLE_LOCAL_CEF=OFF >/dev/null
    echo "OK: CMake configures with LTOR_ENABLE_LOCAL_CEF=OFF."
  else
    echo "Note: cmake not found; skipped default CMake configure check."
  fi

  echo ""
  echo "Dry-run mode (CI-safe): scaffold structure validated."
  echo "CEF SDK is not required for this check."
  echo ""
  echo "To build the local-only runtime scaffold when a CEF SDK is installed:"
  echo "  cmake -S . -B build-local-cef \\"
  echo "    -DLTOR_ENABLE_LOCAL_CEF=ON \\"
  echo "    -DLTOR_CEF_ROOT=\"\$PWD/third_party_local/cef/cef_binary_VERSION_linux64\""
  echo "  cmake --build build-local-cef --target ltor-cef-runtime"
  echo ""
  echo "Full build check: $0 --build"
  echo "See $DOC for SDK setup."
  exit 0
fi

echo ""
echo "Build mode: configuring local CEF runtime scaffold..."

if ! command -v cmake >/dev/null 2>&1; then
  echo "error: cmake is required for --build mode." >&2
  exit 1
fi

CEF_ROOT="${LTOR_CEF_ROOT:-}"
if [ -z "$CEF_ROOT" ] && [ -d "$ROOT/third_party_local/cef" ]; then
  for candidate in "$ROOT"/third_party_local/cef/cef_binary_*; do
    if [ -d "$candidate/include" ]; then
      CEF_ROOT="$candidate"
      break
    fi
  done
fi

if [ -z "$CEF_ROOT" ] || [ ! -d "$CEF_ROOT/include" ]; then
  cat <<EOF >&2
error: CEF SDK not found for --build mode.

Set LTOR_CEF_ROOT or unpack a SDK under third_party_local/cef/.
Read $DOC for setup instructions.

This script does not download CEF binaries.
EOF
  exit 1
fi

BUILD_DIR="$ROOT/build/check-cef-runtime-scaffold"
rm -rf "$BUILD_DIR"

cmake -S "$ROOT" -B "$BUILD_DIR" \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT="$CEF_ROOT"

cmake --build "$BUILD_DIR" --target ltor-cef-runtime

BINARY="$BUILD_DIR/apps/desktop/cef/ltor-cef-runtime"
if [ ! -x "$BINARY" ]; then
  echo "error: expected executable at $BINARY" >&2
  exit 1
fi

echo "==> Smoke-running ltor-cef-runtime"
set +e
"$BINARY" >"$ROOT/build/check-cef-runtime-scaffold-smoke.log" 2>&1
exit_code=$?
set -e

case "$exit_code" in
  0|4)
    ;;
  *)
    echo "error: ltor-cef-runtime exited with status $exit_code" >&2
    cat "$ROOT/build/check-cef-runtime-scaffold-smoke.log" >&2
    exit 1
    ;;
esac

if ! grep -q "local-only CEF browser runtime scaffold" "$ROOT/build/check-cef-runtime-scaffold-smoke.log"; then
  echo "error: runtime scaffold smoke output missing expected banner." >&2
  exit 1
fi

echo "OK: local CEF browser runtime scaffold built and smoke-run succeeded."
echo "Note: this is not a fully functional browser; CEF callbacks are not wired yet."
