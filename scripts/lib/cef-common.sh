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

# Export ignored build/ ephemeral CEF profile/cache paths for local private-alpha testing.
# Does not use Keychain, passwords, or macOS automation permissions.
ltor_cef_export_ephemeral_storage_env() {
  repo_root="$1"
  storage_root="${2:-build/local-cef-demo}"

  case "$storage_root" in
    /*) ;;
    *)
      if [ -n "$repo_root" ]; then
        storage_root="$(CDPATH= cd -- "$repo_root" && pwd)/$storage_root"
      else
        storage_root="$(CDPATH= cd -- "$(dirname -- "$storage_root")" 2>/dev/null && pwd)/$(basename -- "$storage_root")" 2>/dev/null \
          || storage_root="$PWD/$storage_root"
      fi
      ;;
  esac

  export LTOR_CEF_STORAGE_CWD="${repo_root:-$PWD}"
  export LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH="$storage_root"
  export LTOR_CEF_EPHEMERAL_PROFILE_PATH="$storage_root/profile"
  export LTOR_CEF_EPHEMERAL_CACHE_PATH="$storage_root/cache"
  mkdir -p "$LTOR_CEF_EPHEMERAL_PROFILE_PATH" "$LTOR_CEF_EPHEMERAL_CACHE_PATH"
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

ltor_cef_helper_binary_path() {
  build_dir="$1"
  printf '%s/apps/desktop/cef/ltor-cef-helper\n' "$build_dir"
}

ltor_cef_macos_dev_app_dir() {
  build_dir="$1"
  printf '%s/L.T.O.R CEF Dev.app\n' "$build_dir"
}

ltor_cef_macos_main_executable_name() {
  printf '%s\n' "ltor-cef-runtime"
}

ltor_cef_macos_helper_app_names() {
  main_exe="$(ltor_cef_macos_main_executable_name)"
  printf '%s\n' \
    "$main_exe Helper" \
    "$main_exe Helper (Alerts)" \
    "$main_exe Helper (GPU)" \
    "$main_exe Helper (Plugin)" \
    "$main_exe Helper (Renderer)"
}

ltor_cef_macos_app_runtime_path() {
  app_dir="$1"
  printf '%s/Contents/MacOS/%s\n' "$app_dir" "$(ltor_cef_macos_main_executable_name)"
}

ltor_cef_macos_app_framework_path() {
  app_dir="$1"
  printf '%s/Contents/Frameworks/Chromium Embedded Framework.framework\n' "$app_dir"
}

ltor_cef_macos_app_start_page_path() {
  app_dir="$1"
  printf '%s/Contents/Resources/ltor-start-page.html\n' "$app_dir"
}

ltor_cef_macos_count_helper_apps() {
  app_dir="$1"
  main_exe="$(ltor_cef_macos_main_executable_name)"
  count=0
  for helper_app in "$app_dir/Contents/Frameworks/${main_exe} Helper"*.app; do
    if [ -d "$helper_app" ]; then
      count=$((count + 1))
    fi
  done
  printf '%s\n' "$count"
}

ltor_cef_macos_runtime_detected() {
  runtime_path="$(ltor_cef_macos_app_runtime_path "$1")"
  [ -x "$runtime_path" ]
}

ltor_cef_macos_framework_detected() {
  framework_path="$(ltor_cef_macos_app_framework_path "$1")"
  [ -f "$framework_path/Chromium Embedded Framework" ] \
    || [ -L "$framework_path/Chromium Embedded Framework" ]
}

ltor_cef_macos_start_page_detected() {
  start_page_path="$(ltor_cef_macos_app_start_page_path "$1")"
  [ -f "$start_page_path" ]
}

ltor_cef_macos_standalone_bundle_complete() {
  app_dir="$1"
  helper_count="$(ltor_cef_macos_count_helper_apps "$app_dir")"
  ltor_cef_macos_runtime_detected "$app_dir" \
    && ltor_cef_macos_framework_detected "$app_dir" \
    && ltor_cef_macos_start_page_detected "$app_dir" \
    && [ "$helper_count" -ge 5 ]
}

ltor_cef_macos_write_helper_info_plist() {
  plist_path="$1"
  helper_name="$2"
  bundle_suffix="$3"
  cat >"$plist_path" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>${helper_name}</string>
  <key>CFBundleExecutable</key>
  <string>${helper_name}</string>
  <key>CFBundleIdentifier</key>
  <string>org.ltor.cef.dev.helper${bundle_suffix}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${helper_name}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleSignature</key>
  <string>????</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>LSEnvironment</key>
  <dict>
    <key>MallocNanoZone</key>
    <string>0</string>
  </dict>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>LSUIElement</key>
  <string>1</string>
  <key>NSSupportsAutomaticGraphicsSwitching</key>
  <true/>
</dict>
</plist>
EOF
}

ltor_cef_macos_write_main_info_plist() {
  plist_path="$1"
  main_exe="$2"
  cat >"$plist_path" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>${main_exe}</string>
  <key>CFBundleIdentifier</key>
  <string>org.ltor.cef.dev</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>L.T.O.R CEF Dev</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleSignature</key>
  <string>????</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSPrincipalClass</key>
  <string>NSApplication</string>
</dict>
</plist>
EOF
}

ltor_build_linked_cef_runtime() {
  repo_root="$1"
  build_dir="$2"
  cef_root="$3"

  if [ -z "$cef_root" ] || [ ! -d "$cef_root/include" ]; then
    echo "error: LTOR_CEF_ROOT is required for linked CEF runtime build." >&2
    return 1
  fi

  LTOR_CEF_ROOT="$cef_root"
  export LTOR_CEF_ROOT

  if ! ltor_validate_cef_sdk_layout "$cef_root"; then
    echo "error: CEF SDK layout is incomplete for libcef linking." >&2
    return 1
  fi
  if [ "${LTOR_CEF_SDK_LINK_READY:-0}" -ne 1 ]; then
    echo "error: libcef linking prerequisites are not met." >&2
    return 1
  fi

  echo "==> Building linked ltor-cef-runtime + ltor-cef-helper"
  echo "LTOR_CEF_ROOT=$cef_root"
  echo "Build directory: $build_dir"
  echo

  rm -rf "$build_dir"
  cmake -S "$repo_root" -B "$build_dir" \
    -DLTOR_ENABLE_LOCAL_CEF=ON \
    -DLTOR_CEF_ROOT="$cef_root" \
    -DLTOR_CEF_LINK_LIBCEF=ON \
    -DCMAKE_BUILD_TYPE=Release

  if [ "$(uname -s)" = "Darwin" ]; then
    cmake --build "$build_dir" --target ltor-cef-runtime ltor-cef-helper
  else
    cmake --build "$build_dir" --target ltor-cef-runtime
  fi

  runtime_binary="$(ltor_cef_runtime_binary_path "$build_dir")"
  if [ ! -x "$runtime_binary" ]; then
    echo "error: expected executable at $runtime_binary" >&2
    return 1
  fi

  echo "OK: built ltor-cef-runtime at $runtime_binary"
  return 0
}

ltor_stage_macos_cef_framework() {
  framework_src="$1"
  framework_dst="$2"
  cef_root="$3"

  if [ ! -f "$framework_src/Chromium Embedded Framework" ]; then
    echo "warning: Release CEF framework binary missing at $framework_src/Chromium Embedded Framework" >&2
    framework_src="$cef_root/Debug/Chromium Embedded Framework.framework"
    if [ ! -f "$framework_src/Chromium Embedded Framework" ]; then
      echo "error: CEF framework binary missing under Release/ and Debug/." >&2
      echo "  Re-download or re-extract the local CEF SDK (see docs/cef-local-build.md)." >&2
      return 1
    fi
    echo "warning: using Debug CEF framework for local unsigned staging only." >&2
  fi

  versions_a="$framework_dst/Versions/A"
  rm -rf "$framework_dst"
  mkdir -p "$versions_a"
  cp -R "$framework_src/." "$versions_a/"
  (
    cd "$framework_dst" || exit 1
    ln -sf "Versions/A/Chromium Embedded Framework" "Chromium Embedded Framework"
    ln -sf "Versions/A/Libraries" "Libraries"
    ln -sf "Versions/A/Resources" "Resources"
    mkdir -p Versions
    cd Versions || exit 1
    ln -sf "A" "Current"
  )

  if [ ! -f "$framework_dst/Chromium Embedded Framework" ]; then
    echo "error: staged CEF framework binary not found at $framework_dst/Chromium Embedded Framework" >&2
    return 1
  fi
  return 0
}

ltor_stage_macos_cef_helper_apps() {
  frameworks_dir="$1"
  helper_src="$2"
  main_exe="$3"

  ltor_cef_macos_create_helper_app() {
    _helper_name="$1"
    _bundle_suffix="$2"
    _helper_app_dir="$frameworks_dir/${_helper_name}.app"
    _helper_macos_dir="$_helper_app_dir/Contents/MacOS"
    mkdir -p "$_helper_macos_dir"
    cp "$helper_src" "$_helper_macos_dir/$_helper_name"
    chmod +x "$_helper_macos_dir/$_helper_name"
    ltor_cef_macos_write_helper_info_plist \
      "$_helper_app_dir/Contents/Info.plist" "$_helper_name" "$_bundle_suffix"
  }

  ltor_cef_macos_create_helper_app "${main_exe} Helper" ""
  ltor_cef_macos_create_helper_app "${main_exe} Helper (Alerts)" ".alerts"
  ltor_cef_macos_create_helper_app "${main_exe} Helper (GPU)" ".gpu"
  ltor_cef_macos_create_helper_app "${main_exe} Helper (Plugin)" ".plugin"
  ltor_cef_macos_create_helper_app "${main_exe} Helper (Renderer)" ".renderer"
}

# Stage linked CEF runtime, framework, helpers, and start page into an existing .app bundle.
ltor_stage_macos_cef_bundle_contents() {
  app_dir="$1"
  build_dir="$2"
  cef_root="$3"
  start_page_path="$4"

  main_exe="$(ltor_cef_macos_main_executable_name)"
  runtime_src="$(ltor_cef_runtime_binary_path "$build_dir")"
  helper_src="$(ltor_cef_helper_binary_path "$build_dir")"
  contents_dir="$app_dir/Contents"
  macos_dir="$contents_dir/MacOS"
  frameworks_dir="$contents_dir/Frameworks"
  resources_dir="$contents_dir/Resources"
  framework_src="$cef_root/Release/Chromium Embedded Framework.framework"
  framework_dst="$frameworks_dir/Chromium Embedded Framework.framework"

  if [ ! -x "$runtime_src" ]; then
    echo "error: main runtime binary missing at $runtime_src" >&2
    return 1
  fi
  if [ ! -x "$helper_src" ]; then
    echo "error: helper binary missing at $helper_src (build ltor-cef-helper)" >&2
    return 1
  fi
  if [ ! -d "$framework_src" ]; then
    echo "error: CEF framework missing at $framework_src" >&2
    return 1
  fi
  if [ ! -f "$start_page_path" ]; then
    echo "error: start page missing at $start_page_path" >&2
    return 1
  fi

  mkdir -p "$macos_dir" "$frameworks_dir" "$resources_dir"

  cp "$runtime_src" "$macos_dir/$main_exe"
  chmod +x "$macos_dir/$main_exe"

  if ! ltor_stage_macos_cef_framework "$framework_src" "$framework_dst" "$cef_root"; then
    return 1
  fi

  ltor_stage_macos_cef_helper_apps "$frameworks_dir" "$helper_src" "$main_exe"
  cp "$start_page_path" "$resources_dir/ltor-start-page.html"

  return 0
}

ltor_stage_macos_cef_dev_app() {
  build_dir="$1"
  cef_root="$2"
  start_page_path="$3"

  main_exe="$(ltor_cef_macos_main_executable_name)"
  app_dir="$(ltor_cef_macos_dev_app_dir "$build_dir")"
  contents_dir="$app_dir/Contents"
  macos_dir="$contents_dir/MacOS"
  frameworks_dir="$contents_dir/Frameworks"
  resources_dir="$contents_dir/Resources"
  framework_dst="$frameworks_dir/Chromium Embedded Framework.framework"

  rm -rf "$app_dir"
  if ! ltor_stage_macos_cef_bundle_contents "$app_dir" "$build_dir" "$cef_root" "$start_page_path"; then
    return 1
  fi

  ltor_cef_macos_write_main_info_plist "$contents_dir/Info.plist" "$main_exe"

  {
    echo "Staged local unsigned macOS CEF dev .app:"
    echo "  $app_dir"
    echo "  main executable: $macos_dir/$main_exe"
    echo "  framework: $framework_dst (Versions/A layout)"
    echo "  helper apps:"
    ltor_cef_macos_helper_app_names | while IFS= read -r helper_name; do
      [ -n "$helper_name" ] || continue
      echo "    $frameworks_dir/${helper_name}.app"
    done
    echo "  start page: $resources_dir/ltor-start-page.html"
  } >&2

  printf '%s\n' "$macos_dir/$main_exe"
}
