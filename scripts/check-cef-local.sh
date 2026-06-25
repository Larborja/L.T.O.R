#!/bin/sh
# Optional local CEF SDK path check.
# Does not download anything. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
LOCAL_CEF_BASE="$ROOT/third_party_local/cef"
DOC="docs/cef-local-build.md"

echo "==> L.T.O.R local CEF SDK check"
echo "Repository: $ROOT"
echo ""
echo "This script is optional. CI and check-all.sh do not require CEF."
echo ""

print_setup_instructions() {
  cat <<EOF
CEF SDK not found at a configured local path.

L.T.O.R does not vendor CEF binaries. To prepare a local-only SDK path:

1. Read $DOC
2. Download a Linux CEF standard binary distribution on your machine
   (https://cef-builds.spotifycdn.com/index.html)
3. Unpack it under:
     third_party_local/cef/
4. Configure CMake, for example:
     cmake -S . -B build \\
       -DLTOR_CEF_ROOT="\$PWD/third_party_local/cef/cef_binary_VERSION_linux64"
     cmake --build build
5. Re-run: ./scripts/check-cef-local.sh

Current placeholder builds work without CEF:
  ./scripts/check-native-placeholder.sh

Real CEF runtime (CefInitialize, browser window) is not active in the native placeholder.

For the local-only browser runtime scaffold, see docs/cef-local-build.md and:
  ./scripts/check-cef-runtime-scaffold.sh
EOF
}

validate_cef_root() {
  cef_root="$1"
  label="$2"

  if [ ! -d "$cef_root" ]; then
    return 1
  fi

  missing=""
  for subdir in include Resources Release; do
    if [ ! -d "$cef_root/$subdir" ]; then
      missing="$missing $subdir/"
    fi
  done

  if [ -n "$missing" ]; then
    echo "warning: $label path exists but is missing expected subdirs:$missing"
    echo "  path: $cef_root"
    return 1
  fi

  echo "OK: CEF SDK layout detected ($label)"
  echo "  path: $cef_root"
  if [ -d "$cef_root/cmake" ]; then
    echo "  cmake/: present (future libcef wiring)"
  fi
  if [ -d "$cef_root/libcef_dll" ]; then
    echo "  libcef_dll/: present (future wrapper build)"
  fi
  echo ""
  echo "Note: LTOR_CEF_ROOT enables SDK detection for placeholder and optional"
  echo "      ltor-cef-runtime scaffold builds (LTOR_ENABLE_LOCAL_CEF=ON)."
  return 0
}

# 1) Explicit environment override
if [ -n "${LTOR_CEF_ROOT:-}" ]; then
  echo "Checking LTOR_CEF_ROOT=$LTOR_CEF_ROOT"
  if validate_cef_root "$LTOR_CEF_ROOT" "LTOR_CEF_ROOT"; then
    exit 0
  fi
  echo ""
fi

# 2) Suggested repo-local convention
if [ -d "$LOCAL_CEF_BASE" ]; then
  echo "Scanning $LOCAL_CEF_BASE for unpacked cef_binary_* directories..."
  found=0
  for candidate in "$LOCAL_CEF_BASE"/cef_binary_*; do
    if [ -d "$candidate" ]; then
      found=1
      if validate_cef_root "$candidate" "third_party_local/cef"; then
        echo ""
        echo "Suggested CMake configure:"
        echo "  cmake -S . -B build -DLTOR_CEF_ROOT=\"$candidate\""
        exit 0
      fi
    fi
  done
  if [ "$found" -eq 0 ]; then
    echo "Directory exists but no cef_binary_* unpack found under $LOCAL_CEF_BASE"
    echo ""
  fi
else
  echo "Local convention path not present: $LOCAL_CEF_BASE"
  echo ""
fi

print_setup_instructions
exit 1
