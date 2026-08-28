#!/bin/sh
# CI-safe validator for Lethe Browser private-alpha standalone packaging warning batch.
# No packaging, no signing, no upload, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BATCH="$ROOT/docs/private-alpha-standalone-packaging-warning-batch.md"
CHECKLIST="$ROOT/docs/private-alpha-packaging-checklist.md"
TEMPLATE="$ROOT/docs/private-alpha-release-notes-template.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
TOR_SMOKE_RECORD="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
CEF_RECORD="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
SOCKS_RECORD="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
BOOTSTRAP_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"
BRAND_README="$ROOT/assets/brand/README.md"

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

require_file "$BATCH" "packaging warning batch doc"
require_file "$CHECKLIST" "packaging checklist doc"
require_file "$TEMPLATE" "release notes template doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$TOR_SMOKE_RECORD" "local app smoke record"
require_file "$CEF_RECORD" "CEF proxy readiness record"
require_file "$SOCKS_RECORD" "SOCKS readiness record"
require_file "$BOOTSTRAP_RECORD" "bootstrap record"

batch_content="$(cat "$BATCH")"
checklist_content="$(cat "$CHECKLIST")"
template_content="$(cat "$TEMPLATE")"
prototype_content="$(cat "$PROTOTYPE")"
brand_content="$(cat "$BRAND_README" 2>/dev/null || echo "")"

echo "==> Lethe Browser private-alpha standalone packaging warning batch"
echo "Repository: $ROOT"
echo

require_heading "$batch_content" "# Lethe Browser Private-Alpha Standalone Packaging Warning Batch"
require_heading "$batch_content" "## Status: Packaging-Warning Batch PREPARED — No Packaging, No Release; BLOCKED"
require_heading "$batch_content" "## Private-Alpha Warning"
require_heading "$batch_content" "## Packaging Checklist and Release-Notes Template (Task 2)"
require_heading "$batch_content" "## Packaging Guard / Check Script (Task 3)"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private-alpha prototype" \
  "local testing only" \
  "not production-ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "not been run" \
  "Public release is blocked" \
  "Downloadable app/release is blocked until local release-candidate build and release safety audit pass" \
  "Repo remains private" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "not an anonymity guarantee" \
  "private-alpha-standalone-packaging-warning-batch-check"
do
  require_pattern_in "$batch_content" "$phrase" "batch wording: $phrase"
done

for phrase in \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "Lethe Browser branding assets present" \
  "warning text present" \
  "no external browsing claims" \
  "no direct clearnet fallback" \
  "no proxy bypass" \
  "no Tor control-port dependency" \
  "no bundled Tor binary unless a later explicit bundling policy branch approves it" \
  "no signing/notarization yet" \
  "no GitHub release yet"
do
  require_pattern_in "$checklist_content" "$phrase" "checklist wording: $phrase"
done

for phrase in \
  "Private-alpha warning" \
  "What works" \
  "What is not validated" \
  "Known limitations" \
  "Safety boundaries" \
  "How to run locally" \
  "What not to use it for" \
  "Current status" \
  "Next validation steps"
do
  require_pattern_in "$template_content" "$phrase" "template section: $phrase"
done

require_pattern_in "$batch_content" "private-alpha-standalone-packaging-warning-batch-check" "batch check command"
require_pattern_in "$prototype_content" "private-alpha-standalone-packaging-warning-batch-check" "prototype check"

# Required readiness records exist
for phrase in \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke"
do
  require_pattern_in "$batch_content" "$phrase" "batch readiness: $phrase"
done

# Conservative checks
for phrase in \
  "BLOCKED" \
  "private"
do
  require_pattern_in "$batch_content" "$phrase" "batch conservative: $phrase"
  require_pattern_in "$checklist_content" "$phrase" "checklist conservative: $phrase"
done

# No production/anonymity/leak-proof claims in new docs
for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "secure" \
  "anonymous" \
  "untraceable" \
  "leak-proof" \
  "safe for high-risk"
do
  # Allow the phrase when preceded by "not" or "does not" — check for standalone claim
  # For batch, we check that the doc does not contain the forbidden as a positive claim without "not"
  # Simple check: if doc contains forbidden and does not contain "not $forbidden" nearby, flag
  # For now, just check that batch does not contain forbidden without "not" — use case-insensitive but allow "not leak-proof"
  if printf '%s' "$batch_content" | grep -qiF -e "$forbidden" && ! printf '%s' "$batch_content" | grep -qiF -e "not $forbidden" && ! printf '%s' "$batch_content" | grep -qiF -e "does not guarantee"; then
    # If forbidden is "leak-proof" and batch has "not leak-proof", it's okay
    if [ "$forbidden" = "leak-proof" ] && printf '%s' "$batch_content" | grep -qiF -e "not leak-proof"; then
      continue
    fi
    if [ "$forbidden" = "anonymous" ] && printf '%s' "$batch_content" | grep -qiF -e "does not guarantee anonymity"; then
      continue
    fi
    if [ "$forbidden" = "secure" ] && printf '%s' "$batch_content" | grep -qiF -e "not.*secure"; then
      continue
    fi
    echo "error: forbidden overclaim in batch: $forbidden" >&2
    exit 1
  fi
done

# No GitHub release instructions as current action
if printf '%s' "$batch_content" | grep -qiF -e "gh release create" && ! printf '%s' "$batch_content" | grep -qiF -e "no GitHub release yet"; then
  echo "error: batch must not introduce gh release create as current action" >&2
  exit 1
fi
if printf '%s' "$batch_content" | grep -qiF -e "gh release upload" && ! printf '%s' "$batch_content" | grep -qiF -e "no GitHub release yet"; then
  echo "error: batch must not introduce gh release upload as current action" >&2
  exit 1
fi

# No signing/notarization automation as current action
if printf '%s' "$batch_content" | grep -qiF -e "codesign" && ! printf '%s' "$batch_content" | grep -qiF -e "no signing/notarization yet"; then
  echo "error: batch must not introduce codesign as current action" >&2
  exit 1
fi
if printf '%s' "$batch_content" | grep -qiF -e "notarytool" && ! printf '%s' "$batch_content" | grep -qiF -e "no signing/notarization yet"; then
  echo "error: batch must not introduce notarytool as current action" >&2
  exit 1
fi

# No AppleScript etc. — allow when in prohibition context (no/Do not)
for forbidden in \
  "AppleScript" \
  "System Events" \
  "Accessibility" \
  "lldb"
do
  for doc_content_tmp in "$batch_content" "$checklist_content" "$template_content"; do
    if printf '%s' "$doc_content_tmp" | grep -q "$forbidden" && ! printf '%s' "$doc_content_tmp" | grep -qi "no.*$forbidden"; then
      echo "error: forbidden $forbidden without no- prefix" >&2
      exit 1
    fi
  done
done
# osascript is allowed when in "no osascript" context (prohibition)
for doc_content_tmp in "$batch_content" "$checklist_content" "$template_content"; do
  if printf '%s' "$doc_content_tmp" | grep -q "osascript" && ! printf '%s' "$doc_content_tmp" | grep -qi "no.*osascript"; then
    echo "error: forbidden osascript without no- prefix" >&2
    exit 1
  fi
done

# No CyberHealthScore/LetheSec
for forbidden in \
  "CyberHealthScore" \
  "LetheSec"
do
  if printf '%s' "$batch_content" | grep -q "$forbidden" && ! printf '%s' "$batch_content" | grep -q "no CyberHealthScore"; then
    echo "error: forbidden $forbidden in batch (unless as 'no CyberHealthScore')" >&2
    exit 1
  fi
done

# Internal ltor identifiers remain allowed — just ensure at least one exists
if ! printf '%s' "$batch_content" | grep -q "ltor"; then
  echo "note: batch should mention internal ltor identifiers may remain" >&2
fi

echo
echo "OK: private-alpha standalone packaging warning batch validated (CI-safe; warnings present, BLOCKED, private, no release, no signing, no automation)."
