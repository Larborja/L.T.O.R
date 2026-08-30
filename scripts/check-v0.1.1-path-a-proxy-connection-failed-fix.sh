#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A proxy connection failed fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-proxy-connection-failed-fix.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
UNLOCK_DOC="$ROOT/docs/v0.1.1-path-a-tor-routed-browsing-unlock.md"
PENDING_DOC="$ROOT/docs/v0.1.1-path-a-cef-proxy-pending-fix.md"
BLOCKER_DOC="$ROOT/docs/v0.1.1-path-a-release-blocker-fix.md"
INSTALL_GUIDE="$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
CEF_PROXY_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
CEF_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
CEF_HELPER_CPP="$ROOT/apps/desktop/cef/src/cef_process_helper_mac.cc"
CEF_SHARED_APP="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/cef_start_page.rs"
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
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A proxy connection failed fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "proxy connection failed fix doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$RELEASE_NOTES" "release notes"
require_file "$UNLOCK_DOC" "tor routed browsing unlock doc"
require_file "$PENDING_DOC" "cef proxy pending fix doc"
require_file "$BLOCKER_DOC" "release blocker fix doc"
require_file "$INSTALL_GUIDE" "install/open guide"
require_file "$LAUNCHER" "launcher template"
require_file "$CEF_PROXY_CPP" "cef proxy runtime"
require_file "$CEF_WINDOW_CPP" "cef browser window"
require_file "$CEF_HELPER_CPP" "cef helper entry"
require_file "$CEF_SHARED_APP" "cef shared app"
require_file "$START_PAGE_RS" "cef start page generator"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
artifact_content="$(cat "$ARTIFACT_RECORD")"
launcher_content="$(cat "$LAUNCHER")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
cef_window_content="$(cat "$CEF_WINDOW_CPP")"
cef_helper_content="$(cat "$CEF_HELPER_CPP")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "ERR_PROXY_CONNECTION_FAILED" "fix doc: error name"
require_pattern_in "$fix_content" "proxy-bypass-list=<-loopback>" "fix doc: prior bypass flag"
require_pattern_in "$fix_content" "socks5://127.0.0.1:9050" "fix doc: proxy scheme"
require_pattern_in "$fix_content" "no clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no proxy bypass"
require_pattern_in "$fix_content" "control port unused" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "No upload" "fix doc: no upload"
require_pattern_in "$fix_content" "Manual validation required" "fix doc: manual validation"

require_pattern_in "$cef_proxy_content" 'AppendSwitchWithValue("proxy-server"' "cef: proxy-server switch"
require_pattern_absent "$cef_proxy_content" 'proxy-bypass-list' "cef: proxy-bypass-list removed"
require_pattern_in "$cef_proxy_content" 'probe_packaged_path_a_local_socks_reachable' "cef: socks probe"
require_pattern_in "$cef_proxy_content" 'browsing_unlock_allowed' "cef: browsing unlock allowed field"

require_pattern_in "$cef_helper_content" 'create_shared_command_line_cef_app' "helper: shared CefApp"
require_pattern_absent "$cef_helper_content" 'CefExecuteProcess(main_args, nullptr, nullptr)' "helper: null CefApp removed"

require_pattern_in "$cef_window_content" 'OnLoadError' "cef window: load error handler"
require_pattern_in "$cef_window_content" 'ERR_PROXY_CONNECTION_FAILED' "cef window: proxy failure handling"

require_pattern_in "$launcher_content" 'socks_reachable' "launcher: socks reachable field"
require_pattern_in "$launcher_content" 'browsing_unlock_allowed' "launcher: browsing unlock allowed"
require_pattern_in "$launcher_content" 'ltor_probe_local_socks' "launcher: socks probe"

if printf '%s' "$start_page_content" | grep -q '—'; then
  echo "error: em dash must not appear in visible start page text" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'CyberHealthScore'; then
  echo "error: CyberHealthScore must not appear in start page UI" >&2
  exit 1
fi
if printf '%s' "$start_page_content" | grep -qi 'LetheSec'; then
  echo "error: LetheSec must not appear in start page UI" >&2
  exit 1
fi

require_pattern_in "$artifact_content" "Manual validation required" "artifact record: manual validation"
require_pattern_in "$prototype_content" 'v0.1.1-path-a-proxy-connection-failed-fix-check' "prototype: proxy fix check"

echo "PASS: v0.1.1 Path A proxy connection failed fix wiring present"
