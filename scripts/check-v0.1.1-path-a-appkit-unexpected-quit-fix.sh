#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A AppKit unexpected quit fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-appkit-unexpected-quit-fix.md"
MAC_MM="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window_mac.mm"
WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
BUILD_SH="$ROOT/scripts/build-v0.1.1-path-a-release-app.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_SOCKS_DOC="$ROOT/docs/v0.1.1-path-a-cef-socks-connectivity-fix.md"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A AppKit unexpected quit fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "appkit quit fix doc"
require_file "$MAC_MM" "mac window mm"
require_file "$WINDOW_CPP" "browser runtime window cpp"
require_file "$LAUNCHER" "launcher template"
require_file "$BUILD_SH" "build script"
require_file "$PROTOTYPE" "prototype script"
require_file "$CEF_SOCKS_DOC" "cef socks connectivity doc"

fix_content="$(cat "$FIX_DOC")"
mac_content="$(cat "$MAC_MM")"
window_content="$(cat "$WINDOW_CPP")"
launcher_content="$(cat "$LAUNCHER")"
build_content="$(cat "$BUILD_SH")"
prototype_content="$(cat "$PROTOTYPE")"
cef_socks_content="$(cat "$CEF_SOCKS_DOC")"

require_pattern_in "$fix_content" "isHandlingSendEvent" "fix doc: isHandlingSendEvent"
require_pattern_in "$fix_content" "NSInvalidArgumentException" "fix doc: exception"
require_pattern_in "$fix_content" "CrBrowserMain" "fix doc: faulting thread"
require_pattern_in "$fix_content" "CefAppProtocol" "fix doc: CefAppProtocol"
require_pattern_in "$fix_content" "LtorCefApplication" "fix doc: LtorCefApplication"
require_pattern_in "$fix_content" "NSPrincipalClass" "fix doc: NSPrincipalClass"
require_pattern_in "$fix_content" "cef_lifecycle_run_started" "fix doc: lifecycle log"
require_pattern_in "$fix_content" "DoClose" "fix doc: DoClose"
require_pattern_in "$fix_content" "socks5://127.0.0.1:9050" "fix doc: preserve proxy syntax"
require_pattern_in "$fix_content" "MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1" "fix doc: preserve resolver"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak not run"
require_pattern_in "$fix_content" "No GitHub Release" "fix doc: no release"

require_pattern_in "$mac_content" "LtorCefApplication" "mac mm: LtorCefApplication subclass"
require_pattern_in "$mac_content" "CefAppProtocol" "mac mm: CefAppProtocol"
require_pattern_in "$mac_content" "isHandlingSendEvent" "mac mm: isHandlingSendEvent method"
require_pattern_in "$mac_content" "setHandlingSendEvent" "mac mm: setHandlingSendEvent"
require_pattern_in "$mac_content" "handlingSendEvent_" "mac mm: ivar"
require_pattern_in "$mac_content" "ltor_ensure_swizzle_for_nsapplication" "mac mm: swizzle fallback"
require_pattern_in "$mac_content" "class_addMethod" "mac mm: swizzle implementation"
require_pattern_in "$mac_content" "prepare_macos_application_for_cef_window" "mac mm: prepare func"
require_pattern_in "$mac_content" "mac_app_protocol_ready" "mac mm: protocol ready log"
require_pattern_in "$mac_content" "cef_lifecycle_run_started" "mac mm: lifecycle log"

require_pattern_in "$window_content" "cef_lifecycle_run_started" "window cpp: lifecycle run"
require_pattern_in "$window_content" "cef_message_loop_entered" "window cpp: message loop"
require_pattern_in "$window_content" "cef_before_close_browser_id" "window cpp: before close id"
require_pattern_in "$window_content" "cef_before_close_is_main_browser" "window cpp: before close is main"
require_pattern_in "$window_content" "cef_do_close_browser_id" "window cpp: do close"
require_pattern_in "$window_content" "cef_quit_message_loop_requested" "window cpp: quit"
require_pattern_in "$window_content" "cef_shutdown_started" "window cpp: shutdown started"
require_pattern_in "$window_content" "cef_shutdown_completed" "window cpp: shutdown completed"
require_pattern_in "$window_content" "cef_browser_count" "window cpp: browser count"
require_pattern_in "$window_content" "cef_main_browser_id" "window cpp: main id"
require_pattern_in "$window_content" "cef_secondary_browser_closed" "window cpp: secondary"
require_pattern_in "$window_content" "DoClose" "window cpp: DoClose method"
require_pattern_in "$window_content" "external_message_pump" "window cpp: external_message_pump setting"

require_pattern_in "$launcher_content" "tor_cleanup_started" "launcher: tor cleanup started"
require_pattern_in "$launcher_content" "tor_cleanup_completed" "launcher: tor cleanup completed"
require_pattern_in "$launcher_content" "launcher_cleanup_started" "launcher: launcher cleanup started"
require_pattern_in "$launcher_content" "launcher_cleanup_completed" "launcher: launcher cleanup completed"

require_pattern_in "$build_content" "NSPrincipalClass" "build: NSPrincipalClass"
require_pattern_in "$build_content" "LtorCefApplication" "build: LtorCefApplication"
require_pattern_in "$build_content" "CFBundlePackageType" "build: bundle type"

require_pattern_in "$cef_socks_content" "socks5://127.0.0.1:9050" "cef socks doc preserved"
require_pattern_in "$cef_socks_content" "MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1" "cef socks resolver preserved"

require_pattern_in "$prototype_content" "v0.1.1-path-a-appkit-unexpected-quit-fix-check" "prototype: appkit check"

echo "PASS: v0.1.1 Path A AppKit unexpected quit fix wiring present"
echo "NOTE: maintainer manual validation required before upload or GitHub Release."
