#!/bin/sh
# CI-safe validator for Lethe Browser private-alpha release safety audit batch.
# No network, Tor, CEF launch, signing, upload, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
AUDIT="$ROOT/docs/private-alpha-release-safety-audit-batch.md"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
PACKAGING_BATCH="$ROOT/docs/private-alpha-standalone-packaging-warning-batch.md"
RC_BATCH="$ROOT/docs/private-alpha-local-release-candidate-build-batch.md"
RC_TEMPLATE="$ROOT/docs/private-alpha-local-release-candidate-build-record-template.md"
CHECKLIST="$ROOT/docs/private-alpha-packaging-checklist.md"
NOTES_TEMPLATE="$ROOT/docs/private-alpha-release-notes-template.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
BOOTSTRAP_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"
SOCKS_RECORD="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"
CEF_RECORD="$ROOT/docs/private-alpha-cef-tor-proxy-readiness-record.md"
SMOKE_RECORD="$ROOT/docs/private-alpha-local-app-tor-proxy-smoke-record.md"
README="$ROOT/README.md"
WORKFLOW="$ROOT/.github/workflows/ci.yml"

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

require_file "$AUDIT" "release safety audit doc"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"
require_file "$PACKAGING_BATCH" "packaging warning batch"
require_file "$RC_BATCH" "RC build batch"
require_file "$RC_TEMPLATE" "RC build record template"
require_file "$CHECKLIST" "packaging checklist"
require_file "$NOTES_TEMPLATE" "release notes template"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$BOOTSTRAP_RECORD" "bootstrap record"
require_file "$SOCKS_RECORD" "SOCKS record"
require_file "$CEF_RECORD" "CEF proxy record"
require_file "$SMOKE_RECORD" "smoke record"
require_file "$README" "README"
require_file "$WORKFLOW" "CI workflow"

audit_content="$(cat "$AUDIT")"
packaging_content="$(cat "$PACKAGING_BATCH")"
rc_content="$(cat "$RC_BATCH")"
checklist_content="$(cat "$CHECKLIST")"
notes_content="$(cat "$NOTES_TEMPLATE")"
prototype_content="$(cat "$PROTOTYPE")"
readme_content="$(cat "$README")"
workflow_content="$(cat "$WORKFLOW")"

echo "==> Lethe Browser private-alpha release safety audit batch"
echo "Repository: $ROOT"
echo

require_heading "$audit_content" "# Lethe Browser Private-Alpha Release Safety Audit Batch"
require_heading "$audit_content" "## Status: Release Safety Audit PREPARED — No Release; BLOCKED"
require_heading "$audit_content" "## Release Path Audit Scope (Task 1)"
require_heading "$audit_content" "## Safety Audit Checklist"
require_heading "$audit_content" "## Release Safety Gate Scripts (Task 2)"
require_heading "$audit_content" "## Artifact and Source-Control Safety (Task 3)"
require_heading "$audit_content" "## Next Branch Decision (Task 5)"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "local testing only" \
  "unsigned" \
  "unnotarized" \
  "no GitHub release" \
  "no upload" \
  "no public repo visibility" \
  "not production ready" \
  "does not guarantee anonymity" \
  "not leak-proof" \
  "not intended for high-risk browsing" \
  "NOT RUN" \
  "NOT USED" \
  "DISABLED" \
  "pass_limited_bootstrap_observed" \
  "pass_socks_ready" \
  "pass_cef_proxy_ready" \
  "pass_local_app_tor_proxy_smoke" \
  "PREPARED" \
  "BLOCKED" \
  "private" \
  "private-alpha-release-safety-audit-batch-check" \
  "private-alpha-release-artifact-boundaries-check" \
  "feature/private-alpha-local-release-candidate-build-record"
do
  require_pattern_in "$audit_content" "$phrase" "audit wording: $phrase"
done

require_pattern_in "$prototype_content" "private-alpha-release-safety-audit-batch-check" "prototype audit check"
require_pattern_in "$prototype_content" "private-alpha-release-artifact-boundaries-check" "prototype artifact check"

# Required readiness records referenced
for record in \
  "private-alpha-tor-bootstrap-manual-run-record-3.md" \
  "private-alpha-tor-socks-readiness-record.md" \
  "private-alpha-cef-tor-proxy-readiness-record.md" \
  "private-alpha-local-app-tor-proxy-smoke-record.md" \
  "private-alpha-standalone-packaging-warning-batch.md" \
  "private-alpha-local-release-candidate-build-batch.md" \
  "private-alpha-local-release-candidate-build-record-template.md" \
  "private-alpha-release-notes-template.md" \
  "private-alpha-packaging-checklist.md"
do
  require_pattern_in "$audit_content" "$record" "audit record ref: $record"
done

require_pattern_in "$(cat "$BOOTSTRAP_RECORD")" "pass_limited_bootstrap_observed" "bootstrap record"
require_pattern_in "$(cat "$SOCKS_RECORD")" "pass_socks_ready" "SOCKS record"
require_pattern_in "$(cat "$CEF_RECORD")" "pass_cef_proxy_ready" "CEF record"
require_pattern_in "$(cat "$SMOKE_RECORD")" "pass_local_app_tor_proxy_smoke" "smoke record"
require_pattern_in "$packaging_content" "PREPARED" "packaging PREPARED"

# Conservative blocked status across key docs
for doc_content in "$audit_content" "$readme_content" "$checklist_content" "$notes_content"; do
  require_pattern_in "$doc_content" "BLOCKED" "BLOCKED in docs"
  require_pattern_in "$doc_content" "private" "private in docs"
done

# External browsing/leak NOT RUN
require_pattern_in "$audit_content" "External browsing/leak tests" "external browsing audit"
require_pattern_in "$audit_content" "NOT RUN" "NOT RUN in audit"

# No active GitHub release / upload in CI workflow
if printf '%s' "$workflow_content" | grep -qiF -e "gh release create"; then
  echo "error: CI workflow must not run gh release create" >&2
  exit 1
fi
if printf '%s' "$workflow_content" | grep -qiF -e "gh release upload"; then
  echo "error: CI workflow must not run gh release upload" >&2
  exit 1
fi

# No signing/notarization as current action in audit doc
if printf '%s' "$audit_content" | grep -qiF -e "codesign" && ! printf '%s' "$audit_content" | grep -qiF -e "no signing"; then
  echo "error: audit must not introduce codesign as current action" >&2
  exit 1
fi
if printf '%s' "$audit_content" | grep -qiF -e "notarytool" && ! printf '%s' "$audit_content" | grep -qiF -e "no notarization"; then
  echo "error: audit must not introduce notarytool as current action" >&2
  exit 1
fi

# Forbidden automation — allow prohibition context
for forbidden in AppleScript "System Events" Accessibility lldb; do
  if printf '%s' "$audit_content" | grep -q "$forbidden" && ! printf '%s' "$audit_content" | grep -qi "no.*$forbidden"; then
    echo "error: forbidden $forbidden without no- prefix in audit" >&2
    exit 1
  fi
done
if printf '%s' "$audit_content" | grep -q "osascript" && ! printf '%s' "$audit_content" | grep -qi "no.*osascript"; then
  echo "error: forbidden osascript without no- prefix in audit" >&2
  exit 1
fi

# No CyberHealthScore/LetheSec integration
for forbidden in CyberHealthScore LetheSec; do
  if printf '%s' "$audit_content" | grep -q "$forbidden"; then
    if ! printf '%s' "$audit_content" | grep -qi "no.*$forbidden"; then
      if ! printf '%s' "$audit_content" | grep -qi "No CyberHealthScore/LetheSec"; then
        echo "error: forbidden $forbidden in audit (unless prohibition)" >&2
        exit 1
      fi
    fi
  fi
done

# No positive overclaims in audit doc
for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "untraceable" \
  "leak-proof browser" \
  "production ready release" \
  "safe for high-risk browsing"
do
  if printf '%s' "$audit_content" | grep -qiF -e "$forbidden"; then
    if ! printf '%s' "$audit_content" | grep -qiF -e "not $forbidden"; then
      if ! printf '%s' "$audit_content" | grep -qiF -e "does not guarantee"; then
        echo "error: forbidden overclaim in audit: $forbidden" >&2
        exit 1
      fi
    fi
  fi
done

# Run artifact boundaries check
"$ARTIFACT_CHECK"

echo
echo "OK: private-alpha release safety audit batch validated (CI-safe; PREPARED; BLOCKED; private; no release; no signing; no upload)."
