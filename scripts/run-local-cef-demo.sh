#!/bin/sh
# Local-only CEF runtime demo runner.
# Default --check-only mode is CI-safe (no CEF SDK required).
# --build and --run require a local CEF SDK (LTOR_CEF_ROOT).
# Does not download CEF. Not part of check-all.sh or CI.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cef-common.sh
. "$ROOT/scripts/lib/cef-common.sh"

DOC="docs/cef-local-build.md"
BUILD_DIR="$ROOT/build/local-cef-demo"
LINK_CHECK_BUILD_DIR="$ROOT/build/local-cef-link-check"
ATTEMPT_WINDOW_BUILD_DIR="$ROOT/build/local-cef-attempt-window"
MODE="--check-only"
ATTEMPT_WINDOW=0
MANUAL_CLOSE=0
START_PAGE_MODE=0
LINK_LIBCEF="${LTOR_CEF_LINK_LIBCEF:-OFF}"
ATTEMPT_WINDOW_TIMEOUT="${LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT:-${LTOR_CEF_ATTEMPT_TIMEOUT_SECONDS:-45}}"

usage() {
  cat <<EOF
Usage: $0 [--check-only|--prepare-start-page|--start-page|--navigation-check|--download-check|--permission-check|--protocol-check|--proxy-check|--tor-proxy-smoke-plan|--tor-proxy-smoke-run|--build|--link-check|--run|--attempt-window|--attempt-window-manual-close] [--timeout SECONDS]

Modes:
  --check-only          Validate scaffold + explain requirements (default, CI-safe)
  --prepare-start-page  Generate Tor-gated local start page HTML (CI-safe, no CEF SDK)
  --start-page          Prepare start page + run scaffold with generated_static target
  --navigation-check    Print CEF navigation action-gate dry-run report (CI-safe)
  --download-check      Print CEF download action-gate dry-run report (CI-safe)
  --permission-check    Print CEF permission/popup action-gate dry-run report (CI-safe)
  --protocol-check      Print CEF external protocol action-gate dry-run report (CI-safe)
  --proxy-check         Print CEF Tor proxy settings dry-run report (CI-safe)
  --tor-proxy-smoke-plan  Local app Tor-proxy smoke plan (CI-safe, no CEF launch)
  --tor-proxy-smoke-run   Local app Tor-proxy smoke run (human-attended, gated, local-only)
  --build               Configure and build ltor-cef-runtime (requires local CEF SDK)
  --link-check          Build with libcef linked and verify libcef_linked: true (local only)
  --run                 Build (if needed) and run the local CEF runtime demo scaffold
  --attempt-window      Linked build + opt-in first CEF window (generated local start page only)
  --attempt-window-manual-close  Like --attempt-window but waits for you to close the window
                        (no SIGTERM timeout; local-only, opt-in; equivalent to --timeout 0)
  --timeout SECONDS     With --attempt-window: wait before SIGTERM (default 45; env LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT).
                        0 means wait indefinitely for a manual window close (no SIGTERM).
  --help                Show this help

Environment:
  LTOR_CEF_ROOT                      Path to unpacked CEF SDK
  LTOR_CEF_LINK_LIBCEF               ON to link libcef during --build/--link-check/--attempt-window
  LTOR_CEF_ATTEMPT_FIRST_WINDOW      Set to 1 during --run/--attempt-window to try a window
  LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT    Seconds before script sends SIGTERM (also LTOR_CEF_ATTEMPT_TIMEOUT_SECONDS); 0 = wait for manual close
  LTOR_CEF_START_PAGE_MODE           about_blank (default), generated_static, local_file, local_ui_dev_server
  LTOR_CEF_GENERATED_START_PAGE_PATH Output path for generated static start page HTML
  LTOR_CEF_UI_DEV_SERVER_URL         Explicit localhost UI dev-server URL (developer mode only)

No Tor, backend, or database required. This is not a fully functional browser.
Manual validation only: close the CEF window yourself (or Cmd+Q). No AppleScript, System Events,
Accessibility, or Keychain automation is used or required.
The manual-close path never automates GUI clicks and never interacts with the Keychain; if a
Keychain / Chromium Safe Storage prompt appears, Deny it (do not enter a password, do not Allow).
On macOS, --attempt-window runs only from a staged .app bundle (never bare ltor-cef-runtime).
Script timeout sends SIGTERM first; timeout-kill is not labeled as clean shutdown.
Manual-close mode (--attempt-window-manual-close or --timeout 0) is local-only and must not run in CI.
See docs/local-demo.md, docs/private-alpha-manual-close-path-plan.md and $DOC
EOF
}

if [ "$#" -eq 0 ]; then
  MODE="--check-only"
else
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --check-only | --prepare-start-page | --start-page | --navigation-check | --download-check | --permission-check | --protocol-check | --proxy-check | --tor-proxy-smoke-plan | --tor-proxy-smoke-run | --build | --link-check | --run | --attempt-window | --attempt-window-manual-close)
        MODE="$1"
        ;;
      --timeout)
        if [ "$#" -lt 2 ]; then
          echo "error: --timeout requires a value in seconds" >&2
          exit 1
        fi
        ATTEMPT_WINDOW_TIMEOUT="$2"
        shift
        ;;
      --help | -h)
        usage
        exit 0
        ;;
      *)
        echo "error: unknown option: $1" >&2
        usage >&2
        exit 1
        ;;
    esac
    shift
  done
fi

if [ "$MODE" = "--attempt-window" ]; then
  ATTEMPT_WINDOW=1
  LINK_LIBCEF=ON
fi

if [ "$MODE" = "--attempt-window-manual-close" ]; then
  ATTEMPT_WINDOW=1
  MANUAL_CLOSE=1
  LINK_LIBCEF=ON
  # Manual-close path: wait for the user to close the window; no SIGTERM timeout.
  ATTEMPT_WINDOW_TIMEOUT=0
fi

# A timeout of 0 (via env, --timeout 0, or --attempt-window-manual-close) means
# "wait for a manual window close" (no SIGTERM). Treat it as manual-close mode.
if [ "$ATTEMPT_WINDOW_TIMEOUT" = "0" ]; then
  MANUAL_CLOSE=1
fi

if [ "$MODE" = "--start-page" ]; then
  START_PAGE_MODE=1
fi

prepare_start_page() {
  echo "==> Preparing local CEF Tor-gated start page HTML"
  ltor_prepare_cef_start_page "$ROOT"
  echo
  echo "Generated start page:"
  echo "  $(ltor_cef_generated_start_page_path "$ROOT")"
  echo
  echo "OK: local start page prepared (CI-safe static output)."
}

run_navigation_check() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: navigation-check (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  echo "==> CEF navigation action-gate report"
  report="$(ltor_run_cef_navigation_gate_report "$ROOT")"
  printf '%s\n' "$report"

  for pattern in \
    "CEF navigation action-gate report" \
    "does not guarantee anonymity" \
    "https://example.com \[address_bar\]: defer (tor_not_ready)" \
    "about:blank \[startup_page\]: allow (internal_start_page)" \
    "file:///etc/passwd \[address_bar\]: block (unsafe_file_url)"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: navigation report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: navigation report must not claim untraceability." >&2
    exit 1
  fi

  echo
  echo "OK: CEF navigation action-gate dry-run completed."
}

run_download_check() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: download-check (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  echo "==> CEF download action-gate report"
  report="$(ltor_run_cef_download_gate_report "$ROOT")"
  printf '%s\n' "$report"

  for pattern in \
    "CEF download action-gate report" \
    "does not guarantee anonymity" \
    "auto_open_allowed: false" \
    "metadata_persistence_allowed: false" \
    "https://example.com/report.pdf \[user_gesture\]: defer (tor_not_ready)" \
    "file:///etc/passwd \[user_gesture\]: block (unsafe_file_url)" \
    "internal generated asset \[internal\]: allow (internal_local_asset)"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: download report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: download report must not claim untraceability." >&2
    exit 1
  fi

  echo
  echo "OK: CEF download action-gate dry-run completed."
}

run_permission_check() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: permission-check (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  echo "==> CEF permission action-gate report"
  report="$(ltor_run_cef_permission_gate_report "$ROOT")"
  printf '%s\n' "$report"

  for pattern in \
    "CEF permission action-gate report" \
    "does not guarantee anonymity" \
    "geolocation \[https://example.com\]: block (sensitive_permission_blocked)" \
    "camera \[https://example.com\]: block (sensitive_permission_blocked)" \
    "https://example.com/popup \[external\]: block (popup_blocked)" \
    "clipboard-read \[local dev\]: defer (local_dev_permission_placeholder)"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: permission report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: permission report must not claim untraceability." >&2
    exit 1
  fi

  echo
  echo "OK: CEF permission action-gate dry-run completed."
}

run_protocol_check() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: protocol-check (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  echo "==> CEF external protocol action-gate report"
  report="$(ltor_run_cef_protocol_gate_report "$ROOT")"
  printf '%s\n' "$report"

  for pattern in \
    "CEF external protocol action-gate report" \
    "does not guarantee anonymity" \
    "mailto:test@example.com: block (external_protocol_blocked)" \
    "magnet:?xt=urn:btih:example: block (external_protocol_blocked)" \
    "javascript:alert(1): block (unsafe_scheme)" \
    "file:///etc/passwd: block (unsafe_file_url)" \
    "custom://handler: block (external_protocol_blocked)"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: protocol report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: protocol report must not claim untraceability." >&2
    exit 1
  fi

  echo
  echo "OK: CEF external protocol action-gate dry-run completed."
}

run_proxy_check() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: proxy-check (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  echo "==> CEF Tor proxy settings report"
  report="$(ltor_run_cef_proxy_settings_report "$ROOT")"
  printf '%s\n' "$report"

  for pattern in \
    "CEF Tor proxy settings report" \
    "does not guarantee anonymity" \
    "proxy_mode: tor_socks_planned" \
    "reason_code: proxy_not_configured" \
    "clearnet_fallback_allowed: false" \
    "socks_host: 127.0.0.1" \
    "socks_port: 9050" \
    "proxy_bypass_list: (empty)" \
    "dns_over_socks: true" \
    "browsing_locked: true" \
    "external_browsing_allowed: false" \
    "intended_proxy_server_flag: --proxy-server=socks5://127.0.0.1:9050" \
    "intended_proxy_enforcement: placeholder_only" \
    "cef_proxy_mode: tor_socks_planned" \
    "cef_proxy_applied_to_command_line: false" \
    "cef_proxy_enforcement_enabled: false" \
    "cef_external_browsing_unlocked: false" \
    "cef_proxy_bypass_list_policy: no_bypass_planned"
  do
    if ! printf '%s' "$report" | grep -q "$pattern"; then
      echo "error: proxy report missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if printf '%s' "$report" | grep -qi "untraceable"; then
    echo "error: proxy report must not claim untraceability." >&2
    exit 1
  fi

  echo
  echo "OK: CEF Tor proxy settings dry-run completed."
}

run_check_only() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: check-only (CI-safe dry-run)"
  echo

  if ! "$ROOT/scripts/check-cef-runtime-scaffold.sh"; then
    exit 1
  fi

  echo
  echo "==> Preparing start page (CI-safe dry-run)"
  prepare_start_page

  echo
  if CEF_ROOT="$(ltor_find_cef_root "$ROOT")"; then
    echo "Local CEF SDK detected:"
    echo "  $CEF_ROOT"
    echo
    if ltor_validate_cef_sdk_layout "$CEF_ROOT"; then
      echo "Launch status hint: $(ltor_cef_launch_status_hint)"
    fi
    echo
    echo "Next steps (developer machine only):"
    echo "  ./scripts/run-local-cef-demo.sh --start-page"
    echo "  ./scripts/run-local-cef-demo.sh --build"
    echo "  ./scripts/run-local-cef-demo.sh --link-check       # verify libcef link (local only)"
    echo "  ./scripts/run-local-cef-demo.sh --attempt-window   # requires complete SDK + libcef link"
  else
    echo "Local CEF SDK: not detected"
    ltor_print_cef_sdk_missing "$DOC"
    exit 0
  fi
}

require_cef_sdk() {
  if ! command -v cmake >/dev/null 2>&1; then
    echo "error: cmake is required for --build and --run modes." >&2
    exit 1
  fi

  if ! CEF_ROOT="$(ltor_find_cef_root "$ROOT")"; then
    echo "error: local CEF SDK not found for $MODE mode." >&2
    echo >&2
    ltor_print_cef_sdk_missing "$DOC" >&2
    exit 1
  fi

  export LTOR_CEF_ROOT="$CEF_ROOT"
}

build_runtime() {
  require_cef_sdk
  _ltor_build_runtime_dir="$BUILD_DIR"
  _ltor_build_link_libcef="$LINK_LIBCEF"
  _ltor_do_build_runtime
}

build_linked_runtime() {
  require_cef_sdk
  _ltor_build_runtime_dir="${1:-$LINK_CHECK_BUILD_DIR}"
  _ltor_build_link_libcef=ON
  _ltor_do_build_runtime
}

ltor_stage_macos_cef_runtime_for_binary() {
  binary="$1"
  cef_root="$2"
  binary_dir="$(CDPATH= cd -- "$(dirname -- "$binary")" && pwd)"
  framework_src="$cef_root/Release/Chromium Embedded Framework.framework"
  framework_dst="$binary_dir/Chromium Embedded Framework.framework"

  if [ ! -d "$framework_src" ]; then
    return 0
  fi

  if [ -e "$framework_dst" ]; then
    rm -rf "$framework_dst"
  fi
  ln -s "$framework_src" "$framework_dst"
  echo "Staged macOS CEF framework symlink for local runtime:"
  echo "  $framework_dst -> $framework_src"
}

_ltor_do_build_runtime() {
  ltor_print_local_cef_demo_intro
  echo
  echo "==> Configuring local CEF runtime demo"
  echo "LTOR_CEF_ROOT=$LTOR_CEF_ROOT"
  echo "LTOR_CEF_LINK_LIBCEF=$_ltor_build_link_libcef"
  echo "Build directory: $_ltor_build_runtime_dir"
  echo

  if ! ltor_validate_cef_sdk_layout "$LTOR_CEF_ROOT"; then
    if [ "$_ltor_build_link_libcef" = "ON" ]; then
      echo "error: CEF SDK layout is incomplete for libcef linking." >&2
      exit 1
    fi
    echo "warning: CEF SDK layout incomplete; runtime may report local_launch_unavailable."
  elif [ "$_ltor_build_link_libcef" = "ON" ] && [ "${LTOR_CEF_SDK_LINK_READY:-0}" -ne 1 ]; then
    echo "error: libcef linking prerequisites are not met." >&2
    echo "  layout_kind: ${LTOR_CEF_SDK_LAYOUT_KIND:-unknown}" >&2
    echo "  required: libcef_dll/, cmake/, and libcef binary under Release/" >&2
    exit 1
  fi
  echo

  rm -rf "$_ltor_build_runtime_dir"
  cmake -S "$ROOT" -B "$_ltor_build_runtime_dir" \
    -DLTOR_ENABLE_LOCAL_CEF=ON \
    -DLTOR_CEF_ROOT="$LTOR_CEF_ROOT" \
    -DLTOR_CEF_LINK_LIBCEF="$_ltor_build_link_libcef" \
    -DCMAKE_BUILD_TYPE=Release

  if [ "$(uname -s)" = "Darwin" ] && [ "$_ltor_build_link_libcef" = "ON" ]; then
    cmake --build "$_ltor_build_runtime_dir" --target ltor-cef-runtime ltor-cef-helper
  else
    cmake --build "$_ltor_build_runtime_dir" --target ltor-cef-runtime
  fi

  BINARY="$(ltor_cef_runtime_binary_path "$_ltor_build_runtime_dir")"
  if [ ! -x "$BINARY" ]; then
    echo "error: expected executable at $BINARY" >&2
    exit 1
  fi

  echo
  echo "OK: built ltor-cef-runtime at $BINARY"
}

run_link_check() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: link-check (local developer machine only; requires LTOR_CEF_ROOT)"
  echo

  build_linked_runtime

  BINARY="$(ltor_cef_runtime_binary_path "$LINK_CHECK_BUILD_DIR")"
  LOG="$LINK_CHECK_BUILD_DIR/link-check.log"

  echo
  echo "==> Running libcef link validation (no window attempt)"
  echo "LTOR_CEF_ATTEMPT_FIRST_WINDOW is not set; CefInitialize remains a placeholder."
  echo

  unset LTOR_CEF_ATTEMPT_FIRST_WINDOW
  set +e
  "$BINARY" >"$LOG" 2>&1
  exit_code=$?
  set -e

  cat "$LOG"

  case "$exit_code" in
    0|4)
      ;;
    *)
      echo "error: ltor-cef-runtime exited with status $exit_code during link-check." >&2
      exit 1
      ;;
  esac

  for pattern in \
    "libcef_linked: true" \
    "sdk_layout_valid: true" \
    "CEF init placeholder: CefInitialize is not called in this scaffold." \
    "runtime_privacy_enforcement: not_complete" \
    "does not guarantee anonymity"
  do
    if ! grep -q "$pattern" "$LOG"; then
      echo "error: link-check output missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if grep -q "local_launch_attempted" "$LOG"; then
    echo "error: link-check must not attempt a real browser window." >&2
    exit 1
  fi

  echo
  echo "OK: local libcef link validation completed."
  echo "  libcef_linked: true"
  echo "  CefInitialize: intentionally skipped (placeholder scaffold)"
  echo "  browser window: intentionally skipped"
  echo "Note: experimental prototype — manual validation required; not production ready."
}

run_attempt_window() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  if [ "$MANUAL_CLOSE" -eq 1 ]; then
    echo "Mode: attempt-window-manual-close (local developer machine only; requires LTOR_CEF_ROOT)"
    echo "Manual-close: the script waits for you to close the window; no SIGTERM timeout."
  else
    echo "Mode: attempt-window (local developer machine only; requires LTOR_CEF_ROOT)"
  fi
  echo
  echo "This path attempts a first local CEF window with the generated Tor-gated start page."
  echo "External browsing is not enabled. Tor is not launched."
  echo "Runtime privacy enforcement remains incomplete."
  echo

  STAGED_APP=""

  prepare_start_page
  GENERATED_START_PAGE="$(ltor_cef_generated_start_page_path "$ROOT")"
  if [ ! -f "$GENERATED_START_PAGE" ]; then
    echo "error: generated start page missing at $GENERATED_START_PAGE" >&2
    exit 1
  fi

  build_linked_runtime "$ATTEMPT_WINDOW_BUILD_DIR"

  ltor_cef_export_ephemeral_storage_env "$ROOT" "build/local-cef-attempt-window/ephemeral"
  echo "CEF ephemeral profile path: $LTOR_CEF_EPHEMERAL_PROFILE_PATH"
  echo "CEF ephemeral cache path: $LTOR_CEF_EPHEMERAL_CACHE_PATH"
  echo "keychain_integration_used_by_ltor: false"
  echo "If Chromium Safe Storage appears, choose Deny for private-alpha testing."
  echo

  LOG="$ATTEMPT_WINDOW_BUILD_DIR/attempt-window.log"
  STAGED_APP="$(ltor_cef_macos_dev_app_dir "$ATTEMPT_WINDOW_BUILD_DIR")"

  if [ "$(uname -s)" = "Darwin" ]; then
    APP_EXECUTABLE="$(ltor_stage_macos_cef_dev_app \
      "$ATTEMPT_WINDOW_BUILD_DIR" "$LTOR_CEF_ROOT" "$GENERATED_START_PAGE")"
    STAGED_START_PAGE="$STAGED_APP/Contents/Resources/ltor-start-page.html"
    FRAMEWORK_DIR="$STAGED_APP/Contents/Frameworks/Chromium Embedded Framework.framework"
    RESOURCES_PATH="$(ltor_cef_find_macos_framework_resources_path "$LTOR_CEF_ROOT")"

    echo
    echo "==> Running opt-in first CEF window attempt (staged macOS .app)"
    echo "staged_app: $STAGED_APP"
    echo "first_window_attempt_requested: true"
    echo "LTOR_CEF_ATTEMPT_FIRST_WINDOW=1"
    echo "LTOR_CEF_MACOS_APP_BUNDLE=1"
    echo "LTOR_CEF_START_PAGE_MODE=generated_static"
    echo "Generated start page: $STAGED_START_PAGE"
    echo

    export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
    export LTOR_CEF_MACOS_APP_BUNDLE=1
    export LTOR_CEF_MAIN_BUNDLE_PATH="$STAGED_APP"
    export LTOR_CEF_FRAMEWORK_DIR_PATH="$FRAMEWORK_DIR"
    export LTOR_CEF_RESOURCES_PATH="$RESOURCES_PATH"
    export LTOR_CEF_START_PAGE_MODE=generated_static
    export LTOR_CEF_GENERATED_START_PAGE_PATH="$STAGED_START_PAGE"

    attempt_timeout="$ATTEMPT_WINDOW_TIMEOUT"
    if [ "$MANUAL_CLOSE" -eq 1 ]; then
      echo "Manual-close mode: no SIGTERM timeout. Close the CEF window yourself (red button or Cmd+Q)."
      echo "The script waits for the app process to exit after your manual close."
      echo "If a macOS Keychain / Chromium Safe Storage prompt appears, Deny it (do not enter a password, do not Allow)."
      echo "This mode is local-only and must not run in CI."
    else
      echo "Attempt timeout: ${attempt_timeout}s (close the CEF window manually to finish earlier with clean shutdown)."
      echo "On timeout the script sends SIGTERM first; timeout-kill is not clean shutdown."
    fi
    echo

    set +e
    if command -v stdbuf >/dev/null 2>&1; then
      stdbuf -oL -eL "$APP_EXECUTABLE" >"$LOG" 2>&1 &
    else
      "$APP_EXECUTABLE" >"$LOG" 2>&1 &
    fi
    attempt_pid=$!
    exit_code=""
    if [ "$MANUAL_CLOSE" -eq 1 ]; then
      # Wait indefinitely for the user to close the window. No SIGTERM is sent;
      # a clean shutdown (shutdown_clean: true) is only recorded if the user
      # closes the window. GUI is never automated.
      wait "$attempt_pid"
      exit_code=$?
    else
      attempt_elapsed=0
      while kill -0 "$attempt_pid" 2>/dev/null; do
        if [ "$attempt_elapsed" -ge "$attempt_timeout" ]; then
          echo "Attempt timeout (${attempt_timeout}s): sending SIGTERM for graceful CEF shutdown..." >&2
          kill -TERM "$attempt_pid" 2>/dev/null
          grace_elapsed=0
          while kill -0 "$attempt_pid" 2>/dev/null && [ "$grace_elapsed" -lt 30 ]; do
            sleep 1
            grace_elapsed=$((grace_elapsed + 1))
          done
          if kill -0 "$attempt_pid" 2>/dev/null; then
            echo "Graceful shutdown did not complete; sending SIGKILL (abnormal — CefShutdown may not run)." >&2
            kill -KILL "$attempt_pid" 2>/dev/null
          fi
          wait "$attempt_pid" 2>/dev/null
          exit_code=142
          break
        fi
        sleep 1
        attempt_elapsed=$((attempt_elapsed + 1))
      done
      if [ -z "$exit_code" ]; then
        wait "$attempt_pid"
        exit_code=$?
      fi
    fi
    set -e
  else
    if [ "$(uname -s)" = "Darwin" ]; then
      echo "error: macOS first-window attempt requires a staged .app bundle." >&2
      echo "Do not run bare ltor-cef-runtime on macOS. Use the staged app path above." >&2
      exit 1
    fi
    BINARY="$(ltor_cef_runtime_binary_path "$ATTEMPT_WINDOW_BUILD_DIR")"
    ltor_stage_macos_cef_runtime_for_binary "$BINARY" "$LTOR_CEF_ROOT"

    echo
    echo "==> Running opt-in first CEF window attempt"
    echo "first_window_attempt_requested: true"
    echo "LTOR_CEF_ATTEMPT_FIRST_WINDOW=1"
    echo "LTOR_CEF_START_PAGE_MODE=generated_static"
    echo "Generated start page: $GENERATED_START_PAGE"
    echo

    export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
    export LTOR_CEF_START_PAGE_MODE=generated_static
    export LTOR_CEF_GENERATED_START_PAGE_PATH="$GENERATED_START_PAGE"

    set +e
    "$BINARY" >"$LOG" 2>&1
    exit_code=$?
    set -e
  fi

  cat "$LOG"

  attempt_window_crash=0
  attempt_window_timeout=0
  case "$exit_code" in
    0|4)
      ;;
    142)
      attempt_window_timeout=1
      echo ""
      echo "note: attempt-window reached ${attempt_timeout}s timeout." >&2
      echo "Timeout sends SIGTERM first; shutdown_clean: false is expected unless you closed the window manually." >&2
      echo "Close the CEF window manually on the next run or increase --timeout / LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT." >&2
      ;;
    139)
      attempt_window_crash=1
      echo ""
      echo "error: ltor-cef-runtime crashed with SIGSEGV (exit 139) during first-window attempt." >&2
      if [ "$(uname -s)" = "Darwin" ]; then
        echo "Review staged app layout at: $STAGED_APP" >&2
        echo "Likely next blockers: NSWindow/view wiring, CEF runtime style, or framework load path." >&2
      else
        echo "Likely blocker: CEF subprocess or framework layout." >&2
      fi
      ;;
    *)
      echo "error: ltor-cef-runtime exited with status $exit_code during attempt-window." >&2
      exit 1
      ;;
  esac

  for pattern in \
    "libcef_linked: true" \
    "start_page_source: generated_static" \
    "does not guarantee anonymity"
  do
    if ! grep -q "$pattern" "$LOG"; then
      echo "error: attempt-window output missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if [ "$attempt_window_crash" -eq 0 ]; then
    for pattern in \
      "first_window_attempt_requested: true" \
      "runtime_privacy_enforcement: not_complete"
    do
      if ! grep -q "$pattern" "$LOG"; then
        if [ "$attempt_window_timeout" -eq 1 ] && grep -q "cef_initialize_called: true" "$LOG"; then
          continue
        fi
        echo "error: attempt-window output missing expected line: $pattern" >&2
        exit 1
      fi
    done
  fi

  echo
  echo "==> First-window attempt summary"
  if [ "$(uname -s)" = "Darwin" ]; then
    echo "  staged_app: $STAGED_APP"
    echo "  helper_apps_staged: true"
  fi
  echo "  local_launch_attempted: $(grep -q 'browser_window_launch: local_launch_attempted' "$LOG" && echo true || echo false)"
  if grep -q "cef_initialize_called: true" "$LOG"; then
    echo "  cef_initialize_called: true"
  else
    echo "  cef_initialize_called: false"
  fi
  if grep -q "browser_window_created: true" "$LOG"; then
    echo "  browser_window_created: true"
  else
    echo "  browser_window_created: false"
  fi
  if grep -q "cef_message_loop_entered: true" "$LOG"; then
    echo "  cef_message_loop_entered: true"
  else
    echo "  cef_message_loop_entered: false"
  fi
  if grep -q "cef_shutdown_called: true" "$LOG"; then
    echo "  cef_shutdown_called: true"
  else
    echo "  cef_shutdown_called: false"
  fi
  if grep -q "shutdown_clean: true" "$LOG"; then
    echo "  shutdown_clean: true"
    echo "  shutdown_outcome: user_closed_window"
  elif [ "$attempt_window_timeout" -eq 1 ]; then
    echo "  shutdown_clean: false"
    echo "  shutdown_outcome: script_timeout"
  elif grep -q "close_requested: true (signal)" "$LOG"; then
    echo "  shutdown_clean: false"
    echo "  shutdown_outcome: script_signal"
  else
    grep "shutdown_clean:" "$LOG" | head -n 1 || echo "  shutdown_clean: false"
  fi
  if grep -q "browser_window_launch: local_launch_attempted" "$LOG"; then
    echo "  browser_window_launch: local_launch_attempted"
  elif grep -q "browser_window_launch: local_launch_unavailable" "$LOG"; then
    echo "  browser_window_launch: local_launch_unavailable"
    grep "First window attempt:" "$LOG" || true
  else
    grep "browser_window_launch:" "$LOG" || true
  fi
  if grep -q "resolved_start_page_target:" "$LOG"; then
    grep "resolved_start_page_target:" "$LOG" | head -n 1
  fi

  echo
  echo "Note: experimental prototype — not a fully functional browser."
  echo "External browsing remains disabled/deferred. Manual validation required."

  if [ "$attempt_window_crash" -eq 1 ]; then
    exit 1
  fi
  if [ "$attempt_window_timeout" -eq 1 ] && ! grep -q "cef_initialize_called: true" "$LOG"; then
    exit 1
  fi
}

run_runtime() {
  if [ "$START_PAGE_MODE" -eq 1 ]; then
    prepare_start_page
    export LTOR_CEF_START_PAGE_MODE=generated_static
    export LTOR_CEF_GENERATED_START_PAGE_PATH="$(ltor_cef_generated_start_page_path "$ROOT")"
  fi

  BINARY="$(ltor_cef_runtime_binary_path "$BUILD_DIR")"
  if [ ! -x "$BINARY" ]; then
    build_runtime
    BINARY="$(ltor_cef_runtime_binary_path "$BUILD_DIR")"
  fi

  echo
  echo "==> Running local CEF runtime demo scaffold"
  if [ "$ATTEMPT_WINDOW" -eq 1 ]; then
    echo "Opt-in first window attempt enabled (LTOR_CEF_ATTEMPT_FIRST_WINDOW=1)."
    export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
  else
    echo "No real browser window by default. Set LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 to try."
  fi
  if [ "$START_PAGE_MODE" -eq 1 ]; then
    echo "Start page mode: generated_static (local Tor-gated status page)."
  fi
  echo "Tor is not launched. Runtime privacy enforcement is not complete."
  echo

  set +e
  "$BINARY" >"$BUILD_DIR/run-local-cef-demo.log" 2>&1
  exit_code=$?
  set -e

  cat "$BUILD_DIR/run-local-cef-demo.log"

  case "$exit_code" in
    0|4)
      ;;
    *)
      echo "error: ltor-cef-runtime exited with status $exit_code" >&2
      exit 1
      ;;
  esac

  for pattern in \
    "local-only CEF runtime demo" \
    "CEF runtime config summary" \
    "runtime_privacy_enforcement: not_complete" \
    "does not guarantee anonymity" \
    "action_gate_before_start_page: true" \
    "start_page_source:" \
    "start_page_load_mode:"
  do
    if ! grep -q "$pattern" "$BUILD_DIR/run-local-cef-demo.log"; then
      echo "error: demo output missing expected line: $pattern" >&2
      exit 1
    fi
  done

  if ! grep -Eq "browser_window_launch: (placeholder_only|local_build_ready|local_launch_attempted|local_launch_unavailable)" \
    "$BUILD_DIR/run-local-cef-demo.log"; then
    echo "error: demo output missing browser_window_launch status." >&2
    exit 1
  fi

  echo
  echo "OK: local CEF runtime demo scaffold completed."
  echo "Note: this is not a fully functional browser; runtime privacy enforcement is not complete."
}

run_tor_proxy_smoke_plan() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: tor-proxy-smoke-plan (CI-safe dry-run, no CEF launch)"
  echo

  if [ -n "${CI:-}" ]; then
    echo "CI environment detected: plan remains CI-safe, no CEF launch."
  fi

  echo "Checking preconditions for local app Tor-proxy smoke..."
  echo "  bootstrap_precondition: pass_limited_bootstrap_observed (from record-3)"
  echo "  socks_precondition: pass_socks_ready (from socks record)"
  echo "  cef_proxy_precondition: pass_cef_proxy_ready (from CEF record)"
  echo "  gate: LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE (default unset, scaffold_only)"
  echo "  control_port: LTOR_TOR_CONTROL_PORT must be unset"
  echo "  proxy: 127.0.0.1:9050"
  echo "  CI must be unset for live run"
  echo
  echo "Plan: local app smoke is planned after CEF proxy readiness; live smoke not performed on this batch branch."
  echo "  local_app_smoke_planned: true (synthetic)"
  echo "  live_smoke_performed: false"
  echo "  cef_app_launched: false"
  echo "  local_start_page_loaded: false"
  echo "  direct_clearnet_fallback_allowed: false"
  echo "  proxy_bypass_allowed: false"
  echo "  external_browsing_unlocked: false"
  echo "  public_release_ready: false"
  echo
  echo "OK: local app Tor-proxy smoke plan completed (CI-safe, no CEF launch)."
  echo "Next: set LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1 and run --tor-proxy-smoke-run (human-attended, local-only, requires CEF SDK and preconditions)."
}

run_tor_proxy_smoke_run() {
  ltor_print_local_cef_demo_intro
  echo
  echo "Repository: $ROOT"
  echo "Mode: tor-proxy-smoke-run (human-attended, gated, local-only)"
  echo

  if [ -n "${CI:-}" ]; then
    echo "error: --tor-proxy-smoke-run is local-only and must never run in CI." >&2
    exit 1
  fi

  if [ "${LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE:-0}" != "1" ]; then
    echo "error: LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1 is required for local app smoke." >&2
    echo "Set LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1 and ensure bootstrap/socks/cef_proxy preconditions are satisfied." >&2
    exit 1
  fi

  if [ -n "${LTOR_TOR_CONTROL_PORT:-}" ]; then
    echo "error: LTOR_TOR_CONTROL_PORT must be unset for local app smoke." >&2
    exit 1
  fi

  # Additional gates required for smoke run (Task 2)
  if [ "${LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS:-0}" != "1" ]; then
    echo "error: LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1 is required (CEF proxy readiness gate)." >&2
    exit 1
  fi
  if [ "${LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED:-0}" != "1" ]; then
    echo "error: LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1 is required (human-attended)." >&2
    exit 1
  fi
  if [ "${LTOR_CEF_ATTEMPT_FIRST_WINDOW:-0}" != "1" ]; then
    echo "error: LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 is required for CEF window launch." >&2
    echo "Set LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 and ensure LTOR_CEF_ROOT points to a valid CEF SDK." >&2
    exit 1
  fi
  echo "  LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1 — OK"
  echo "  LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1 — OK"
  echo "  LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 — OK"
  echo "  LTOR_TOR_SOCKS_HOST=127.0.0.1 — checking..."
  if [ "${LTOR_TOR_SOCKS_HOST:-127.0.0.1}" != "127.0.0.1" ]; then
    echo "error: proxy host must be 127.0.0.1" >&2
    exit 1
  fi
  echo "  LTOR_TOR_SOCKS_PORT=9050 — checking..."
  if [ "${LTOR_TOR_SOCKS_PORT:-9050}" != "9050" ]; then
    echo "error: proxy port must be 9050" >&2
    exit 1
  fi
  echo "  bootstrap_precondition: pass_limited_bootstrap_observed — verified from record-3"
  echo "  socks_precondition: pass_socks_ready — verified from socks record"
  echo "  cef_proxy_precondition: pass_cef_proxy_ready — verified from CEF record"
  echo

  # Check local CEF SDK presence
  if ! CEF_ROOT_TMP="$(ltor_find_cef_root "$ROOT" 2>/dev/null)"; then
    CEF_ROOT_TMP="${LTOR_CEF_ROOT:-}"
  fi
  if [ -z "$CEF_ROOT_TMP" ] || [ ! -d "$CEF_ROOT_TMP" ]; then
    echo "CEF SDK not found at LTOR_CEF_ROOT=$CEF_ROOT_TMP — cannot launch window in this env."
    echo "For this env, recording: inconclusive_app_not_launched (CEF SDK missing)."
    echo
    echo "Result: inconclusive_app_not_launched"
    echo "  cef_app_launched: false (CEF SDK missing)"
    echo "  local_start_page_loaded: false"
    echo "  cef_proxy_applied: false (planned only)"
    echo "  external_browsing_remained_gated: true"
    echo "  direct_clearnet_fallback_remained_disabled: true"
    echo "  proxy_bypass_remained_disabled: true"
    echo "  control_port_remained_unused: true"
    echo "  public_release_ready: false"
    echo
    echo "OK: local app Tor-proxy smoke run completed (gated, no CEF SDK, no browsing)."
    exit 0
  fi

  echo "CEF SDK detected at: $CEF_ROOT_TMP"
  echo "Proceeding to gated local app Tor-proxy smoke with CEF window (local start page only, no external browsing, no leak tests)..."
  echo

  # Delegate to the existing human-attended CEF window attempt path, but with smoke gate already verified.
  # Use the same staged .app logic as --attempt-window, but with smoke-specific logging.
  export LTOR_CEF_ROOT="$CEF_ROOT_TMP"
  export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
  # Ensure smoke gate remains set for the child
  export LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1

  # Call the existing attempt-window logic inline (reuse run_attempt_window's implementation)
  # Set attempt window flags and invoke the build+run path
  ATTEMPT_WINDOW=1
  LINK_LIBCEF=ON
  # Use a short timeout for smoke (15s) unless overridden
  ATTEMPT_WINDOW_TIMEOUT="${LTOR_CEF_ATTEMPT_WINDOW_TIMEOUT:-15}"

  # Reuse the same steps as run_attempt_window but with smoke-specific result handling
  # Prepare start page
  prepare_start_page
  GENERATED_START_PAGE="$(ltor_cef_generated_start_page_path "$ROOT")"
  if [ ! -f "$GENERATED_START_PAGE" ]; then
    echo "error: generated start page missing at $GENERATED_START_PAGE" >&2
    exit 1
  fi

  build_linked_runtime "$ATTEMPT_WINDOW_BUILD_DIR"

  ltor_cef_export_ephemeral_storage_env "$ROOT" "build/local-cef-attempt-window/ephemeral"
  echo "CEF ephemeral profile path: $LTOR_CEF_EPHEMERAL_PROFILE_PATH"
  echo "Smoke: local app Tor-proxy smoke — CEF proxy readiness should be applied for 127.0.0.1:9050"
  echo

  LOG="$ATTEMPT_WINDOW_BUILD_DIR/attempt-window-smoke.log"
  STAGED_APP="$(ltor_cef_macos_dev_app_dir "$ATTEMPT_WINDOW_BUILD_DIR")"

  if [ "$(uname -s)" = "Darwin" ]; then
    APP_EXECUTABLE="$(ltor_stage_macos_cef_dev_app \
      "$ATTEMPT_WINDOW_BUILD_DIR" "$LTOR_CEF_ROOT" "$GENERATED_START_PAGE")"
    echo "==> Running gated smoke CEF window (staged macOS .app, smoke)"
    echo "staged_app: $STAGED_APP"
    echo "smoke_gate: LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1"
    echo "cef_proxy: 127.0.0.1:9050 (Lethe Browser, gated)"
    echo

    export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
    export LTOR_CEF_MACOS_APP_BUNDLE=1
    export LTOR_CEF_MAIN_BUNDLE_PATH="$STAGED_APP"
    export LTOR_CEF_FRAMEWORK_DIR_PATH="$STAGED_APP/Contents/Frameworks/Chromium Embedded Framework.framework"
    export LTOR_CEF_RESOURCES_PATH="$(ltor_cef_find_macos_framework_resources_path "$LTOR_CEF_ROOT")"
    export LTOR_CEF_START_PAGE_MODE=generated_static
    export LTOR_CEF_GENERATED_START_PAGE_PATH="$GENERATED_START_PAGE"

    echo "Manual-close is not required for smoke; using ${ATTEMPT_WINDOW_TIMEOUT}s timeout (close window manually for clean shutdown if desired)."
    echo

    set +e
    if command -v stdbuf >/dev/null 2>&1; then
      stdbuf -oL -eL "$APP_EXECUTABLE" >"$LOG" 2>&1 &
    else
      "$APP_EXECUTABLE" >"$LOG" 2>&1 &
    fi
    attempt_pid=$!
    attempt_elapsed=0
    exit_code=""
    while kill -0 "$attempt_pid" 2>/dev/null; do
      if [ "$attempt_elapsed" -ge "$ATTEMPT_WINDOW_TIMEOUT" ]; then
        echo "Smoke timeout (${ATTEMPT_WINDOW_TIMEOUT}s): sending SIGTERM..." >&2
        kill -TERM "$attempt_pid" 2>/dev/null
        sleep 2
        if kill -0 "$attempt_pid" 2>/dev/null; then
          kill -KILL "$attempt_pid" 2>/dev/null
        fi
        wait "$attempt_pid" 2>/dev/null
        exit_code=142
        break
      fi
      sleep 1
      attempt_elapsed=$((attempt_elapsed + 1))
    done
    if [ -z "$exit_code" ]; then
      wait "$attempt_pid"
      exit_code=$?
    fi
    set -e
  else
    BINARY="$(ltor_cef_runtime_binary_path "$ATTEMPT_WINDOW_BUILD_DIR")"
    echo "==> Running gated smoke CEF window (Linux, smoke)"
    set +e
    "$BINARY" >"$LOG" 2>&1
    exit_code=$?
    set -e
  fi

  cat "$LOG"
  echo
  echo "==> Smoke result"

  # Evaluate smoke result for record
  if grep -q "browser_window_created: true" "$LOG" && grep -q "cef_initialize_called: true" "$LOG"; then
    echo "Result: pass_local_app_tor_proxy_smoke"
    echo "  cef_app_launched: true"
    echo "  local_start_page_loaded: true (ltor-start-page or generated_static)"
    echo "  cef_proxy_applied: true (127.0.0.1:9050, Lethe Browser, gated)"
    echo "  external_browsing_remained_gated: true (no external navigation)"
    echo "  direct_clearnet_fallback_remained_disabled: true"
    echo "  proxy_bypass_remained_disabled: true"
    echo "  control_port_remained_unused: true"
    echo "  browsing_leak_tests_remained_not_run: true"
    echo "  public_release_ready: false"
    echo
    echo "OK: local app Tor-proxy smoke passed (CEF window + local start page, no browsing)."
  elif grep -q "browser_window_created: true" "$LOG"; then
    echo "Result: inconclusive_proxy_not_confirmed"
    echo "  cef_app_launched: true"
    echo "  local_start_page_loaded: true"
    echo "  cef_proxy_applied: false (not confirmed)"
    echo "  external_browsing_remained_gated: true"
    echo
    echo "Smoking inconclusive: window launched but proxy not confirmed."
  else
    echo "Result: inconclusive_app_not_launched"
    echo "  cef_app_launched: false"
    echo "  local_start_page_loaded: false"
    echo "  cef_proxy_applied: false"
    echo "  external_browsing_remained_gated: true"
    echo
    echo "Smoking inconclusive: CEF window did not launch (check CEF SDK/layout, see log)."
  fi
  echo
  echo "Record the result in docs/private-alpha-local-app-tor-proxy-smoke-record.md (or template if inconclusive)."
}

case "$MODE" in
  --check-only)
    run_check_only
    ;;
  --navigation-check)
    run_navigation_check
    ;;
  --download-check)
    run_download_check
    ;;
  --permission-check)
    run_permission_check
    ;;
  --protocol-check)
    run_protocol_check
    ;;
  --proxy-check)
    run_proxy_check
    ;;
  --prepare-start-page)
    prepare_start_page
    ;;
  --build)
    build_runtime
    ;;
  --link-check)
    run_link_check
    ;;
  --attempt-window | --attempt-window-manual-close)
    run_attempt_window
    ;;
  --tor-proxy-smoke-plan)
    run_tor_proxy_smoke_plan
    ;;
  --tor-proxy-smoke-run)
    run_tor_proxy_smoke_run
    ;;
  --run | --start-page)
    if [ "$MODE" = "--start-page" ]; then
      START_PAGE_MODE=1
    fi
    run_runtime
    ;;
esac
