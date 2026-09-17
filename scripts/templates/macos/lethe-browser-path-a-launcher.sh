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
LTOR_PACKAGED_TOR_MONITOR_PID=""
LTOR_PACKAGED_RUNTIME_LOG=""
LTOR_PACKAGED_RUN_SESSION_ID=""
LTOR_PACKAGED_BOOTSTRAP_STARTED_AT=""
LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT=""
LTOR_PACKAGED_BOOTSTRAP_TIMEOUT_SECONDS=180
LTOR_PACKAGED_CEF_PROXY_TIMEOUT_SECONDS=30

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

ltor_ephemeral_start_page_path() {
  printf '%s/ltor-start-page.html\n' "$LTOR_CEF_STORAGE_CWD"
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

ltor_runtime_log() {
  msg="$1"
  if [ -n "$LTOR_PACKAGED_RUNTIME_LOG" ]; then
    printf '%s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date)" "$msg" >>"$LTOR_PACKAGED_RUNTIME_LOG"
  fi
  printf '%s\n' "$msg"
}

ltor_macos_adhoc_sign_tool() {
  printf '/usr/bin/%ssign\n' 'code'
}

ltor_adhoc_sign_bundled_tor() {
  tor_dir="$(CDPATH= cd -- "$(dirname -- "$LTOR_BUNDLED_TOR")" && pwd)"
  sign_tool="$(ltor_macos_adhoc_sign_tool)"
  if [ ! -x "$sign_tool" ]; then
    ltor_runtime_log "tor_adhoc_sign_skipped: signing_tool_missing"
    return 0
  fi
  for lib in "$tor_dir"/*.dylib; do
    if [ -f "$lib" ]; then
      "$sign_tool" -s - -f "$lib" >>"$LTOR_PACKAGED_PATH_A_LOG_DIR/launcher.log" 2>&1 || true
    fi
  done
  if "$sign_tool" -s - -f "$LTOR_BUNDLED_TOR" >>"$LTOR_PACKAGED_PATH_A_LOG_DIR/launcher.log" 2>&1; then
    ltor_runtime_log "tor_adhoc_sign_applied: true"
    return 0
  fi
  ltor_runtime_log "tor_adhoc_sign_applied: false"
  return 1
}

ltor_prepare_ephemeral_policy_copy() {
  if [ ! -f "$LTOR_BUNDLED_POLICY" ]; then
    ltor_runtime_log "policy_copy_skipped: bundled_policy_missing"
    return 1
  fi
  policy_copy="$LTOR_CEF_STORAGE_CWD/ltor-default-policy.json"
  cp "$LTOR_BUNDLED_POLICY" "$policy_copy"
  chmod 644 "$policy_copy"
  xattr -cr "$policy_copy" 2>/dev/null || true
  export LTOR_POLICY_PATH="$policy_copy"
  ltor_runtime_log "policy_copy_path: $policy_copy"
  return 0
}

ltor_path_a_temp_base() {
  printf '%s/lethe-browser-v011-path-a\n' "${TMPDIR:-/tmp}"
}

# True when $1 is a Lethe-owned Path A session directory under the bounded temp base.
# Refuses the shared base itself, historical .../ephemeral, path traversal, and nested paths.
ltor_is_safe_path_a_session_dir() {
  candidate="$1"
  base="$(ltor_path_a_temp_base)"
  case "$candidate" in
    *..*)
      return 1
      ;;
  esac
  case "$candidate" in
    "$base"/session.*)
      suffix="${candidate#"$base"/}"
      case "$suffix" in
        session.*/*)
          return 1
          ;;
        session.*)
          if [ -d "$candidate" ] || [ ! -e "$candidate" ]; then
            return 0
          fi
          ;;
      esac
      ;;
  esac
  return 1
}

ltor_set_bundled_ephemeral_storage_env() {
  # Stable product temp root (v011 name is historical; do not rename in this batch).
  # Each launch creates a UNIQUE session directory so Chromium profile/cache is not reused.
  base="$(ltor_path_a_temp_base)"
  mkdir -p "$base" || return 1
  session_dir="$(mktemp -d "${base}/session.XXXXXX")" || return 1

  export LTOR_LETHE_SESSION_DIR="$session_dir"
  export LTOR_CEF_STORAGE_CWD="$session_dir"
  export LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH="$session_dir"
  export LTOR_CEF_EPHEMERAL_PROFILE_PATH="$session_dir/profile"
  export LTOR_CEF_EPHEMERAL_CACHE_PATH="$session_dir/cache"
  export LTOR_PACKAGED_PATH_A_LOG_DIR="$session_dir/logs"
  LTOR_PACKAGED_RUNTIME_LOG="$LTOR_PACKAGED_PATH_A_LOG_DIR/packaged-runtime.log"
  mkdir -p \
    "$LTOR_CEF_EPHEMERAL_PROFILE_PATH" \
    "$LTOR_CEF_EPHEMERAL_CACHE_PATH" \
    "$LTOR_PACKAGED_PATH_A_LOG_DIR"
  ltor_runtime_log "ephemeral_session_dir: $session_dir"
  ltor_runtime_log "ephemeral_profile_unique_per_launch: true"
  ltor_runtime_log "ephemeral_profile_reused_across_launches: false"
}

ltor_prepare_fresh_ephemeral_run_state() {
  run_id="$(date -u +%Y%m%dT%H%M%SZ 2>/dev/null || date +%s)-$$"
  LTOR_PACKAGED_RUN_SESSION_ID="$run_id"
  export LTOR_PACKAGED_RUN_SESSION_ID="$run_id"
  LTOR_PACKAGED_BOOTSTRAP_STARTED_AT=""
  LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT=""

  rm -f \
    "$LTOR_CEF_STORAGE_CWD/tor_status.json" \
    "$LTOR_CEF_STORAGE_CWD/cef_proxy_applied.flag" \
    "$LTOR_CEF_STORAGE_CWD/start_page_unlocked.flag" \
    "$LTOR_CEF_STORAGE_CWD/tor.pid"

  cat >"$LTOR_CEF_STORAGE_CWD/run_session.json" <<EOF
{
  "run_session_id": "$run_id",
  "session_dir": "$LTOR_LETHE_SESSION_DIR",
  "started_at_utc": "$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date -u)"
}
EOF
  ltor_runtime_log "run_session_started: $run_id"
  ltor_runtime_log "ephemeral_status_reset: tor_status.json cef_proxy_applied.flag start_page_unlocked.flag"
}

ltor_cleanup_session_profile_best_effort() {
  session="${LTOR_LETHE_SESSION_DIR:-}"
  if [ -z "$session" ]; then
    ltor_runtime_log "ephemeral_session_cleanup_skipped: no_session_dir"
    return 0
  fi
  if ! ltor_is_safe_path_a_session_dir "$session"; then
    ltor_runtime_log "ephemeral_session_cleanup_refused: out_of_scope_path"
    return 0
  fi
  if [ ! -d "$session" ]; then
    ltor_runtime_log "ephemeral_session_cleanup_skipped: missing"
    return 0
  fi
  ltor_runtime_log "ephemeral_session_cleanup_started: true"
  # Stop appending into the session log before removing the tree (set -e safe).
  LTOR_PACKAGED_RUNTIME_LOG=""
  if rm -rf "$session" 2>/dev/null; then
    printf '%s\n' "ephemeral_session_cleanup_completed: true"
    printf '%s\n' "ephemeral_session_cleanup_method: best_effort_remove_dir"
    printf '%s\n' "ephemeral_session_secure_erasure_claimed: false"
  else
    printf '%s\n' "ephemeral_session_cleanup_completed: false"
    printf '%s\n' "ephemeral_session_cleanup_method: best_effort_remove_dir_failed"
    printf '%s\n' "ephemeral_session_secure_erasure_claimed: false"
  fi
  # Never fall back to a shared profile path after failed cleanup.
  unset LTOR_LETHE_SESSION_DIR
  unset LTOR_CEF_STORAGE_CWD
  unset LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH
  unset LTOR_CEF_EPHEMERAL_PROFILE_PATH
  unset LTOR_CEF_EPHEMERAL_CACHE_PATH
}

ltor_port_9050_in_use() {
  if command -v lsof >/dev/null 2>&1; then
    lsof -nP -iTCP:9050 -sTCP:LISTEN >/dev/null 2>&1
    return $?
  fi
  ltor_probe_local_socks
}

ltor_record_tor_pid_file() {
  if [ -n "$LTOR_PACKAGED_TOR_PID" ]; then
    printf '%s\n' "$LTOR_PACKAGED_TOR_PID" >"$LTOR_CEF_STORAGE_CWD/tor.pid"
  fi
}

ltor_bootstrap_elapsed_seconds() {
  if [ -z "$LTOR_PACKAGED_BOOTSTRAP_STARTED_AT" ]; then
    printf '0\n'
    return
  fi
  now_epoch="$(date +%s 2>/dev/null || printf '0')"
  started_epoch="$(date -j -f '%Y-%m-%dT%H:%M:%SZ' "$LTOR_PACKAGED_BOOTSTRAP_STARTED_AT" +%s 2>/dev/null || printf '0')"
  if [ "$started_epoch" -eq 0 ] 2>/dev/null; then
    printf '0\n'
    return
  fi
  printf '%s\n' $((now_epoch - started_epoch))
}

ltor_cef_proxy_wait_elapsed_seconds() {
  if [ -z "$LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT" ]; then
    printf '0\n'
    return
  fi
  now_epoch="$(date +%s 2>/dev/null || printf '0')"
  started_epoch="$(date -j -f '%Y-%m-%dT%H:%M:%SZ' "$LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT" +%s 2>/dev/null || printf '0')"
  if [ "$started_epoch" -eq 0 ] 2>/dev/null; then
    printf '0\n'
    return
  fi
  printf '%s\n' $((now_epoch - started_epoch))
}

ltor_mark_bootstrap_started_if_needed() {
  if [ -z "$LTOR_PACKAGED_BOOTSTRAP_STARTED_AT" ]; then
    LTOR_PACKAGED_BOOTSTRAP_STARTED_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date -u)"
    ltor_runtime_log "bootstrap_timer_started: $LTOR_PACKAGED_BOOTSTRAP_STARTED_AT"
  fi
}

ltor_mark_cef_proxy_wait_started_if_needed() {
  if [ -z "$LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT" ]; then
    LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT="$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date -u)"
    ltor_runtime_log "cef_proxy_wait_timer_started: $LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT"
  fi
}

ltor_reset_cef_proxy_wait_timer() {
  LTOR_PACKAGED_CEF_PROXY_WAIT_STARTED_AT=""
}

ltor_resolve_cef_proxy_status_fields() {
  cef_proxy_applied=false
  cef_proxy_status="not_ready"
  if ltor_cef_proxy_applied_flag_present; then
    cef_proxy_applied=true
    cef_proxy_status="applying"
  fi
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
  export LTOR_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK=1
  export LTOR_PRIVATE_ALPHA_LOCAL_APP_TOR_PROXY_SMOKE=1
  export LTOR_CEF_ATTEMPT_FIRST_WINDOW=1
  export LTOR_TOR_READINESS_FROM_STATUS=1
  export LTOR_TOR_SOCKS_HOST=127.0.0.1
  export LTOR_TOR_SOCKS_PORT=9050
  unset LTOR_TOR_CONTROL_PORT
}

ltor_set_bundled_tor_env() {
  if [ -x "$LTOR_BUNDLED_TOR" ]; then
    export LTOR_TOR_BINARY="$LTOR_BUNDLED_TOR"
    ltor_runtime_log "bundled_tor_included: true"
    ltor_runtime_log "bundled_tor_path: $LTOR_BUNDLED_TOR"
    return 0
  fi
  ltor_runtime_log "bundled_tor_included: false"
  ltor_runtime_log "bundled_tor_path: unset"
  return 1
}

ltor_probe_local_socks() {
  if command -v nc >/dev/null 2>&1; then
    nc -z -G 2 -w 2 127.0.0.1 9050 >/dev/null 2>&1
    return $?
  fi
  return 1
}

ltor_parse_tor_bootstrap_percent() {
  tor_log="$1"
  if [ ! -f "$tor_log" ]; then
    printf '0\n'
    return
  fi
  pct="$(grep -Eo 'Bootstrapped [0-9]+%' "$tor_log" 2>/dev/null | tail -1 | sed -E 's/Bootstrapped ([0-9]+)%.*/\1/' || true)"
  if [ -z "$pct" ]; then
    pct=0
  fi
  printf '%s\n' "$pct"
}

ltor_tor_process_alive() {
  [ -n "$LTOR_PACKAGED_TOR_PID" ] && kill -0 "$LTOR_PACKAGED_TOR_PID" 2>/dev/null
}

ltor_cef_proxy_flag_path() {
  printf '%s/cef_proxy_applied.flag\n' "$LTOR_CEF_STORAGE_CWD"
}

ltor_cef_proxy_applied_flag_present() {
  [ -f "$(ltor_cef_proxy_flag_path)" ]
}

ltor_status_file_proxy_unlocked() {
  status_file="$1"
  if [ ! -f "$status_file" ]; then
    return 1
  fi
  if grep -q '"cef_proxy_applied": true' "$status_file" 2>/dev/null \
    && grep -q '"can_browse": true' "$status_file" 2>/dev/null; then
    return 0
  fi
  return 1
}

ltor_start_page_unlocked_flag_path() {
  printf '%s/start_page_unlocked.flag\n' "$LTOR_CEF_STORAGE_CWD"
}

ltor_start_page_finalized_on_disk() {
  [ -f "$(ltor_start_page_unlocked_flag_path)" ]
}

ltor_regenerate_ephemeral_start_page_if_needed() {
  if ltor_start_page_finalized_on_disk; then
    return 0
  fi

  if ! ltor_regenerate_ephemeral_start_page; then
    return 1
  fi

  status_file="$LTOR_CEF_STORAGE_CWD/tor_status.json"
  if ltor_status_file_proxy_unlocked "$status_file"; then
    : >"$(ltor_start_page_unlocked_flag_path)"
    ltor_runtime_log "start_page_finalized_after_unlock: true"
  fi
  return 0
}

ltor_write_packaged_tor_status_json() {
  tor_status="$1"
  bootstrap_percent="$2"
  bootstrap_phase="$3"
  user_message="$4"
  readiness_state="$5"
  socks_ready="$6"
  tor_spawn_attempted="$7"
  can_browse="$8"
  cef_proxy_applied="$9"
  cef_proxy_status="${10}"

  tor_process_alive=false
  if ltor_tor_process_alive; then
    tor_process_alive=true
  fi
  socks_reachable=false
  if ltor_probe_local_socks; then
    socks_reachable=true
  fi
  cef_proxy_configured=false
  if ltor_cef_proxy_applied_flag_present; then
    cef_proxy_configured=true
  fi
  browsing_unlock_allowed=false
  if [ "$can_browse" = true ] && [ "$tor_process_alive" = true ] && [ "$socks_reachable" = true ] && [ "$cef_proxy_configured" = true ]; then
    browsing_unlock_allowed=true
  fi
  if [ "$can_browse" = true ] && [ "$browsing_unlock_allowed" = false ]; then
    can_browse=false
  fi

  status_file="$LTOR_CEF_STORAGE_CWD/tor_status.json"
  export LTOR_TOR_STATUS_PATH="$status_file"
  export LTOR_TOR_READINESS_FROM_STATUS=1

  tor_pid_value=0
  if [ -n "$LTOR_PACKAGED_TOR_PID" ]; then
    tor_pid_value="$LTOR_PACKAGED_TOR_PID"
  fi
  run_session_id="${LTOR_PACKAGED_RUN_SESSION_ID:-unknown}"

  cat >"$status_file" <<EOF
{
  "run_session_id": "$run_session_id",
  "tor_pid": $tor_pid_value,
  "tor_required": true,
  "tor_status": "$tor_status",
  "bootstrap_percent": $bootstrap_percent,
  "bootstrap_phase": "$bootstrap_phase",
  "socks_host": "127.0.0.1",
  "socks_port": 9050,
  "error_message": "",
  "user_safe_message": "$user_message",
  "can_browse": $can_browse,
  "readiness_state": "$readiness_state",
  "bridge_mode": "packaged_path_a_launcher",
  "socks_ready": $socks_ready,
  "tor_spawn_attempted": $tor_spawn_attempted,
  "cef_proxy_apply_after_socks_ready": true,
  "cef_proxy_applied": $cef_proxy_applied,
  "cef_proxy_status": "$cef_proxy_status",
  "tor_process_alive": $tor_process_alive,
  "socks_reachable": $socks_reachable,
  "cef_proxy_configured": $cef_proxy_configured,
  "browsing_unlock_allowed": $browsing_unlock_allowed
}
EOF

  ltor_runtime_log "tor_status_update: status=$tor_status percent=$bootstrap_percent socks_ready=$socks_ready socks_reachable=$socks_reachable can_browse=$can_browse cef_proxy_status=$cef_proxy_status browsing_unlock_allowed=$browsing_unlock_allowed"
}

ltor_regenerate_ephemeral_start_page() {
  start_page="$(ltor_ephemeral_start_page_path)"
  launcher_log="$LTOR_PACKAGED_PATH_A_LOG_DIR/launcher.log"

  if [ ! -x "$LTOR_START_PAGE_HELPER" ] || [ ! -f "$LTOR_BUNDLED_POLICY" ]; then
    return 1
  fi

  export LTOR_POLICY_PATH="$LTOR_BUNDLED_POLICY"
  export LTOR_PACKAGED_PATH_A=1
  export LTOR_TOR_READINESS_FROM_STATUS=1
  if "$LTOR_START_PAGE_HELPER" "$start_page" >>"$launcher_log" 2>&1; then
    ltor_runtime_log "start_page_regenerated: $start_page"
    return 0
  fi
  return 1
}

ltor_update_packaged_tor_status() {
  tor_log="$LTOR_PACKAGED_PATH_A_LOG_DIR/tor.log"
  bootstrap_percent="$(ltor_parse_tor_bootstrap_percent "$tor_log")"
  socks_probe=false
  if ltor_probe_local_socks; then
    socks_probe=true
  fi
  socks_ready=false
  if [ "$socks_probe" = true ] && ltor_tor_process_alive; then
    socks_ready=true
  fi

  if ! ltor_tor_process_alive; then
    if [ -f "$tor_log" ] && grep -qiE 'error|failed|cannot|refused|denied' "$tor_log" 2>/dev/null; then
      ltor_write_packaged_tor_status_json \
        "failed" 0 "failed" \
        "Bundled Tor exited or failed to start. See packaged runtime logs." \
        "tor_launch_failed" false true false false "failed"
    else
      ltor_write_packaged_tor_status_json \
        "failed" 0 "failed" \
        "Bundled Tor exited before bootstrap. See packaged runtime logs (tor.log)." \
        "tor_launch_failed" false true false false "failed"
    fi
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return
  fi

  status_file="$LTOR_CEF_STORAGE_CWD/tor_status.json"
  if ltor_status_file_proxy_unlocked "$status_file"; then
    ltor_reset_cef_proxy_wait_timer
    ltor_write_packaged_tor_status_json \
      "ready" 100 "ready" \
      "Tor SOCKS ready and CEF proxy applied. Private-alpha browsing enabled through local Tor SOCKS only. Does not guarantee anonymity." \
      "ready_from_status_file" true true true true "applied"
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return
  fi

  if [ "$bootstrap_percent" -gt 0 ] 2>/dev/null; then
    ltor_mark_bootstrap_started_if_needed
    bootstrap_elapsed="$(ltor_bootstrap_elapsed_seconds)"
    if [ "$bootstrap_elapsed" -ge "$LTOR_PACKAGED_BOOTSTRAP_TIMEOUT_SECONDS" ] 2>/dev/null \
      && [ "$bootstrap_percent" -lt 100 ] 2>/dev/null; then
      ltor_write_packaged_tor_status_json \
        "failed" "$bootstrap_percent" "failed" \
        "Tor bootstrap timed out after ${LTOR_PACKAGED_BOOTSTRAP_TIMEOUT_SECONDS}s. Quit Lethe Browser and restart. If port 9050 is in use by another Tor, stop it first." \
        "tor_bootstrap_timeout" "$socks_ready" true false false "failed"
      ltor_regenerate_ephemeral_start_page_if_needed || true
      return
    fi
  fi

  if [ "$socks_ready" = true ] && [ "$bootstrap_percent" -ge 100 ] 2>/dev/null; then
    ltor_reset_cef_proxy_wait_timer
    if ltor_cef_proxy_applied_flag_present && ltor_probe_local_socks && ltor_tor_process_alive; then
      ltor_write_packaged_tor_status_json \
        "ready" 100 "ready" \
        "Tor SOCKS ready and CEF proxy applied. Private-alpha browsing enabled through local Tor SOCKS only. Does not guarantee anonymity." \
        "ready_from_status_file" true true true true "applied"
    elif ltor_cef_proxy_applied_flag_present; then
      ltor_write_packaged_tor_status_json \
        "ready" 100 "ready" \
        "Tor SOCKS ready. Waiting for local SOCKS reachability before browsing unlock." \
        "ready_from_status_file" true true false true "applying"
    else
      ltor_mark_cef_proxy_wait_started_if_needed
      proxy_wait_elapsed="$(ltor_cef_proxy_wait_elapsed_seconds)"
      if [ "$proxy_wait_elapsed" -ge "$LTOR_PACKAGED_CEF_PROXY_TIMEOUT_SECONDS" ] 2>/dev/null; then
        ltor_write_packaged_tor_status_json \
          "ready" 100 "ready" \
          "CEF proxy setup timed out. Quit Lethe Browser and restart. See packaged-runtime.log." \
          "cef_proxy_apply_timeout" true true false false "failed"
      else
        ltor_write_packaged_tor_status_json \
          "ready" 100 "ready" \
          "Tor SOCKS ready. Applying CEF Tor proxy settings." \
          "ready_from_status_file" true true false false "applying"
      fi
    fi
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return
  fi

  ltor_resolve_cef_proxy_status_fields
  transitional_socks=false
  if [ "$socks_probe" = true ] && [ "$bootstrap_percent" -lt 100 ] 2>/dev/null; then
    transitional_socks=true
  fi

  if [ "$bootstrap_percent" -gt 0 ] 2>/dev/null; then
    if [ "$transitional_socks" = true ]; then
      user_msg="Tor is bootstrapping ($bootstrap_percent%). Local SOCKS listener detected; browsing remains locked until bootstrap completes."
    else
      user_msg="Tor is bootstrapping ($bootstrap_percent%). Browsing remains locked."
    fi
    ltor_write_packaged_tor_status_json \
      "bootstrapping" "$bootstrap_percent" "bootstrapping" \
      "$user_msg" \
      "runtime_bootstrapping" "$transitional_socks" true false "$cef_proxy_applied" "$cef_proxy_status"
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return
  fi

  if grep -qi 'Opening Socks listener' "$tor_log" 2>/dev/null || [ "$socks_probe" = true ]; then
    ltor_write_packaged_tor_status_json \
      "bootstrapping" 5 "starting" \
      "Tor process is running; bootstrap in progress." \
      "runtime_starting" "$transitional_socks" true false "$cef_proxy_applied" "$cef_proxy_status"
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return
  fi

  ltor_write_packaged_tor_status_json \
    "starting" 0 "starting" \
    "Packaged app launched bundled Tor; waiting for bootstrap progress." \
    "runtime_starting" false true false false "not_ready"
  ltor_regenerate_ephemeral_start_page || true
}

ltor_start_packaged_tor_monitor() {
    (
    while ltor_tor_process_alive; do
      ltor_update_packaged_tor_status
      sleep 1
    done
    ltor_update_packaged_tor_status
  ) &
  LTOR_PACKAGED_TOR_MONITOR_PID=$!
}

ltor_spawn_bundled_tor() {
  if [ ! -x "$LTOR_BUNDLED_TOR" ]; then
    ltor_runtime_log "tor_spawn_skipped: bundled_tor_missing"
    ltor_write_packaged_tor_status_json \
      "failed" 0 "failed" \
      "Bundled Tor binary missing in app bundle." \
      "tor_binary_missing" false false false false "failed"
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return 1
  fi

  xattr -cr "$LTOR_APP_RESOURCES/tor" 2>/dev/null || true
  ltor_adhoc_sign_bundled_tor || true

  tor_dir="$(CDPATH= cd -- "$(dirname -- "$LTOR_BUNDLED_TOR")" && pwd)"
  if command -v otool >/dev/null 2>&1; then
    missing_dylib=""
    while read -r line; do
      dylib_name="$(printf '%s' "$line" | awk '{print $1}' | sed 's|@executable_path/||')"
      if [ -n "$dylib_name" ] && [ ! -f "$tor_dir/$dylib_name" ]; then
        missing_dylib="$dylib_name"
        break
      fi
    done <<EOF
$(otool -L "$LTOR_BUNDLED_TOR" 2>/dev/null | grep '@executable_path/' || true)
EOF
    if [ -n "$missing_dylib" ]; then
      ltor_runtime_log "tor_spawn_skipped: missing_dylib $missing_dylib"
      ltor_write_packaged_tor_status_json \
        "failed" 0 "failed" \
        "Bundled Tor is missing required library $missing_dylib in app bundle." \
        "tor_dylib_missing" false false false false "failed"
      ltor_regenerate_ephemeral_start_page_if_needed || true
      return 1
    fi
  fi

  tor_data_dir="$LTOR_CEF_STORAGE_CWD/tor-data"
  tor_log="$LTOR_PACKAGED_PATH_A_LOG_DIR/tor.log"
  mkdir -p "$tor_data_dir"

  if ltor_port_9050_in_use; then
    ltor_runtime_log "tor_spawn_blocked: socks_port_9050_in_use"
    ltor_write_packaged_tor_status_json \
      "failed" 0 "failed" \
      "Port 9050 is already in use. Quit other Tor instances and restart Lethe Browser." \
      "socks_port_conflict" false false false false "failed"
    ltor_regenerate_ephemeral_start_page_if_needed || true
    return 1
  fi

  ltor_runtime_log "tor_spawn_attempt: true"
  ltor_runtime_log "tor_data_dir: $tor_data_dir"
  ltor_runtime_log "tor_log: $tor_log"

  : >"$tor_log"
  "$LTOR_BUNDLED_TOR" \
    --DataDirectory "$tor_data_dir" \
    --SocksPort 9050 \
    >>"$tor_log" 2>&1 &
  LTOR_PACKAGED_TOR_PID=$!
  export LTOR_TOR_DATA_DIR="$tor_data_dir"
  ltor_record_tor_pid_file
  ltor_runtime_log "tor_pid: $LTOR_PACKAGED_TOR_PID"

  sleep 2
  if ! ltor_tor_process_alive; then
    tor_exit=0
    wait "$LTOR_PACKAGED_TOR_PID" 2>/dev/null || tor_exit=$?
    ltor_runtime_log "tor_spawn_failed: process exited (exit_code=$tor_exit)"
    if [ -s "$tor_log" ]; then
      tail -3 "$tor_log" >>"$LTOR_PACKAGED_RUNTIME_LOG" 2>/dev/null || true
    else
      ltor_runtime_log "tor_spawn_failed: empty_tor_log (check adhoc sign / dylibs / Gatekeeper)"
    fi
    LTOR_PACKAGED_TOR_PID=""
    ltor_update_packaged_tor_status
    return 1
  fi

  ltor_update_packaged_tor_status
  ltor_start_packaged_tor_monitor
  return 0
}

ltor_cleanup_packaged_tor() {
  ltor_runtime_log "tor_cleanup_started: true"
  if [ -n "$LTOR_PACKAGED_TOR_MONITOR_PID" ]; then
    kill "$LTOR_PACKAGED_TOR_MONITOR_PID" 2>/dev/null || true
    wait "$LTOR_PACKAGED_TOR_MONITOR_PID" 2>/dev/null || true
  fi
  if [ -n "$LTOR_PACKAGED_TOR_PID" ]; then
    ltor_runtime_log "tor_cleanup_attempted: true"
    kill "$LTOR_PACKAGED_TOR_PID" 2>/dev/null || true
    wait "$LTOR_PACKAGED_TOR_PID" 2>/dev/null || true
    ltor_runtime_log "tor_cleanup_completed: true"
    LTOR_PACKAGED_TOR_PID=""
    ltor_update_packaged_tor_status || true
  fi
  ltor_runtime_log "tor_cleanup_completed: true"
}

ltor_cleanup_launcher() {
  ltor_runtime_log "launcher_cleanup_started: true"
  ltor_cleanup_packaged_tor
  # Only wipe Chromium session after CEF process has exited (file handles released).
  if [ "${LTOR_CEF_PROCESS_EXITED:-0}" = "1" ]; then
    ltor_cleanup_session_profile_best_effort
  else
    ltor_runtime_log "ephemeral_session_cleanup_deferred: cef_still_running_or_aborted"
  fi
  ltor_runtime_log "launcher_cleanup_completed: true"
}

ltor_launch_bundled_cef() {
  runtime_path="$(ltor_bundled_runtime_path)"
  framework_path="$(ltor_bundled_framework_path)"
  resources_path="$framework_path/Resources"

  ltor_runtime_log "cef_launch_mode: bundled_standalone_path_a"
  ltor_runtime_log "manual_cef_pre_launch_required: false"
  ltor_runtime_log "manual_tor_pre_launch_required: false"

  LTOR_CEF_PROCESS_EXITED=0
  ltor_set_bundled_ephemeral_storage_env
  ltor_prepare_fresh_ephemeral_run_state
  ltor_set_packaged_path_a_runtime_gates
  ltor_prepare_ephemeral_policy_copy || true
  ltor_set_bundled_tor_env || true
  ltor_spawn_bundled_tor || true

  export LTOR_TOR_STATUS_PATH="$LTOR_CEF_STORAGE_CWD/tor_status.json"
  ephemeral_start_page="$(ltor_ephemeral_start_page_path)"
  ltor_regenerate_ephemeral_start_page || true
  if [ ! -f "$ephemeral_start_page" ]; then
    cp "$(ltor_bundled_start_page_path)" "$ephemeral_start_page" 2>/dev/null || true
  fi

  export LTOR_CEF_MACOS_APP_BUNDLE=1
  export LTOR_CEF_MAIN_BUNDLE_PATH="$LTOR_APP_BUNDLE"
  export LTOR_CEF_FRAMEWORK_DIR_PATH="$framework_path"
  export LTOR_CEF_RESOURCES_PATH="$resources_path"
  export LTOR_CEF_START_PAGE_MODE=generated_static
  export LTOR_CEF_GENERATED_START_PAGE_PATH="$ephemeral_start_page"

  ltor_runtime_log "cef_start_page: $ephemeral_start_page"
  ltor_runtime_log "cef_root_cache_path: $LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH"
  ltor_runtime_log "cef_profile_path: $LTOR_CEF_EPHEMERAL_PROFILE_PATH"

  trap ltor_cleanup_launcher EXIT INT TERM

  "$runtime_path" >>"$LTOR_PACKAGED_RUNTIME_LOG" 2>&1
  exit_code=$?
  LTOR_CEF_PROCESS_EXITED=1
  ltor_cleanup_launcher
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
  exit 1
fi

ltor_launch_bundled_cef
