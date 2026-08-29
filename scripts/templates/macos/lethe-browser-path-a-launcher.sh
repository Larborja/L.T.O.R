#!/bin/sh
# Lethe Browser v0.1.1 Path A launcher — bundled CEF + bundled Tor binary.
# Used only in generated Path A release app bundles (not default repo runtime).

set -eu

LTOR_APP_RESOURCES="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
LTOR_APP_BUNDLE="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../.." && pwd)"
LTOR_APP_CONTENTS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/.." && pwd)"
LTOR_MACOS="$(CDPATH= cd -- "$LTOR_APP_RESOURCES/../MacOS" && pwd)"
LTOR_CEF_RUNTIME_NAME="ltor-cef-runtime"
LTOR_BUNDLED_TOR="$LTOR_APP_RESOURCES/tor/tor"
LTOR_BUNDLED_POLICY="$LTOR_APP_RESOURCES/ltor-default-policy.json"
LTOR_START_PAGE_HELPER="$LTOR_MACOS/ltor-prepare-cef-start-page"
LTOR_PACKAGED_TOR_PID=""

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

ltor_set_bundled_ephemeral_storage_env() {
  storage_root="${TMPDIR:-/tmp}/lethe-browser-v011-path-a/ephemeral"
  export LTOR_CEF_STORAGE_CWD="$storage_root"
  export LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH="$storage_root"
  export LTOR_CEF_EPHEMERAL_PROFILE_PATH="$storage_root/profile"
  export LTOR_CEF_EPHEMERAL_CACHE_PATH="$storage_root/cache"
  export LTOR_PACKAGED_PATH_A_LOG_DIR="$storage_root/logs"
  mkdir -p \
    "$LTOR_CEF_EPHEMERAL_PROFILE_PATH" \
    "$LTOR_CEF_EPHEMERAL_CACHE_PATH" \
    "$LTOR_PACKAGED_PATH_A_LOG_DIR"
}

ltor_set_packaged_path_a_runtime_gates() {
  export LTOR_PACKAGED_PATH_A=1
  export LTOR_RUN_TOR_RUNTIME_TESTS=1
  export LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1
  export LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1
  export LTOR_PRIVATE_ALPHA_LIVE_PROCESS_HANDLE_CAPTURE=1
  export LTOR_PRIVATE_ALPHA_LIVE_OUTPUT_CAPTURE=1
  export LTOR_PRIVATE_ALPHA_LIVE_BOOTSTRAP_READINESS=1
  export LTOR_PRIVATE_ALPHA_LIVE_SHUTDOWN_CLEANUP=1
  export LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1
  export LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1
  export LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1
  export LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1
  export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
  export LTOR_TOR_SOCKS_HOST=127.0.0.1
  export LTOR_TOR_SOCKS_PORT=9050
  unset LTOR_TOR_CONTROL_PORT
}

ltor_set_bundled_tor_env() {
  if [ -x "$LTOR_BUNDLED_TOR" ]; then
    export LTOR_TOR_BINARY="$LTOR_BUNDLED_TOR"
    echo "bundled_tor_included: true"
    echo "bundled_tor_path: $LTOR_BUNDLED_TOR"
    return 0
  fi
  echo "bundled_tor_included: false"
  echo "bundled_tor_path: unset"
  echo "note: install Tor separately or rebuild with LTOR_TOR_BINARY set at build time"
  return 1
}

ltor_write_packaged_tor_status_starting() {
  status_file="$LTOR_CEF_STORAGE_CWD/tor_status.json"
  export LTOR_TOR_STATUS_PATH="$status_file"
  export LTOR_TOR_READINESS_FROM_STATUS=1
  cat >"$status_file" <<EOF
{
  "tor_required": true,
  "tor_status": "starting",
  "bootstrap_percent": 0,
  "bootstrap_phase": "starting",
  "socks_host": "127.0.0.1",
  "socks_port": 9050,
  "error_message": "",
  "user_safe_message": "Tor is starting in the packaged Lethe Browser private-alpha build.",
  "can_browse": false,
  "readiness_state": "runtime_planned",
  "bridge_mode": "packaged_path_a_launcher"
}
EOF
  echo "tor_status_file: $status_file"
}

ltor_spawn_bundled_tor() {
  if [ ! -x "$LTOR_BUNDLED_TOR" ]; then
    echo "tor_spawn_skipped: bundled_tor_missing"
    return 1
  fi

  tor_data_dir="$LTOR_CEF_STORAGE_CWD/tor-data"
  tor_log="$LTOR_PACKAGED_PATH_A_LOG_DIR/tor.log"
  mkdir -p "$tor_data_dir"

  echo "tor_spawn_attempt: true"
  echo "tor_data_dir: $tor_data_dir"
  echo "tor_log: $tor_log"

  "$LTOR_BUNDLED_TOR" \
    --DataDirectory "$tor_data_dir" \
    --SocksPort "127.0.0.1:9050" \
    >>"$tor_log" 2>&1 &
  LTOR_PACKAGED_TOR_PID=$!
  export LTOR_TOR_DATA_DIR="$tor_data_dir"
  echo "tor_pid: $LTOR_PACKAGED_TOR_PID"
  ltor_write_packaged_tor_status_starting
  return 0
}

ltor_regenerate_start_page() {
  start_page="$(ltor_bundled_start_page_path)"
  launcher_log="$LTOR_PACKAGED_PATH_A_LOG_DIR/launcher.log"

  if [ ! -x "$LTOR_START_PAGE_HELPER" ]; then
    echo "start_page_regeneration: skipped (helper missing)"
    return 0
  fi
  if [ ! -f "$LTOR_BUNDLED_POLICY" ]; then
    echo "start_page_regeneration: skipped (policy missing)"
    return 0
  fi

  export LTOR_POLICY_PATH="$LTOR_BUNDLED_POLICY"
  if "$LTOR_START_PAGE_HELPER" "$start_page" >>"$launcher_log" 2>&1; then
    echo "start_page_regeneration: ok"
    echo "start_page_path: $start_page"
  else
    echo "start_page_regeneration: failed (using bundled static page)" >&2
  fi
}

ltor_cleanup_packaged_tor() {
  if [ -n "$LTOR_PACKAGED_TOR_PID" ]; then
    echo "tor_cleanup_attempted: true"
    kill "$LTOR_PACKAGED_TOR_PID" 2>/dev/null || true
    wait "$LTOR_PACKAGED_TOR_PID" 2>/dev/null || true
    echo "tor_cleanup_completed: true"
  fi
}

ltor_launch_bundled_cef() {
  runtime_path="$(ltor_bundled_runtime_path)"
  framework_path="$(ltor_bundled_framework_path)"
  start_page="$(ltor_bundled_start_page_path)"
  resources_path="$framework_path/Resources"

  echo "cef_launch_mode: bundled_standalone_path_a"
  echo "manual_cef_pre_launch_required: false"
  echo "manual_tor_pre_launch_required: false"
  echo "Runtime binary: $runtime_path"
  echo "Framework: $framework_path"
  echo "Start page: $start_page"
  echo ""

  ltor_set_bundled_ephemeral_storage_env
  ltor_set_packaged_path_a_runtime_gates
  ltor_set_bundled_tor_env || true
  ltor_spawn_bundled_tor || true
  ltor_regenerate_start_page

  export LTOR_CEF_MACOS_APP_BUNDLE=1
  export LTOR_CEF_MAIN_BUNDLE_PATH="$LTOR_APP_BUNDLE"
  export LTOR_CEF_FRAMEWORK_DIR_PATH="$framework_path"
  export LTOR_CEF_RESOURCES_PATH="$resources_path"
  export LTOR_CEF_START_PAGE_MODE=generated_static
  export LTOR_CEF_GENERATED_START_PAGE_PATH="$start_page"

  trap ltor_cleanup_packaged_tor EXIT INT TERM

  "$runtime_path"
  exit_code=$?
  ltor_cleanup_packaged_tor
  trap - EXIT INT TERM
  exit "$exit_code"
}

ltor_print_banner
echo "App bundle: $LTOR_APP_BUNDLE"
echo ""

runtime_path="$(ltor_bundled_runtime_path)"
framework_path="$(ltor_bundled_framework_path)"
start_page="$(ltor_bundled_start_page_path)"
helper_count="$(ltor_count_bundled_helpers)"

if [ ! -x "$runtime_path" ] \
  || { [ ! -f "$framework_path/Chromium Embedded Framework" ] \
    && [ ! -L "$framework_path/Chromium Embedded Framework" ]; } \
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
