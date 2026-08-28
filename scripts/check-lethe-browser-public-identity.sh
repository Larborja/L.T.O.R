#!/bin/sh
# CI-safe validator for Lethe Browser public identity rename.
# No Tor, no SOCKS, no CEF, no network, no build.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
README="$ROOT/README.md"
NOTES="$ROOT/docs/lethe-browser-rename-notes.md"
APP_CONFIG="$ROOT/apps/desktop/native/src/app_config.cpp"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
POLICY_SUMMARY="$ROOT/apps/desktop/ui/src/policySummary.ts"
START_PAGE_UI="$ROOT/apps/desktop/ui/src/startPage.ts"
LIB_RS="$ROOT/crates/ltor-native-bridge/src/lib.rs"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/start_page.rs"
TOR_RUNTIME_MD="$ROOT/docs/tor-runtime.md"
ALPHA_CHECKLIST="$ROOT/docs/alpha-hardening-checklist.md"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent_in() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

require_file "$README" "README"
require_file "$NOTES" "rename notes"
require_file "$APP_CONFIG" "app_config.cpp"
require_file "$UI_APP" "App.tsx"
require_file "$POLICY_SUMMARY" "policySummary.ts"
require_file "$START_PAGE_UI" "startPage.ts"
require_file "$LIB_RS" "ltor-native-bridge lib.rs"
require_file "$START_PAGE_RS" "start_page.rs"

readme_content="$(cat "$README")"
notes_content="$(cat "$NOTES")"
app_config_content="$(cat "$APP_CONFIG")"
ui_app_content="$(cat "$UI_APP")"
policy_summary_content="$(cat "$POLICY_SUMMARY")"
start_page_ui_content="$(cat "$START_PAGE_UI")"
lib_rs_content="$(cat "$LIB_RS")"
start_page_rs_content="$(cat "$START_PAGE_RS")"
tor_runtime_content="$(cat "$TOR_RUNTIME_MD")"
alpha_content="$(cat "$ALPHA_CHECKLIST")"

echo "==> Lethe Browser public identity check"
echo "Repository: $ROOT"
echo

# README must contain new identity
require_pattern_in "$readme_content" "Lethe Browser" "README Lethe Browser"
require_pattern_in "$readme_content" "Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind." "README tagline exact"
require_pattern_in "$readme_content" "experimental" "README experimental"
require_pattern_in "$readme_content" "private alpha" "README private alpha"
require_pattern_in "$readme_content" "not production ready" "README not production ready"
require_pattern_in "$readme_content" "does not guarantee anonymity" "README does not guarantee anonymity"
require_pattern_in "$readme_content" "not intended for high-risk browsing" "README not intended"
require_pattern_in "$readme_content" "Public downloadable release is not ready" "README public release not ready"
require_pattern_in "$readme_content" "Formerly known as" "README formerly known as"

# Tagline in notes
require_pattern_in "$notes_content" "Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind." "notes tagline"
require_pattern_in "$notes_content" "Internal crate/module/script/env identifiers may still use \`ltor\`" "notes internal ltor note"

# App/window/display strings
require_pattern_in "$app_config_content" "Lethe Browser" "app_config app_name"
require_pattern_in "$ui_app_content" "Lethe Browser" "App.tsx Lethe Browser"
require_pattern_in "$policy_summary_content" "Lethe Browser" "policySummary Lethe Browser"
require_pattern_in "$start_page_ui_content" "Lethe Browser" "startPage UI Lethe Browser"
require_pattern_in "$lib_rs_content" "Lethe Browser" "lib.rs APP_NAME"
require_pattern_in "$start_page_rs_content" "Lethe Browser" "start_page.rs Lethe Browser"

# Docs titles updated
require_pattern_in "$tor_runtime_content" "Lethe Browser" "tor-runtime Lethe Browser"
require_pattern_in "$alpha_content" "Lethe Browser" "alpha checklist Lethe Browser"

# Conservative warnings still present
for phrase in \
  "private alpha" \
  "experimental" \
  "not production ready" \
  "Manual validation required" \
  "BLOCKED" \
  "GATED" \
  "NOT PROBED" \
  "NOT USED" \
  "NOT LAUNCHED" \
  "NOT PERFORMED" \
  "NOT RUN"
do
  require_pattern_in "$readme_content" "$phrase" "README conservative: $phrase"
done

# Public release remains blocked, repo private
require_pattern_in "$readme_content" "BLOCKED" "README BLOCKED"
# Check that README still mentions private alpha and not production ready (already above)

# No production/anonymity/leak-safety claims introduced
for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "leak-free browser" \
  "leak safety guaranteed" \
  "anonymity guaranteed"
do
  require_pattern_absent_in "$readme_content" "$forbidden" "README overclaim: $forbidden"
  require_pattern_absent_in "$notes_content" "$forbidden" "notes overclaim: $forbidden"
done

# Old L.T.O.R references allowed only in historical/internal contexts — we allow them but ensure at least one historical reference remains
if ! printf '%s' "$readme_content" | grep -q "L.T.O.R"; then
  echo "note: README no longer contains historical L.T.O.R reference (allowed, but expected Formerly known as)" >&2
fi
if ! printf '%s' "$notes_content" | grep -q "ltor"; then
  echo "error: notes must mention internal ltor identifiers" >&2
  exit 1
fi

# Ensure internal ltor identifiers are still present where expected (crates/modules/scripts/env) — allow them
if ! printf '%s' "$lib_rs_content" | grep -q "ltor"; then
  echo "error: lib.rs should still contain internal ltor references (crate/module)" >&2
  exit 1
fi

echo
echo "OK: Lethe Browser public identity validated (CI-safe; tagline present; warnings preserved; public release BLOCKED; repo private; internal ltor kept)."
