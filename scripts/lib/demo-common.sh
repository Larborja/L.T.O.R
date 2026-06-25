#!/bin/sh
# Shared helpers for L.T.O.R local demo scripts.
# Source from scripts/*.sh after setting ROOT.

ltor_native_binary_path() {
  root="$1"
  if command -v cmake >/dev/null 2>&1; then
    printf '%s/build/apps/desktop/native/ltor-desktop\n' "$root"
  else
    printf '%s/build/check-native-placeholder/ltor-desktop\n' "$root"
  fi
}

ltor_print_prototype_intro() {
  cat <<'EOF'
L.T.O.R local prototype demo
----------------------------
Experimental prototype — does not guarantee anonymity.

What this demo shows:
  - Native shell status dashboard (terminal output)
  - React UI status dashboard (browser chrome placeholder)

What is NOT active yet:
  - Real CEF/Chromium browsing (cef_runtime_active: false)
  - Tor process launch (runtime planning scaffold only)
  - Runtime leak protection
  - Packaged installer or GitHub Release binaries

Docs: docs/local-demo.md · docs/visible-prototype.md · docs/prototype-roadmap.md
EOF
}

ltor_require_node() {
  if ! command -v node >/dev/null 2>&1; then
    echo "error: node is not installed (required for the UI demo)." >&2
    echo "Install Node.js 18+ from https://nodejs.org/ or your package manager." >&2
    exit 1
  fi
  if ! command -v npm >/dev/null 2>&1; then
    echo "error: npm is not installed (required for the UI demo)." >&2
    echo "Install Node.js/npm from https://nodejs.org/ or your package manager." >&2
    exit 1
  fi
}

ltor_require_native_toolchain() {
  if command -v cmake >/dev/null 2>&1; then
    return 0
  fi
  if command -v c++ >/dev/null 2>&1; then
    return 0
  fi
  if command -v clang++ >/dev/null 2>&1; then
    return 0
  fi
  if command -v g++ >/dev/null 2>&1; then
    return 0
  fi
  echo "error: CMake or a C++17 compiler is required for the native demo." >&2
  echo "Install cmake and/or a C++ toolchain (build-essential on Linux, Xcode CLT on macOS)." >&2
  exit 1
}
