#!/bin/sh
# Optional local CEF SDK path check.
# Does not download anything. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"
LOCAL_CEF_BASE="$ROOT/third_party_local/cef"
DOC="docs/cef-local-build.md"

echo "==> L.T.O.R local CEF SDK check"
echo "Repository: $ROOT"
echo ""
echo "This script is optional. CI and check-all.sh do not require CEF."
echo ""

if ! grep -q "\-\-link-check" "$ROOT/scripts/run-local-cef-demo.sh"; then
  echo "error: run-local-cef-demo.sh missing --link-check local libcef validation mode." >&2
  exit 1
fi

if ! grep -q "link-check" "$ROOT/$DOC"; then
  echo "error: $DOC must document local libcef link validation." >&2
  exit 1
fi

if ! grep -q "attempt-window" "$ROOT/$DOC"; then
  echo "error: $DOC must document local first-window attempt." >&2
  exit 1
fi

if ! grep -q "Helper" "$ROOT/docs/cef-local-build.md"; then
  echo "error: $DOC must document macOS CEF Helper app bundle staging." >&2
  exit 1
fi

if ! grep -q "build-standalone-cef" "$ROOT/docs/local-macos-alpha-package.md"; then
  echo "error: $DOC must document standalone CEF bundle build." >&2
  exit 1
fi

if ! grep -q "shutdown_clean" "$ROOT/$DOC"; then
  echo "error: $DOC must document clean CEF shutdown validation." >&2
  exit 1
fi

if ! grep -qi "Keychain\|Safe Storage" "$ROOT/$DOC"; then
  echo "error: $DOC must document denying Chromium Safe Storage / Keychain for private-alpha testing." >&2
  exit 1
fi

if ! grep -qi "ephemeral.*profile\|LTOR_CEF_EPHEMERAL" "$ROOT/$DOC"; then
  echo "error: $DOC must document ephemeral CEF profile/cache paths." >&2
  exit 1
fi

if ! grep -qi "private-alpha-validation-report" "$ROOT/docs/local-alpha-runtime-validation.md"; then
  echo "error: local-alpha-runtime-validation.md must reference private-alpha validation report template." >&2
  exit 1
fi

if ! grep -q "tor-runtime-supervision-plan.md" "$ROOT/docs/cef-local-build.md"; then
  echo "error: $DOC must reference tor-runtime-supervision-plan.md." >&2
  exit 1
fi

if ! grep -q "LTOR_TOR_CONTROL_PORT" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must document LTOR_TOR_CONTROL_PORT for passive detection." >&2
  exit 1
fi

if ! grep -q "tor-bootstrap-readiness-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference tor-bootstrap-readiness-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-tor-proxy-settings-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-tor-proxy-settings-scaffold." >&2
  exit 1
fi

if ! grep -q "tor-readiness-gated-runtime-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference tor-readiness-gated-runtime-scaffold." >&2
  exit 1
fi

if ! grep -q "tor-runtime-opt-in-local-launch-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference tor-runtime-opt-in-local-launch-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-navigation-policy-hooks" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-navigation-policy-hooks." >&2
  exit 1
fi

if ! grep -q "cef-download-permission-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-download-permission-policy." >&2
  exit 1
fi

if ! grep -q "cef-popup-window-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-popup-window-policy." >&2
  exit 1
fi

if ! grep -q "cef-javascript-dialog-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-javascript-dialog-policy." >&2
  exit 1
fi

if ! grep -q "cef-context-menu-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-context-menu-policy." >&2
  exit 1
fi

if ! grep -q "cef-devtools-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-devtools-policy." >&2
  exit 1
fi

if ! grep -q "cef-clipboard-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-clipboard-policy." >&2
  exit 1
fi

if ! grep -q "cef-file-dialog-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-file-dialog-policy." >&2
  exit 1
fi

if ! grep -q "cef-permission-request-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-permission-request-policy." >&2
  exit 1
fi

if ! grep -q "cef-media-device-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-media-device-policy." >&2
  exit 1
fi

if ! grep -q "cef-printing-policy" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-printing-policy." >&2
  exit 1
fi

if ! grep -q "cef-ssl-certificate-policy-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-ssl-certificate-policy-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-request-resource-policy-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-request-resource-policy-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-cookie-policy-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-cookie-policy-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-cache-storage-policy-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-cache-storage-policy-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-service-worker-policy-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-service-worker-policy-scaffold." >&2
  exit 1
fi

if ! grep -q "cef-extension-policy-scaffold" "$ROOT/docs/tor-runtime.md"; then
  echo "error: docs/tor-runtime.md must reference cef-extension-policy-scaffold." >&2
  exit 1
fi

if ! grep -q "ltor_build_linked_cef_runtime" "$ROOT/scripts/lib/cef-common.sh"; then
  echo "error: cef-common.sh must implement ltor_build_linked_cef_runtime." >&2
  exit 1
fi

echo "OK: local libcef link validation, first-window attempt, macOS Helper staging, and standalone bundle docs documented."
echo ""

print_setup_instructions() {
  cat <<EOF
CEF SDK not found at a configured local path.

L.T.O.R does not vendor CEF binaries. To prepare a local-only SDK path:

1. Read $DOC
2. Download a CEF standard binary distribution on your machine
   (https://cef-builds.spotifycdn.com/index.html)
3. Unpack it under:
     third_party_local/cef/
4. Configure CMake, for example:
     cmake -S . -B build \\
       -DLTOR_CEF_ROOT="\$PWD/third_party_local/cef/cef_binary_VERSION_platform"
     cmake --build build
5. Optional libcef link validation (local only):
     ./scripts/run-local-cef-demo.sh --link-check
6. Re-run: ./scripts/check-cef-local.sh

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

  if ltor_validate_cef_sdk_layout "$cef_root"; then
    echo "  layout_kind: ${LTOR_CEF_SDK_LAYOUT_KIND:-unknown}"
    echo ""
    echo "Note: LTOR_CEF_ROOT enables SDK detection for placeholder and optional"
    echo "      ltor-cef-runtime scaffold builds (LTOR_ENABLE_LOCAL_CEF=ON)."
    return 0
  fi

  echo "warning: $label path exists but CEF SDK layout is incomplete"
  echo "  path: $cef_root"
  return 1
}

# 1) Explicit environment override
if [ -n "${LTOR_CEF_ROOT:-}" ]; then
  echo "Checking LTOR_CEF_ROOT=$LTOR_CEF_ROOT"
  if validate_cef_root "$LTOR_CEF_ROOT" "LTOR_CEF_ROOT"; then
    echo "  next: ./scripts/run-local-cef-demo.sh --link-check"
    echo "  next: ./scripts/run-local-cef-demo.sh --attempt-window"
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
        echo "Suggested local validation:"
        echo "  ./scripts/run-local-cef-demo.sh --link-check"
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
