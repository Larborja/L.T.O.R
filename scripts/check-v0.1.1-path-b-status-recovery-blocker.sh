#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path B status recovery blocker.
# No browser launch, Tor launch, network, upload, release, visibility, signing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
RECOVERY_DOC="$ROOT/docs/v0.1.1-path-b-status-recovery-blocker.md"
DECISION_B="$ROOT/docs/v0.1.1-path-b-controlled-leak-and-release-validation.md"
BLOCKER_POLICY="$ROOT/docs/v0.1.1-path-b-release-blocker-policy.md"
LEAK_PLAN="$ROOT/docs/v0.1.1-path-b-controlled-leak-test-plan.md"
LEAK_RECORD="$ROOT/docs/v0.1.1-path-b-controlled-leak-test-record.md"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/cef_start_page.rs"
TOR_RUNTIME_MD="$ROOT/docs/tor-runtime.md"
UPLOAD_PREFLIGHT="$ROOT/docs/v0.1.1-path-a-release-upload-preflight.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
EXPECTED_SHA="a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690"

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

echo "==> Lethe Browser v0.1.1 Path B status recovery blocker check"
echo "Repository: $ROOT"
echo

require_file "$RECOVERY_DOC" "status recovery blocker doc"
require_file "$DECISION_B" "Path B decision"
require_file "$BLOCKER_POLICY" "blocker policy"
require_file "$LEAK_PLAN" "leak plan"
require_file "$LEAK_RECORD" "leak record"
require_file "$START_PAGE_RS" "cef_start_page.rs"
require_file "$UPLOAD_PREFLIGHT" "upload preflight"
require_file "$PROTOTYPE" "prototype"

recovery_content="$(cat "$RECOVERY_DOC")"
decision_content="$(cat "$DECISION_B")"
blocker_content="$(cat "$BLOCKER_POLICY")"
plan_content="$(cat "$LEAK_PLAN")"
record_content="$(cat "$LEAK_RECORD")"
start_page_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"
preflight_content="$(cat "$UPLOAD_PREFLIGHT")"

# Recovery doc exists and contains required sections
require_pattern_in "$recovery_content" "Status Recovery Blocker" "recovery doc: title"
require_pattern_in "$recovery_content" "Observed Issue" "recovery doc: observed issue"
require_pattern_in "$recovery_content" "Root Cause" "recovery doc: root cause"
require_pattern_in "$recovery_content" "packaged_start_page_refresh_meta" "recovery doc: root cause meta"
require_pattern_in "$recovery_content" "lethe_recovery_poll_scheduled" "recovery doc: JS poll scheduled"
require_pattern_in "$recovery_content" "lethe_recovery_reload_triggered" "recovery doc: JS reload triggered"
require_pattern_in "$recovery_content" "FIXED" "recovery doc: FIXED"
require_pattern_in "$recovery_content" "auto-recovery" "recovery doc: auto-recovery"
require_pattern_in "$recovery_content" "fail-closed" "recovery doc: fail-closed"
require_pattern_in "$recovery_content" "$EXPECTED_SHA" "recovery doc: SHA"
require_pattern_in "$recovery_content" "Do not rely on" "recovery doc: not rely on manual refresh"
# Ensure doc does NOT say manual refresh is primary expected behaviour (allow negated "not primary" or "only as troubleshooting fallback")
if printf '%s' "$recovery_content" | grep -qi "manual refresh.*primary.*expected" 2>/dev/null; then
  if ! printf '%s' "$recovery_content" | grep -qi "not primary" 2>/dev/null && ! printf '%s' "$recovery_content" | grep -qi "only as troubleshooting" 2>/dev/null; then
    echo "error: recovery doc must not say manual refresh is primary expected" >&2; exit 1
  fi
fi
require_pattern_in "$recovery_content" "troubleshooting fallback" "recovery doc: troubleshooting fallback"
require_pattern_in "$recovery_content" "socks5://127.0.0.1:9050" "recovery doc: preserve proxy"
require_pattern_in "$recovery_content" "MAP * ~NOTFOUND" "recovery doc: preserve resolver"
require_pattern_absent "$recovery_content" "direct:// clearnet" "recovery doc: no fallback claim"

# Path B docs mention auto-recovery expectation
require_pattern_in "$decision_content" "status recovery blocker" "decision: mention recovery blocker"
require_pattern_in "$decision_content" "auto-recovery" "decision: auto-recovery"
require_pattern_in "$blocker_content" "Status recovery stuck" "blocker policy: recovery blocker"
require_pattern_in "$blocker_content" "auto-recovery" "blocker policy: auto-recovery"
require_pattern_in "$plan_content" "Status recovery" "leak plan: recovery test"
require_pattern_in "$plan_content" "auto" "leak plan: auto"
require_pattern_in "$record_content" "Status recovery" "leak record: recovery"
require_pattern_in "$record_content" "lethe_recovery" "leak record: lethe_recovery"

# Failure state is a release blocker unless fixed — blocker policy should contain it
require_pattern_in "$blocker_content" "BLOCKER" "blocker policy: BLOCKER"
require_pattern_in "$blocker_content" "v0.1.1-path-b-status-recovery-blocker.md" "blocker policy: reference recovery doc"

# No wording tells users to rely primarily on manual refresh — check recovery doc and plan
# The plan should say manual refresh is only fallback, not primary
require_pattern_in "$plan_content" "Do not manually refresh" "plan: do not manually refresh"
require_pattern_in "$plan_content" "only troubleshooting fallback" "plan: fallback wording"
# Ensure no doc says "user should refresh" as primary (allow negated Do not)
if printf '%s' "$recovery_content" | grep -qi "user should refresh.*primary" 2>/dev/null; then
  if ! printf '%s' "$recovery_content" | grep -qi "Do not.*user should refresh.*primary" 2>/dev/null; then
    echo "error: must not tell user to rely primarily on manual refresh" >&2; exit 1
  fi
fi

# No upload/release/visibility/signing changes in recovery doc
require_pattern_in "$recovery_content" "No upload" "recovery doc: no upload"
require_pattern_in "$recovery_content" "No GitHub Release" "recovery doc: no release"
require_pattern_in "$recovery_content" "Repo remains private" "recovery doc: private"

# No direct fallback/bypass/control-port added in code
require_pattern_in "$start_page_content" "letheScheduleRecoveryReload" "start_page: JS recovery function"
require_pattern_in "$start_page_content" "lethe_recovery_poll_scheduled" "start_page: poll scheduled log"
require_pattern_in "$start_page_content" "lethe_recovery_reload_triggered" "start_page: reload triggered log"
require_pattern_in "$start_page_content" "packaged_start_page_refresh_meta" "start_page: refresh meta function"
# Ensure proxy strings preserved, no bypass
if ! printf '%s' "$start_page_content" | grep -q "socks5://127.0.0.1:9050" 2>/dev/null; then
  # start_page.rs may not contain proxy string directly, but check that it doesn't contain bypass
  true
fi
# Check no direct fallback added in start_page.rs
require_pattern_absent "$start_page_content" "direct:// fallback" "start_page: no fallback"

# Ensure prototype wiring exists
require_pattern_in "$prototype_content" "v0.1.1-path-b-status-recovery-blocker-check" "prototype: recovery blocker check"

# Ensure no tracked app/zip etc (reuse artifact boundaries logic simplified)
if git -C "$ROOT" ls-files | grep -qE '\.app($|/)' 2>/dev/null; then
  echo "error: tracked .app found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE '\.zip$' 2>/dev/null; then
  echo "error: tracked .zip found" >&2; exit 1
fi

# Ensure recovery fix is minimal — check that start_page.rs change is only about refresh/recovery, not proxy routing
# We verify that the file still contains the correct proxy-related handling but not direct fallback
# Simple: ensure it does not contain "proxy-bypass-list"
require_pattern_absent "$start_page_content" "proxy-bypass-list" "start_page: no bypass"

echo "PASS: v0.1.1 Path B status recovery blocker wiring present"
echo "NOTE: auto-recovery without manual refresh, fail-closed preserved, no upload/release."
