#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A packaged runtime/crash fix branch.
# No app launch, browser launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DIAGNOSIS="$ROOT/docs/v0.1.1-path-a-packaged-runtime-crash-fix.md"
RECORD="$ROOT/docs/v0.1.1-path-a-packaged-runtime-crash-record.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
BOUNDARIES="$ROOT/docs/v0.1.1-path-a-runtime-packaging-boundaries.md"
INSTALL_GUIDE="$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md"
LAUNCHER="$ROOT/scripts/templates/macos/lethe-browser-path-a-launcher.sh"
BUILD_SCRIPT="$ROOT/scripts/build-v0.1.1-path-a-release-app.sh"
GITHUB_CHECK="$ROOT/scripts/check-v0.1.1-path-a-github-release-app.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
CEF_WINDOW="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"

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
require_pattern_absent_in() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A packaged runtime/crash fix check"
echo "Repository: $ROOT"
echo

require_file "$DIAGNOSIS" "diagnosis doc"
require_file "$RECORD" "crash/runtime record"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$RELEASE_NOTES" "release notes"
require_file "$BOUNDARIES" "runtime boundaries doc"
require_file "$INSTALL_GUIDE" "install guide"
require_file "$LAUNCHER" "Path A launcher template"
require_file "$BUILD_SCRIPT" "Path A build script"
require_file "$GITHUB_CHECK" "GitHub release app check"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$CEF_WINDOW" "CEF first-window lifecycle source"

diagnosis_content="$(cat "$DIAGNOSIS")"
record_content="$(cat "$RECORD")"
artifact_content="$(cat "$ARTIFACT_RECORD")"
notes_content="$(cat "$RELEASE_NOTES")"
boundaries_content="$(cat "$BOUNDARIES")"
install_content="$(cat "$INSTALL_GUIDE")"
launcher_content="$(cat "$LAUNCHER")"
build_content="$(cat "$BUILD_SCRIPT")"
cef_window_content="$(cat "$CEF_WINDOW")"
prototype_content="$(cat "$PROTOTYPE")"

require_heading "$diagnosis_content" "## 1. Diagnosis"
require_pattern_in "$diagnosis_content" "runtime_disabled" "diagnosis: runtime_disabled"
require_pattern_in "$diagnosis_content" "OnBeforeClose" "diagnosis: OnBeforeClose"
require_pattern_in "$diagnosis_content" "NOT RUN" "diagnosis: leak tests not run"

require_pattern_in "$launcher_content" 'LTOR_APP_RESOURCES/tor/tor' "launcher: bundled tor path"
require_pattern_in "$launcher_content" 'LTOR_TOR_SOCKS_HOST=127.0.0.1' "launcher: socks host"
require_pattern_in "$launcher_content" 'LTOR_TOR_SOCKS_PORT=9050' "launcher: socks port"
require_pattern_in "$launcher_content" 'unset LTOR_TOR_CONTROL_PORT' "launcher: unset control port"
require_pattern_in "$launcher_content" 'LTOR_RUN_TOR_RUNTIME_TESTS=1' "launcher: runtime tests gate"
require_pattern_in "$launcher_content" 'LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1' "launcher: manual validation gate"
require_pattern_in "$launcher_content" 'LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1' "launcher: live spawn gate"
require_pattern_in "$launcher_content" 'LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS=1' "launcher: cef proxy gate"
require_pattern_in "$launcher_content" 'LTOR_CEF_ATTEMPT_FIRST_WINDOW=1' "launcher: first window gate"
require_pattern_in "$launcher_content" 'ltor-prepare-cef-start-page' "launcher: start page regeneration"
require_pattern_in "$launcher_content" 'manual_tor_pre_launch_required: false' "launcher: no manual tor prelaunch"

require_pattern_in "$build_content" 'ltor-default-policy.json' "build: bundled policy"
require_pattern_in "$build_content" 'ltor-prepare-cef-start-page' "build: start page helper"

require_pattern_in "$cef_window_content" 'OnBeforePopup' "cef window: OnBeforePopup wired"
require_pattern_in "$cef_window_content" 'secondary_browser_closed' "cef window: secondary close handling"
require_pattern_in "$cef_window_content" 'main_browser' "cef window: main browser tracking"

require_pattern_in "$record_content" "feature/v0.1.1-path-a-packaged-runtime-crash-fix" "record: branch"
require_pattern_in "$record_content" "Contents/Resources/tor/tor" "record: bundled tor path"
require_pattern_in "$record_content" "manual Tor pre-launch required" "record: tor prelaunch field"
require_pattern_in "$record_content" "manual CEF pre-launch required" "record: cef prelaunch field"
require_pattern_in "$record_content" "NOT RUN" "record: external tests not run"
require_pattern_in "$record_content" "no direct clearnet fallback" "record: no clearnet fallback"
require_pattern_in "$record_content" "no proxy bypass" "record: no proxy bypass"
require_pattern_in "$record_content" "GitHub Release" "record: release status"
require_pattern_in "$record_content" "upload" "record: upload status"

final_category="$(printf '%s' "$record_content" | sed -n 's/^| Final category | `\([^`]*\)` |/\1/p' | tail -1)"
if [ -z "$final_category" ]; then
  echo "error: crash record missing final category" >&2
  exit 1
fi

case "$final_category" in
  path_a_v0_1_1_packaged_runtime_stable|path_a_v0_1_1_packaged_tor_ready_tabs_blocked_safely|path_a_v0_1_1_release_candidate_ready_for_upload_review|path_a_v0_1_1_tor_ready_icon_verified_tabs_blocked_safely)
    require_pattern_in "$record_content" "manual Tor pre-launch required | **NO**" "record: manual tor NO"
    require_pattern_in "$record_content" "manual CEF pre-launch required | **NO**" "record: manual cef NO"
    require_pattern_in "$artifact_content" "manual Tor pre-launch required | **NO**" "artifact: manual tor NO"
    require_pattern_in "$artifact_content" "manual CEF pre-launch required | **NO**" "artifact: manual cef NO"
    ;;
  inconclusive_path_a_v0_1_1_packaged_runtime|fail_path_a_v0_1_1_packaged_runtime_crash|inconclusive_path_a_v0_1_1_readiness_state_machine_fix|fail_path_a_v0_1_1_readiness_state_machine_fix|inconclusive_path_a_v0_1_1_actual_navigation_dispatch_fix|fail_path_a_v0_1_1_actual_navigation_dispatch_fix|inconclusive_path_a_v0_1_1_supported_proxy_syntax_fix|fail_path_a_v0_1_1_supported_proxy_syntax_fix|inconclusive_path_a_v0_1_1_browser_shell_navigation_fix|inconclusive_path_a_v0_1_1_release_blocker_fix|inconclusive_path_a_v0_1_1_cef_socks_connectivity_fix|fail_path_a_v0_1_1_cef_socks_connectivity_fix|inconclusive_path_a_v0_1_1_appkit_unexpected_quit_fix|fail_path_a_v0_1_1_appkit_unexpected_quit_fix|inconclusive_path_a_v0_1_1_home_search_and_new_tab_fix|fail_path_a_v0_1_1_home_search_and_new_tab_fix|path_a_v0_1_1_tor_proxy_ready_browsing_enabled_private_alpha)
    echo "note: final category is $final_category — pass-specific runtime assertions skipped"
    ;;
  *)
    echo "error: unknown final category: $final_category" >&2
    exit 1
    ;;
esac

require_pattern_in "$artifact_content" "NOT RUN" "artifact: leak tests not run"
require_pattern_in "$artifact_content" "not uploaded" "artifact: not uploaded"
require_pattern_in "$notes_content" "unsigned" "release notes: unsigned"
require_pattern_in "$notes_content" "unnotarized" "release notes: unnotarized"
require_pattern_in "$boundaries_content" "does not guarantee anonymity" "boundaries: disclaimer"
require_pattern_in "$install_content" "unsigned" "install guide: unsigned"

require_pattern_in "$prototype_content" "v0.1.1-path-a-packaged-runtime-crash-fix-check" "prototype command"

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
echo "Running Path A GitHub release app check..."
"$GITHUB_CHECK"

echo
echo "OK: v0.1.1 Path A packaged runtime/crash fix validated (CI-safe; category=$final_category)."
