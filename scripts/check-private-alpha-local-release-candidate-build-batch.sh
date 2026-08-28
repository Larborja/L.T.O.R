#!/bin/sh
# CI-safe validator for Lethe Browser private-alpha local RC build batch.
# No RC build, no signing, no upload, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
BATCH="$ROOT/docs/private-alpha-local-release-candidate-build-batch.md"
RECORD_TEMPLATE="$ROOT/docs/private-alpha-local-release-candidate-build-record-template.md"
CHECKLIST="$ROOT/docs/private-alpha-packaging-checklist.md"
TEMPLATE="$ROOT/docs/private-alpha-release-notes-template.md"
PACKAGING_BATCH="$ROOT/docs/private-alpha-standalone-packaging-warning-batch.md"
BRAND_DOC="$ROOT/docs/lethe-browser-brand-assets.md"
RC_BUILDER="$ROOT/scripts/build-private-alpha-local-rc.sh"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
TOR_SMOKE_RECORD="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
CEF_RECORD="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
SOCKS_RECORD="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
BOOTSTRAP_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"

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

require_file "$BATCH" "RC build batch doc"
require_file "$RECORD_TEMPLATE" "RC build record template"
require_file "$CHECKLIST" "packaging checklist"
require_file "$TEMPLATE" "release notes template"
require_file "$PACKAGING_BATCH" "packaging warning batch"
require_file "$BRAND_DOC" "brand assets doc"
require_file "$RC_BUILDER" "RC build script"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$TOR_SMOKE_RECORD" "local app smoke record"
require_file "$CEF_RECORD" "CEF proxy readiness record"
require_file "$SOCKS_RECORD" "SOCKS readiness record"
require_file "$BOOTSTRAP_RECORD" "bootstrap record"

batch_content="$(cat "$BATCH")"
record_template_content="$(cat "$RECORD_TEMPLATE")"
checklist_content="$(cat "$CHECKLIST")"
template_content="$(cat "$TEMPLATE")"
packaging_batch_content="$(cat "$PACKAGING_BATCH")"
brand_doc_content="$(cat "$BRAND_DOC")"
rc_builder_content="$(cat "$RC_BUILDER")"
prototype_content="$(cat "$PROTOTYPE")"

all_docs="$batch_content
$record_template_content
$checklist_content
$template_content
$packaging_batch_content
$brand_doc_content
$rc_builder_content"

echo "==> Lethe Browser private-alpha local release-candidate build batch"
echo "Repository: $ROOT"
echo

require_heading "$batch_content" "# Lethe Browser Private-Alpha Local Release-Candidate Build Batch"
require_heading "$batch_content" "## Status: Local RC Build Batch PREPARED — No RC Artifact on Batch Branch; BLOCKED"
require_heading "$batch_content" "## Local RC Build Scope (Task 1)"
require_heading "$batch_content" "## Local RC Build / Check Script (Task 2)"
require_heading "$batch_content" "## Optional Local Unsigned RC Artifact Path (Task 3)"
require_heading "$batch_content" "## Local RC Record / Template (Task 4)"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "local developer-machine build only" \
  "unsigned" \
  "unnotarized" \
  "not uploaded" \
  "not a GitHub release" \
  "not production-ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "PREPARED" \
  "Public release" \
  "BLOCKED" \
  "Downloadable app/release" \
  "release safety audit" \
  "private" \
  "NOT RUN" \
  "build/private-alpha-release-candidate/" \
  "private-alpha-local-release-candidate-build-batch-check" \
  "feature/private-alpha-release-safety-audit-batch"
do
  require_pattern_in "$batch_content" "$phrase" "batch wording: $phrase"
done

require_pattern_in "$batch_content" "check-lethe-browser-brand-assets.sh" "batch brand check"
require_pattern_in "$batch_content" "private-alpha-release-notes-template.md" "batch release notes"
require_pattern_in "$batch_content" "private-alpha-packaging-checklist.md" "batch checklist"
require_pattern_in "$prototype_content" "private-alpha-local-release-candidate-build-batch-check" "prototype batch check"
require_pattern_in "$rc_builder_content" "build/private-alpha-release-candidate" "RC output path"

# Readiness records referenced
for record in \
  "private-alpha-tor-bootstrap-manual-run-record-3.md" \
  "private-alpha-tor-socks-readiness-record.md" \
  "private-alpha-cef-tor-proxy-readiness-record.md" \
  "private-alpha-local-app-tor-proxy-smoke-record.md" \
  "private-alpha-standalone-packaging-warning-batch.md"
do
  require_pattern_in "$batch_content" "$record" "batch record ref: $record"
done

# No signing/notarization/GitHub release as current action
if printf '%s' "$batch_content" | grep -qiF -e "gh release create" && ! printf '%s' "$batch_content" | grep -qiF -e "no GitHub release"; then
  echo "error: batch must not introduce gh release create as current action" >&2
  exit 1
fi
if printf '%s' "$rc_builder_content" | grep -qiF -e "codesign" && ! printf '%s' "$rc_builder_content" | grep -qiF -e "no signing"; then
  echo "error: RC builder must not introduce codesign as current action" >&2
  exit 1
fi
if printf '%s' "$rc_builder_content" | grep -qiF -e "notarytool" && ! printf '%s' "$rc_builder_content" | grep -qiF -e "no notarization"; then
  echo "error: RC builder must not introduce notarytool as current action" >&2
  exit 1
fi

# Forbidden automation — allow in prohibition context
for forbidden in \
  "AppleScript" \
  "System Events" \
  "Accessibility" \
  "lldb"
do
  for doc_content_tmp in "$batch_content" "$rc_builder_content"; do
    if printf '%s' "$doc_content_tmp" | grep -q "$forbidden" && ! printf '%s' "$doc_content_tmp" | grep -qi "no.*$forbidden"; then
      echo "error: forbidden $forbidden without no- prefix" >&2
      exit 1
    fi
  done
done
for doc_content_tmp in "$batch_content" "$rc_builder_content"; do
  if printf '%s' "$doc_content_tmp" | grep -q "osascript" && ! printf '%s' "$doc_content_tmp" | grep -qi "no.*osascript"; then
    echo "error: forbidden osascript without no- prefix" >&2
    exit 1
  fi
done

# No CyberHealthScore/LetheSec integration
for forbidden in CyberHealthScore LetheSec; do
  if printf '%s' "$batch_content" | grep -q "$forbidden"; then
    if printf '%s' "$batch_content" | grep -qi "no.*$forbidden"; then
      continue
    fi
    if printf '%s' "$batch_content" | grep -qi "No CyberHealthScore/LetheSec"; then
      continue
    fi
    echo "error: forbidden $forbidden in batch (unless as prohibition)" >&2
    exit 1
  fi
done

# No Tor/CEF download or bundling policy introduced as new committed policy
if printf '%s' "$batch_content" | grep -qiF -e "download CEF" && ! printf '%s' "$batch_content" | grep -qiF -e "Does not download"; then
  echo "error: batch must not introduce CEF download policy" >&2
  exit 1
fi

# Packaging batch still PREPARED
require_pattern_in "$packaging_batch_content" "PREPARED" "packaging batch PREPARED"

echo
echo "OK: private-alpha local release-candidate build batch validated (CI-safe; PREPARED; BLOCKED; private; no release; no signing; no upload)."
