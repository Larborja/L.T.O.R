#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A release blocker fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BLOCKER_DOC="$ROOT/docs/v0.1.1-path-a-release-blocker-fix.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
INSTALL_GUIDE="$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md"
BOUNDARIES="$ROOT/docs/v0.1.1-path-a-runtime-packaging-boundaries.md"
BUILD_SCRIPT="$ROOT/docs/v0.1.1-path-a-github-release-app.md"
BUILD_SH="$ROOT/scripts/build-v0.1.1-path-a-release-app.sh"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
GITHUB_CHECK="$ROOT/scripts/check-v0.1.1-path-a-github-release-app.sh"
CRASH_CHECK="$ROOT/scripts/check-v0.1.1-path-a-packaged-runtime-crash-fix.sh"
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

echo "==> Lethe Browser v0.1.1 Path A release blocker fix check"
echo "Repository: $ROOT"
echo

require_file "$BLOCKER_DOC" "blocker fix doc"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$RELEASE_NOTES" "release notes"
require_file "$INSTALL_GUIDE" "install guide"
require_file "$BOUNDARIES" "boundaries doc"
require_file "$BUILD_SCRIPT" "Path A decision doc"
require_file "$BUILD_SH" "build script"
require_file "$LAUNCHER" "launcher template"
require_file "$GITHUB_CHECK" "github release app check"
require_file "$CRASH_CHECK" "packaged runtime crash check"
require_file "$PROTOTYPE" "prototype script"

blocker_content="$(cat "$BLOCKER_DOC")"
record_content="$(cat "$ARTIFACT_RECORD")"
notes_content="$(cat "$RELEASE_NOTES")"
install_content="$(cat "$INSTALL_GUIDE")"
boundaries_content="$(cat "$BOUNDARIES")"
build_content="$(cat "$BUILD_SH")"
launcher_content="$(cat "$LAUNCHER")"
prototype_content="$(cat "$PROTOTYPE")"

require_heading "$blocker_content" "## 1. Real packaged Tor diagnosis"

require_pattern_in "$blocker_content" "runtime_planned" "blocker doc: runtime_planned diagnosis"
require_pattern_in "$blocker_content" "CFBundleIconFile" "blocker doc: icon"
require_pattern_in "$blocker_content" "NOT RUN" "blocker doc: leak tests not run"

require_pattern_in "$launcher_content" 'LTOR_APP_RESOURCES/tor/tor' "launcher: bundled tor"
require_pattern_in "$launcher_content" 'LTOR_TOR_SOCKS_HOST=127.0.0.1' "launcher: socks host"
require_pattern_in "$launcher_content" 'LTOR_TOR_SOCKS_PORT=9050' "launcher: socks port"
require_pattern_in "$launcher_content" 'unset LTOR_TOR_CONTROL_PORT' "launcher: unset control port"
require_pattern_in "$launcher_content" 'tor_spawn_attempt: true' "launcher: tor spawn log"
require_pattern_in "$launcher_content" 'ltor_update_packaged_tor_status' "launcher: status monitor"
require_pattern_in "$launcher_content" 'ltor_probe_local_socks' "launcher: socks probe"
require_pattern_in "$launcher_content" 'LTOR_CEF_STORAGE_CWD' "launcher: ephemeral start page dir"

require_pattern_in "$build_content" 'CFBundleIconFile' "build: icon plist"
require_pattern_in "$build_content" 'ltor_build_prepare_cef_start_page_helper' "build: fresh helper build"
require_pattern_in "$build_content" 'ltor_macos_adhoc_sign_tool' "build: adhoc sign tor"
require_pattern_in "$launcher_content" 'ltor_macos_adhoc_sign_tool' "launcher: adhoc sign tor"
require_pattern_in "$build_content" 'generate-lethe-browser-app-icon' "build: icon generation"
require_pattern_in "$launcher_content" 'ltor_adhoc_sign_bundled_tor' "launcher: adhoc sign tor"
require_pattern_in "$launcher_content" 'ltor_prepare_ephemeral_policy_copy' "launcher: ephemeral policy copy"
require_pattern_in "$blocker_content" "figma.com/make/rG79kbZDn1ssQRptrmjcuL" "blocker doc: figma link"
require_pattern_in "$blocker_content" "lethe-browser-app-icon-source.png" "blocker doc: icon source"

require_pattern_in "$record_content" "Tor actual start" "artifact: tor start field"
require_pattern_in "$record_content" "manual Tor pre-launch required" "artifact: tor prelaunch"
require_pattern_in "$record_content" "manual CEF pre-launch required" "artifact: cef prelaunch"
require_pattern_in "$record_content" "NOT RUN" "artifact: leak tests"
require_pattern_in "$record_content" "not uploaded" "artifact: not uploaded"
require_pattern_in "$record_content" "Lethe icon" "artifact: icon field"

final_category="$(printf '%s' "$record_content" | sed -n 's/^| Final category | `\([^`]*\)` |/\1/p' | tail -1)"
if [ -z "$final_category" ]; then
  echo "error: artifact record missing final category" >&2
  exit 1
fi

case "$final_category" in
  path_a_v0_1_1_release_candidate_ready_for_upload_review|path_a_v0_1_1_tor_ready_icon_verified_tabs_blocked_safely)
    require_pattern_in "$record_content" "manual Tor pre-launch required | **NO**" "artifact: manual tor NO"
    require_pattern_in "$record_content" "manual CEF pre-launch required | **NO**" "artifact: manual cef NO"
    require_pattern_in "$record_content" "Tor actual start attempted | **YES**" "artifact: tor start YES"
    require_pattern_in "$record_content" "Lethe icon included | **YES**" "artifact: icon YES"
    ;;
  inconclusive_path_a_v0_1_1_release_blocker_fix|fail_path_a_v0_1_1_release_blocker_fix|inconclusive_path_a_v0_1_1_tor_routed_browsing_unlock|fail_path_a_v0_1_1_tor_routed_browsing_unlock|inconclusive_path_a_v0_1_1_cef_proxy_pending_fix|fail_path_a_v0_1_1_cef_proxy_pending_fix|inconclusive_path_a_v0_1_1_proxy_connection_failed_fix|fail_path_a_v0_1_1_proxy_connection_failed_fix|inconclusive_path_a_v0_1_1_new_tab_search_navigation_fix|fail_path_a_v0_1_1_new_tab_search_navigation_fix|inconclusive_path_a_v0_1_1_search_submit_fix|fail_path_a_v0_1_1_search_submit_fix|inconclusive_path_a_v0_1_1_search_refresh_submit_fix|fail_path_a_v0_1_1_search_refresh_submit_fix|inconclusive_path_a_v0_1_1_browser_shell_navigation_fix|fail_path_a_v0_1_1_browser_shell_navigation_fix|inconclusive_path_a_v0_1_1_readiness_state_machine_fix|fail_path_a_v0_1_1_readiness_state_machine_fix|inconclusive_path_a_v0_1_1_actual_navigation_dispatch_fix|fail_path_a_v0_1_1_actual_navigation_dispatch_fix|inconclusive_path_a_v0_1_1_supported_proxy_syntax_fix|fail_path_a_v0_1_1_supported_proxy_syntax_fix|inconclusive_path_a_v0_1_1_cef_socks_connectivity_fix|fail_path_a_v0_1_1_cef_socks_connectivity_fix|inconclusive_path_a_v0_1_1_appkit_unexpected_quit_fix|fail_path_a_v0_1_1_appkit_unexpected_quit_fix|inconclusive_path_a_v0_1_1_home_search_and_new_tab_fix|fail_path_a_v0_1_1_home_search_and_new_tab_fix|path_a_v0_1_1_tor_ready_browsing_still_locked|path_a_v0_1_1_tor_proxy_ready_browsing_enabled_private_alpha)
    echo "note: final category is $final_category — pass-specific assertions skipped"
    ;;
  *)
    echo "error: unknown final category: $final_category" >&2
    exit 1
    ;;
esac

require_pattern_in "$notes_content" "unsigned" "release notes: unsigned"
require_pattern_in "$boundaries_content" "does not guarantee anonymity" "boundaries: disclaimer"
require_pattern_in "$prototype_content" "v0.1.1-path-a-release-blocker-fix-check" "prototype command"

if command -v git >/dev/null 2>&1; then
  tracked_files="$(git -C "$ROOT" ls-files 2>/dev/null || true)"
  staged_files="$(git -C "$ROOT" diff --cached --name-only 2>/dev/null || true)"
  for file_set in "$tracked_files" "$staged_files"; do
    hits="$(printf '%s\n' "$file_set" | grep -E 'build/v0\.1\.1-path-a/|Lethe-Browser-v0\.1\.1.*\.zip|\.app/|Chromium Embedded Framework|(^|/)tor$|\.pem$|\.key$|\.p12$' || true)"
    if [ -n "$hits" ]; then
      echo "error: tracked/staged artifact or secret detected:" >&2
      printf '%s\n' "$hits" >&2
      exit 1
    fi
  done
fi

echo
echo "Running packaged runtime crash check..."
"$CRASH_CHECK"

echo
echo "OK: v0.1.1 Path A release blocker fix validated (CI-safe; category=$final_category)."
