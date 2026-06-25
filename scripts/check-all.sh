#!/bin/sh
# Run all available L.T.O.R validation checks.
# UI check: requires Node.js/npm
# Rust check: requires cargo
# Native placeholder check: requires CMake or a C++ compiler
# Does not require CEF SDK or Tor.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FAILED=0

run_check() {
  name="$1"
  script="$2"

  echo ""
  echo "============================================================"
  echo "$name"
  echo "============================================================"

  if sh "$script"; then
    echo "PASSED: $name"
  else
    echo "FAILED: $name" >&2
    FAILED=1
  fi
}

echo "L.T.O.R validation suite"
echo "Repository: $ROOT"
echo ""
echo "Required for current validation:"
echo "  - UI: Node.js + npm"
echo "  - Rust: cargo + rustfmt (pinned in rust-toolchain.toml)"
echo "  - Native placeholder: CMake or C++ compiler"
echo ""
echo "Optional / future (not required by these scripts):"
echo "  - Clippy (LTOR_CLIPPY_CHECK=1 with scripts/check-rust.sh)"
echo "  - CEF SDK local path (LTOR_CEF_ROOT / third_party_local/cef/ — scripts/check-cef-local.sh)"
echo "  - CEF runtime scaffold dry-run (scripts/check-cef-runtime-scaffold.sh)"
echo "  - Local CEF runtime demo (scripts/run-local-cef-demo.sh --check-only)"
echo "  - Local Tor runtime demo (scripts/run-local-tor-demo.sh --check-only)"
echo "  - Tor binary or system Tor daemon"
echo "  - Tor connectivity (LTOR_RUN_TOR_CONNECTIVITY_TESTS=1 via scripts/check-tor-connectivity.sh)"

run_check "UI check" "$ROOT/scripts/check-ui.sh"
run_check "Rust check" "$ROOT/scripts/check-rust.sh"
run_check "Native placeholder check" "$ROOT/scripts/check-native-placeholder.sh"

echo ""
if [ "$FAILED" -ne 0 ]; then
  echo "One or more checks failed." >&2
  exit 1
fi

echo "All checks passed."
echo ""
echo "Prototype launcher: ./scripts/ltor-prototype.sh status"
echo "Prototype dry-runs: ./scripts/ltor-prototype.sh check"
echo "Visible demo:       ./scripts/ltor-prototype.sh all (see docs/local-demo.md)"
