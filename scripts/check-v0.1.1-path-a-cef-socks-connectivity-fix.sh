#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A CEF SOCKS connectivity fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-cef-socks-connectivity-fix.md"
RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
SHARED_APP="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
HELPER_CC="$ROOT/apps/desktop/cef/src/cef_process_helper_mac.cc"
WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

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
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: must not contain $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A CEF SOCKS connectivity fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "cef socks connectivity fix doc"
require_file "$RUNTIME_CPP" "packaged path a runtime"
require_file "$SHARED_APP" "cef shared command line app"
require_file "$HELPER_CC" "cef helper entry"
require_file "$WINDOW_CPP" "cef browser window"
require_file "$LAUNCHER" "launcher template"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
runtime_content="$(cat "$RUNTIME_CPP")"
shared_content="$(cat "$SHARED_APP")"
helper_content="$(cat "$HELPER_CC")"
launcher_content="$(cat "$LAUNCHER")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "cef_proxy_connection_failed" "fix doc: proxy connection failure"
require_pattern_in "$fix_content" "socks5://127.0.0.1:9050" "fix doc: supported proxy"
require_pattern_in "$fix_content" "host-resolver-rules" "fix doc: host resolver"
require_pattern_in "$fix_content" "EXCLUDE 127.0.0.1" "fix doc: 127.0.0.1 excluded"
require_pattern_in "$fix_content" "EXCLUDE localhost" "fix doc: localhost excluded"
require_pattern_in "$fix_content" "browser process" "fix doc: browser process"
require_pattern_in "$fix_content" "TCP connect" "fix doc: tcp probe"
require_pattern_in "$fix_content" "https://" "fix doc: https-first"
require_pattern_in "$fix_content" "no direct clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no bypass"
require_pattern_in "$fix_content" "Tor control port unused" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"

require_pattern_in "$runtime_content" 'socks5://' "runtime: socks5 proxy"
require_pattern_absent "$runtime_content" 'socks5h://' "runtime: no socks5h"
require_pattern_in "$runtime_content" 'MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1' "runtime: host resolver excludes both"
require_pattern_in "$runtime_content" 'cef_proxy_browser_process_configured' "runtime: browser process marker"
require_pattern_in "$runtime_content" 'cef_proxy_process_type' "runtime: process type log"
require_pattern_in "$runtime_content" 'cef_proxy_command_line_configured' "runtime: command line configured"
require_pattern_in "$runtime_content" 'cef_proxy_server' "runtime: proxy server log"
require_pattern_in "$runtime_content" 'cef_proxy_tcp_connectivity_ok' "runtime: tcp connectivity log"
require_pattern_in "$runtime_content" 'cef_proxy_request_context_configured' "runtime: request context log"
require_pattern_in "$runtime_content" 'probe_packaged_path_a_local_socks_reachable' "runtime: socks probe"
require_pattern_in "$runtime_content" 'apply_packaged_path_a_tor_proxy_to_command_line' "runtime: proxy apply function"
require_pattern_in "$runtime_content" 'https://' "runtime: https normalization"
require_pattern_absent "$runtime_content" 'proxy-bypass-list' "runtime: no proxy bypass list"
require_pattern_absent "$runtime_content" 'direct://' "runtime: no direct fallback"
require_pattern_absent "$runtime_content" 'socks5h://' "runtime: no socks5h scheme"

require_pattern_in "$shared_content" 'OnBeforeCommandLineProcessing' "shared app: before command line"
require_pattern_in "$shared_content" 'apply_packaged_path_a_tor_proxy_to_command_line' "shared app: proxy apply"
require_pattern_in "$shared_content" 'GetRenderProcessHandler' "shared app: render handler"

require_pattern_in "$helper_content" 'create_shared_command_line_cef_app' "helper: shared CefApp"
require_pattern_absent "$helper_content" 'CefExecuteProcess(main_args, nullptr, nullptr)' "helper: null CefApp removed"

require_pattern_in "$launcher_content" 'LTOR_TOR_SOCKS_HOST' "launcher: socks host"
require_pattern_in "$launcher_content" '127.0.0.1' "launcher: loopback"
require_pattern_in "$launcher_content" '9050' "launcher: socks port"
require_pattern_in "$launcher_content" 'ltor_probe_local_socks' "launcher: socks probe"

require_pattern_in "$prototype_content" 'v0.1.1-path-a-cef-socks-connectivity-fix-check' "prototype: socks connectivity check"

echo "PASS: v0.1.1 Path A CEF SOCKS connectivity fix wiring present"
echo "NOTE: maintainer manual validation required before upload or GitHub Release."
