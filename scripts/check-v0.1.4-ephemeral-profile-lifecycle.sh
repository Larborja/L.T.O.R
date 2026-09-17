#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.4 ephemeral Chromium profile lifecycle.
# No app launch, Tor/CEF launch, GUI automation, network, upload, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
STORAGE_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_ephemeral_storage.hpp"
STORAGE_CPP="$ROOT/apps/desktop/cef/src/cef_ephemeral_storage.cpp"
DOC="$ROOT/docs/v0.1.4-macos-native-menu-bar.md"
MENU_CHECK="$ROOT/scripts/check-v0.1.4-macos-native-menu-bar.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qF -e "$pattern"; then
    echo "error: missing $label: $pattern" >&2
    exit 1
  fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qF -e "$pattern"; then
    echo "error: forbidden $label: $pattern" >&2
    exit 1
  fi
}

echo "==> Lethe Browser v0.1.4 ephemeral profile lifecycle check"
echo "Repository: $ROOT"
echo

require_file "$LAUNCHER" "path a launcher"
require_file "$STORAGE_HPP" "ephemeral storage header"
require_file "$STORAGE_CPP" "ephemeral storage source"
require_file "$DOC" "v0.1.4 menu doc"
require_file "$MENU_CHECK" "menu bar check"

launcher="$(cat "$LAUNCHER")"
storage_hpp="$(cat "$STORAGE_HPP")"
storage_cpp="$(cat "$STORAGE_CPP")"
doc="$(cat "$DOC")"

# --- Launcher: unique per-launch session under bounded product temp root ---
require_pattern_in "$launcher" 'ltor_path_a_temp_base' "launcher temp base helper"
require_pattern_in "$launcher" 'lethe-browser-v011-path-a' "launcher bounded product root"
require_pattern_in "$launcher" 'mktemp -d' "launcher mktemp session"
require_pattern_in "$launcher" 'session.XXXXXX' "launcher session template"
require_pattern_in "$launcher" 'LTOR_LETHE_SESSION_DIR' "launcher session env"
require_pattern_in "$launcher" 'LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH' "launcher root cache env"
require_pattern_in "$launcher" 'ephemeral_profile_unique_per_launch: true' "launcher unique marker"
require_pattern_in "$launcher" 'ephemeral_profile_reused_across_launches: false' "launcher no-reuse marker"
require_pattern_in "$launcher" 'ltor_is_safe_path_a_session_dir' "launcher path safety helper"
require_pattern_in "$launcher" 'ltor_cleanup_session_profile_best_effort' "launcher cleanup helper"
require_pattern_in "$launcher" 'LTOR_CEF_PROCESS_EXITED' "launcher waits for CEF exit"
require_pattern_in "$launcher" 'ephemeral_session_secure_erasure_claimed: false' "no secure erasure claim"
require_pattern_in "$launcher" 'ephemeral_session_cleanup_refused: out_of_scope_path' "refuse out-of-scope"

# Must not select the historical stable ephemeral path as the new session root.
require_pattern_absent "$launcher" 'session_dir="$base/ephemeral"' "no stable ephemeral session assignment"
require_pattern_absent "$launcher" 'LTOR_CEF_STORAGE_CWD="$base/ephemeral"' "no stable ephemeral cwd assignment"

# --- C++ helpers: safety + diagnostics (cleanup after CEF/Tor is launcher-owned) ---
require_pattern_in "$storage_hpp" 'is_safe_lethe_path_a_session_dir_for_cleanup' "cpp safety helper"
require_pattern_in "$storage_hpp" 'best_effort_remove_lethe_session_dir' "cpp cleanup helper"
require_pattern_in "$storage_cpp" 'lethe-browser-v011-path-a/session.' "cpp session marker"
require_pattern_in "$storage_cpp" 'ephemeral_profile_unique_per_launch' "cpp unique diagnostic"
require_pattern_in "$storage_cpp" 'ephemeral_session_secure_erasure_claimed: false' "cpp no secure erasure"
require_pattern_in "$storage_cpp" 'out_of_scope_path' "cpp refuse out-of-scope"

# --- Docs: privacy model wording ---
require_pattern_in "$doc" 'disposable Chromium profile for each normal browsing session' "doc disposable profile"
require_pattern_in "$doc" 'not a secure-erasure guarantee' "doc no secure erasure"
require_pattern_in "$doc" 'session.<unique>' "doc unique session shape"
require_pattern_in "$doc" 'does not intentionally retain browsing history' "doc history model"

# --- Functional shell unit tests (no CEF) ---
echo "==> Shell unit: unique session dirs + cleanup path safety"

ltor_path_a_temp_base() {
  printf '%s/lethe-browser-v011-path-a\n' "${TMPDIR:-/tmp}"
}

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

base="$(ltor_path_a_temp_base)"
mkdir -p "$base"
session_a="$(mktemp -d "${base}/session.XXXXXX")"
session_b="$(mktemp -d "${base}/session.XXXXXX")"

if [ "$session_a" = "$session_b" ]; then
  echo "error: two mktemp sessions produced the same path" >&2
  exit 1
fi

case "$session_a" in
  "$base"/session.*) ;;
  *) echo "error: session_a not under bounded base: $session_a" >&2; exit 1 ;;
esac
case "$session_b" in
  "$base"/session.*) ;;
  *) echo "error: session_b not under bounded base: $session_b" >&2; exit 1 ;;
esac

# Paths remain inside Lethe temp product root.
case "$session_a" in
  *"/lethe-browser-v011-path-a/"*) ;;
  *) echo "error: session_a escaped product root" >&2; exit 1 ;;
esac

if ! ltor_is_safe_path_a_session_dir "$session_a"; then
  echo "error: expected session_a to be safe for cleanup" >&2
  exit 1
fi
if ltor_is_safe_path_a_session_dir "$base"; then
  echo "error: shared base must be refused" >&2
  exit 1
fi
if ltor_is_safe_path_a_session_dir "$base/ephemeral"; then
  echo "error: historical ephemeral path must be refused for wipe" >&2
  exit 1
fi
if ltor_is_safe_path_a_session_dir "/etc"; then
  echo "error: arbitrary path must be refused" >&2
  exit 1
fi
if ltor_is_safe_path_a_session_dir "$base/session.x/../session.y"; then
  echo "error: path with .. must be refused by case pattern" >&2
  exit 1
fi

# Best-effort wipe of test dirs only (Lethe-owned session.* under base).
rm -rf "$session_a" "$session_b"
if [ -d "$session_a" ] || [ -d "$session_b" ]; then
  echo "error: failed to remove test session dirs" >&2
  exit 1
fi

# Failed cleanup must not invent a shared fallback path (code contract).
require_pattern_in "$launcher" 'unset LTOR_LETHE_SESSION_DIR' "unset session after cleanup"
require_pattern_absent "$launcher" 'LTOR_CEF_STORAGE_CWD="$base/ephemeral"' "no fallback to ephemeral"

echo
echo "PASS: v0.1.4 ephemeral profile lifecycle check"
