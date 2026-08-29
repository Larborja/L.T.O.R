#!/bin/sh
# Lethe Browser v0.1.1 Path A launcher — bundled CEF + optional bundled Tor binary.
# Used only in generated Path A release app bundles (not default repo runtime).

set -eu

LTOR_APP_RESOURCES="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
LTOR_APP_BUNDLE="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../.." && pwd)"
LTOR_APP_CONTENTS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/.." && pwd)"
LTOR_MACOS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../MacOS" && pwd)"
LTOR_CEF_RUNTIME_NAME="ltor-cef-runtime"
LTOR_BUNDLED_TOR="$LTOR_APP_RESOURCES/tor/tor"

ltor_print_banner() {
  cat <<'EOF'
Lethe Browser v0.1.1 private alpha — unsigned/unnotarized macOS build
Experimental prototype — does not guarantee anonymity.
Not production ready. Not leak-proof. Not for high-risk browsing.
External browsing/leak tests not completed. Manual validation required.
EOF
}

ltor_bundled_runtime_path() {
  printf '%s/%s\n' "$LTOR_MACOS" "$LTOR_CEF_RUNTIME_NAME"
}

ltor_bundled_framework_path() {
  printf '%s/Contents/Frameworks/Chromium Embedded Framework.framework\n' "$LTOR_APP_BUNDLE"
}

ltor_bundled_start_page_path() {
  printf '%s/ltor-start-page.html\n' "$LTOR_APP_RESOURCES"
}

ltor_count_bundled_helpers() {
  count=0
  for helper_app in "$LTOR_APP_CONTENTS/Frameworks/${LTOR_CEF_RUNTIME_NAME} Helper"*.app; do
    if [ -d "$helper_app" ]; then
      count=$((count + 1))
    fi
  done
  printf '%s\n' "$count"
}

ltor_set_bundled_tor_env() {
  if [ -x "$LTOR_BUNDLED_TOR" ]; then
    export LTOR_TOR_BINARY="$LTOR_BUNDLED_TOR"
    echo "bundled_tor_included: true"
    echo "bundled_tor_path: $LTOR_BUNDLED_TOR"
  else
    echo "bundled_tor_included: false"
    echo "bundled_tor_path: unset"
    echo "note: install Tor separately or rebuild with LTOR_TOR_BINARY set at build time"
  fi
}

ltor_set_bundled_ephemeral_storage_env() {
  storage_root="${TMPDIR:-/tmp}/lethe-browser-v011-path-a/ephemeral"
  export LTOR_CEF_STORAGE_CWD="$storage_root"
  export LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH="$storage_root"
  export LTOR_CEF_EPHEMERAL_PROFILE_PATH="$storage_root/profile"
  export LTOR_CEF_EPHEMERAL_CACHE_PATH="$storage_root/cache"
  mkdir -p "$LTOR_CEF_EPHEMERAL_PROFILE_PATH" "$LTOR_CEF_EPHEMERAL_CACHE_PATH"
}

ltor_launch_bundled_cef() {
  runtime_path="$(ltor_bundled_runtime_path)"
  framework_path="$(ltor_bundled_framework_path)"
  start_page="$(ltor_bundled_start_page_path)"
  resources_path="$framework_path/Resources"

  echo "cef_launch_mode: bundled_standalone_path_a"
  echo "manual_cef_pre_launch_required: false"
  echo "Runtime binary: $runtime_path"
  echo "Framework: $framework_path"
  echo "Start page: $start_page"
  echo ""

  ltor_set_bundled_tor_env
  ltor_set_bundled_ephemeral_storage_env

  export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
  export LTOR_CEF_MACOS_APP_BUNDLE=1
  export LTOR_CEF_MAIN_BUNDLE_PATH="$LTOR_APP_BUNDLE"
  export LTOR_CEF_FRAMEWORK_DIR_PATH="$framework_path"
  export LTOR_CEF_RESOURCES_PATH="$resources_path"
  export LTOR_CEF_START_PAGE_MODE=generated_static
  export LTOR_CEF_GENERATED_START_PAGE_PATH="$start_page"

  exec "$runtime_path"
}

ltor_print_banner
echo "App bundle: $LTOR_APP_BUNDLE"
echo ""

runtime_path="$(ltor_bundled_runtime_path)"
framework_path="$(ltor_bundled_framework_path)"
start_page="$(ltor_bundled_start_page_path)"
helper_count="$(ltor_count_bundled_helpers)"

if [ ! -x "$runtime_path" ] \
  || [ ! -f "$framework_path/Chromium Embedded Framework" ] \
  && [ ! -L "$framework_path/Chromium Embedded Framework" ] \
  || [ "$helper_count" -lt 1 ] \
  || [ ! -f "$start_page" ]; then
  echo "error: bundled CEF runtime incomplete in Lethe Browser.app" >&2
  echo "  runtime: $runtime_path" >&2
  echo "  framework: $framework_path" >&2
  echo "  start_page: $start_page" >&2
  echo "  helper_count: $helper_count" >&2
  exit 1
fi

ltor_launch_bundled_cef
