#!/bin/sh
# Shared helpers for local CEF SDK detection and demo scripts.
# Source from scripts/*.sh after setting ROOT.

ltor_find_cef_root() {
  root="$1"
  if [ -n "${LTOR_CEF_ROOT:-}" ] && [ -d "${LTOR_CEF_ROOT}/include" ]; then
    printf '%s\n' "$LTOR_CEF_ROOT"
    return 0
  fi
  if [ -d "$root/third_party_local/cef" ]; then
    for candidate in "$root"/third_party_local/cef/cef_binary_*; do
      if [ -d "$candidate/include" ]; then
        printf '%s\n' "$candidate"
        return 0
      fi
    done
  fi
  return 1
}

ltor_cef_runtime_binary_path() {
  build_dir="$1"
  printf '%s/apps/desktop/cef/ltor-cef-runtime\n' "$build_dir"
}

ltor_print_cef_sdk_missing() {
  doc="${1:-docs/cef-local-build.md}"
  cat <<EOF
Local CEF SDK not detected.

L.T.O.R does not vendor CEF binaries. To use the local-only CEF runtime demo:

1. Read $doc
2. Download a CEF standard binary distribution on your machine
3. Unpack under third_party_local/cef/cef_binary_*
4. Export LTOR_CEF_ROOT or pass it to CMake:
     export LTOR_CEF_ROOT="\$PWD/third_party_local/cef/cef_binary_VERSION_platform"
5. Re-run this script with --build or --run

Placeholder builds work without CEF:
  ./scripts/check-native-placeholder.sh
  ./scripts/run-local-demo.sh --check-only

This script does not download CEF.
EOF
}

ltor_print_local_cef_demo_intro() {
  cat <<'EOF'
L.T.O.R local-only CEF runtime demo
------------------------------------
Experimental prototype — does not guarantee anonymity.

This path prepares the first local browser-window scaffold. It is not a fully
functional browser. Runtime privacy enforcement is not complete yet.

CEF is not required for normal CI or ./scripts/check-all.sh.
EOF
}
