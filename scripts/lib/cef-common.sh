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

ltor_cef_find_macos_framework_resources_path() {
  cef_root="$1"
  fw="$cef_root/Release/Chromium Embedded Framework.framework"
  if [ ! -d "$fw" ]; then
    return 1
  fi
  for candidate in \
    "$fw/Resources" \
    "$fw/Versions/A/Resources" \
    "$fw/Versions/Current/Resources"
  do
    if [ -d "$candidate" ]; then
      printf '%s\n' "$candidate"
      return 0
    fi
  done
  return 1
}

ltor_validate_cef_sdk_layout() {
  cef_root="$1"
  LTOR_CEF_SDK_LAYOUT_VALID=0
  LTOR_CEF_SDK_LINK_READY=0
  LTOR_CEF_SDK_LIBCEF_BINARY=0
  LTOR_CEF_SDK_LAYOUT_KIND="unknown"
  LTOR_CEF_SDK_RESOURCES_PATH=""

  if [ -z "$cef_root" ] || [ ! -d "$cef_root" ]; then
    return 1
  fi

  generic_ok=0
  if [ -d "$cef_root/include" ] && [ -d "$cef_root/Resources" ] \
    && [ -d "$cef_root/Release" ]; then
    generic_ok=1
  fi

  macos_ok=0
  macos_fw=0
  macos_resources=""
  if [ -d "$cef_root/Release/Chromium Embedded Framework.framework" ]; then
    macos_fw=1
    if macos_resources="$(ltor_cef_find_macos_framework_resources_path "$cef_root")"; then
      if [ -d "$cef_root/include" ] && [ -d "$cef_root/libcef_dll" ] \
        && [ -d "$cef_root/cmake" ] && [ -d "$cef_root/Release" ]; then
        macos_ok=1
      fi
    fi
  fi

  if [ "$generic_ok" -eq 1 ]; then
    LTOR_CEF_SDK_LAYOUT_KIND="generic"
    LTOR_CEF_SDK_LAYOUT_VALID=1
    LTOR_CEF_SDK_RESOURCES_PATH="$cef_root/Resources"
  elif [ "$macos_ok" -eq 1 ]; then
    LTOR_CEF_SDK_LAYOUT_KIND="macos_framework"
    LTOR_CEF_SDK_LAYOUT_VALID=1
    LTOR_CEF_SDK_RESOURCES_PATH="$macos_resources"
  else
    echo "CEF SDK layout incomplete at $cef_root"
    if [ "$macos_fw" -eq 1 ]; then
      echo "  layout_kind: macos_framework (incomplete)"
      missing=""
      for subdir in include libcef_dll cmake Release; do
        if [ ! -d "$cef_root/$subdir" ]; then
          missing="$missing $subdir/"
        fi
      done
      if [ -z "$macos_resources" ]; then
        missing="$missing Release/Chromium Embedded Framework.framework/Resources"
      fi
      if [ -n "$missing" ]; then
        echo "  missing:$missing"
      fi
    else
      echo "  layout_kind: generic (incomplete)"
      missing=""
      for subdir in include Resources Release; do
        if [ ! -d "$cef_root/$subdir" ]; then
          missing="$missing $subdir/"
        fi
      done
      if [ -n "$missing" ]; then
        echo "  missing:$missing"
      fi
    fi
    return 1
  fi

  if [ -f "$cef_root/Release/libcef.so" ] \
    || [ -f "$cef_root/Release/libcef.dll" ] \
    || [ -f "$cef_root/Release/libcef.lib" ] \
    || [ -d "$cef_root/Release/Chromium Embedded Framework.framework" ]; then
    LTOR_CEF_SDK_LIBCEF_BINARY=1
  else
    echo "CEF SDK Release/ present but libcef binary not detected at $cef_root/Release/"
  fi

  if [ -d "$cef_root/libcef_dll" ] && [ -d "$cef_root/cmake" ] \
    && [ "$LTOR_CEF_SDK_LIBCEF_BINARY" -eq 1 ]; then
    LTOR_CEF_SDK_LINK_READY=1
  else
    echo "CEF libcef linking prerequisites:"
    if [ ! -d "$cef_root/libcef_dll" ]; then
      echo "  missing libcef_dll/"
    fi
    if [ ! -d "$cef_root/cmake" ]; then
      echo "  missing cmake/"
    fi
    if [ "$LTOR_CEF_SDK_LIBCEF_BINARY" -eq 0 ]; then
      echo "  missing libcef binary under Release/"
    fi
  fi

  echo "OK: CEF SDK layout valid (layout_kind: $LTOR_CEF_SDK_LAYOUT_KIND)"
  echo "  path: $cef_root"
  if [ -n "$LTOR_CEF_SDK_RESOURCES_PATH" ]; then
    echo "  resources_path: $LTOR_CEF_SDK_RESOURCES_PATH"
  fi
  return 0
}

ltor_cef_launch_status_hint() {
  if [ "${LTOR_CEF_SDK_LAYOUT_VALID:-0}" -eq 1 ]; then
    if [ "${LTOR_CEF_SDK_LINK_READY:-0}" -eq 1 ]; then
      echo "local_build_ready (set LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 after -DLTOR_CEF_LINK_LIBCEF=ON)"
    else
      echo "local_build_ready (libcef linking pending; run ./scripts/run-local-cef-demo.sh --link-check)"
    fi
  else
    echo "local_launch_unavailable (incomplete SDK layout)"
  fi
}

ltor_cef_generated_start_page_path() {
  root="$1"
  printf '%s/build/local-cef-demo/generated/ltor-start-page.html\n' "$root"
}

ltor_prepare_cef_start_page() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required to prepare the CEF start page." >&2
    return 1
  fi

  output_path="$(ltor_cef_generated_start_page_path "$root")"
  mkdir -p "$(dirname "$output_path")"
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-prepare-cef-start-page -- "$output_path"
  )
}

ltor_run_cef_navigation_gate_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the CEF navigation gate report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-cef-navigation-demo
  )
}

ltor_run_cef_download_gate_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the CEF download gate report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-cef-download-demo
  )
}

ltor_run_cef_permission_gate_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the CEF permission gate report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-cef-permission-demo
  )
}

ltor_run_cef_protocol_gate_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the CEF protocol gate report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-cef-protocol-demo
  )
}

ltor_run_cef_proxy_settings_report() {
  root="$1"
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo is required for the CEF Tor proxy settings report." >&2
    return 1
  fi
  (
    cd "$root" || exit 1
    cargo run -q -p ltor-native-bridge --bin ltor-cef-proxy-demo
  )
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

Expected directories under LTOR_CEF_ROOT (generic Linux/Windows layout):
  include/  Resources/  Release/  libcef_dll/  cmake/

macOS standard distributions may omit top-level Resources/ and place framework
resources under Release/Chromium Embedded Framework.framework/Resources instead.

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

This path prepares the first local browser-window attempt. It is not a fully
functional browser. Runtime privacy enforcement is not complete yet.

CEF is not required for normal CI or ./scripts/check-all.sh.
EOF
}
