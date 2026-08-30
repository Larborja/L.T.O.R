#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A Tor-routed browsing unlock.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
UNLOCK_DOC="$ROOT/docs/v0.1.1-path-a-tor-routed-browsing-unlock.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
INSTALL_GUIDE="$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md"
BOUNDARIES="$ROOT/docs/v0.1.1-path-a-runtime-packaging-boundaries.md"
BUILD_SH="$ROOT/scripts/build-v0.1.1-path-a-release-app.sh"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
CEF_PROXY_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
CEF_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_heading() {
  content="$1"; heading="$2"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then echo "error: missing heading: $heading" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: must not contain $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A Tor-routed browsing unlock check"
echo "Repository: $ROOT"
echo

require_file "$UNLOCK_DOC" "tor-routed browsing unlock doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$RELEASE_NOTES" "release notes"
require_file "$INSTALL_GUIDE" "install guide"
require_file "$BOUNDARIES" "boundaries doc"
require_file "$BUILD_SH" "build script"
require_file "$LAUNCHER" "launcher template"
require_file "$CEF_PROXY_CPP" "packaged path a proxy runtime"
require_file "$CEF_WINDOW_CPP" "cef browser window"
require_file "$PROTOTYPE" "prototype script"

unlock_content="$(cat "$UNLOCK_DOC")"
record_content="$(cat "$ARTIFACT_RECORD")"
notes_content="$(cat "$RELEASE_NOTES")"
install_content="$(cat "$INSTALL_GUIDE")"
launcher_content="$(cat "$LAUNCHER")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
cef_window_content="$(cat "$CEF_WINDOW_CPP")"
prototype_content="$(cat "$PROTOTYPE")"

require_heading "$unlock_content" "## 1. Diagnosis"
require_pattern_in "$unlock_content" "locked_tor_ready_pending_browsing_validation" "unlock doc: locked state"
require_pattern_in "$unlock_content" "OnBeforeBrowse" "unlock doc: navigation hook"
require_pattern_in "$unlock_content" "NOT RUN" "unlock doc: leak tests not run"
require_pattern_in "$unlock_content" "Direct clearnet fallback disabled" "unlock doc: no clearnet"

require_pattern_in "$launcher_content" 'LTOR_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK=1' "launcher: external unlock gate"
require_pattern_in "$launcher_content" 'cef_proxy_applied' "launcher: cef proxy applied field"
require_pattern_in "$launcher_content" 'cef_proxy_status' "launcher: cef proxy status field"
require_pattern_in "$launcher_content" 'ltor_status_file_proxy_unlocked' "launcher: preserve proxy unlock"

require_pattern_in "$cef_proxy_content" 'apply_packaged_path_a_tor_proxy_to_command_line' "cef: proxy apply"
require_pattern_in "$cef_proxy_content" 'socks5://' "cef: socks5 proxy"
require_pattern_absent "$cef_proxy_content" 'socks5h://' "cef: no socks5h scheme"
require_pattern_in "$cef_proxy_content" 'host-resolver-rules' "cef: host resolver rules"
require_pattern_in "$cef_proxy_content" 'finalize_packaged_path_a_proxy_unlock_if_ready' "cef: proxy unlock finalize"

require_pattern_in "$cef_window_content" 'packaged_path_a_external_browsing_allowed' "cef window: browsing allowed check"
require_pattern_in "$cef_window_content" 'popup_redirected_to_main_window' "cef window: popup redirect"

require_pattern_in "$record_content" "CEF proxy apply attempted" "artifact: cef proxy attempt"
require_pattern_in "$record_content" "CEF proxy applied" "artifact: cef proxy applied"
require_pattern_in "$record_content" "browsing enabled only after proxy-ready" "artifact: browsing after proxy"
require_pattern_in "$record_content" "NOT RUN" "artifact: leak tests"
require_pattern_in "$record_content" "not uploaded" "artifact: not uploaded"
require_pattern_in "$record_content" "Lethe icon" "artifact: icon field"

require_pattern_in "$notes_content" "unsigned" "release notes: unsigned warning"
require_pattern_in "$notes_content" "NOT RUN" "release notes: leak tests"
require_pattern_in "$install_content" "unsigned" "install guide: unsigned warning"

require_pattern_in "$prototype_content" 'v0.1.1-path-a-tor-routed-browsing-unlock-check' "prototype: unlock check command"

final_category="$(printf '%s' "$record_content" | sed -n 's/^| Final category | `\([^`]*\)` |/\1/p' | tail -1)"
if [ -z "$final_category" ]; then
  echo "error: artifact record missing final category" >&2
  exit 1
fi

case "$final_category" in
  path_a_v0_1_1_release_candidate_ready_for_upload_review|path_a_v0_1_1_tor_proxy_ready_browsing_enabled_private_alpha)
    require_pattern_in "$record_content" "CEF proxy apply attempted | **YES**" "artifact: cef proxy attempt YES"
    require_pattern_in "$record_content" "CEF proxy applied | **YES**" "artifact: cef proxy applied YES"
    require_pattern_in "$record_content" "browsing enabled only after proxy-ready | **YES**" "artifact: browsing after proxy YES"
    ;;
  inconclusive_path_a_v0_1_1_tor_routed_browsing_unlock|path_a_v0_1_1_tor_ready_browsing_still_locked)
    ;;
  *)
    ;;
esac

if git diff --cached --name-only 2>/dev/null | grep -E '\.app/|Lethe-Browser.*\.zip$|/tor$|Chromium Embedded Framework' >/dev/null 2>&1; then
  echo "error: staged generated app/zip/CEF/Tor artifacts detected" >&2
  exit 1
fi

echo "PASS: v0.1.1 Path A Tor-routed browsing unlock documentation and wiring present"
echo "Final category (artifact record): $final_category"
