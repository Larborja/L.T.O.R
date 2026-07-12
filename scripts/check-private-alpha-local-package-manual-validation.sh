#!/bin/sh
# CI-safe validator for private-alpha local package manual validation.
# Manual validation is diagnostics/check-only. This check performs no signing, notarization, release
# automation, Tor launch, CEF runtime launch, proxy apply, browsing unlock, network request,
# resource fetch, or third-party binary download.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-local-package-manual-validation.md"
VALIDATION_RS="$ROOT/crates/ltor-tor/src/private_alpha_local_package_manual_validation.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
MACOS_PACKAGE_DOC="$ROOT/docs/macos-private-alpha-tor-enabled-package.md"
LOCAL_MACOS_DOC="$ROOT/docs/local-macos-alpha-package.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha local package manual-validation documentation and gating.
CI-safe: no signing, notarization, release automation, Tor launch, CEF launch, network, or downloads.

See $DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
fi

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_pattern_absent_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if printf '%s' "$content" | grep -F -e "$pattern" >/dev/null; then
    echo "error: forbidden content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "private-alpha local package manual validation doc"
require_file "$VALIDATION_RS" "private-alpha local package manual validation rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
validation_content="$(cat "$VALIDATION_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
macos_package_content="$(cat "$MACOS_PACKAGE_DOC")"
local_macos_content="$(cat "$LOCAL_MACOS_DOC")"

echo "==> L.T.O.R private-alpha local package manual validation check"
echo "Repository: $ROOT"
echo

for field in \
  "private_alpha_local_package_manual_validation_enabled" \
  "private_alpha_local_package_manual_validation_diagnostics_only" \
  "private_alpha_local_package_manual_validation_enabled_by_default" \
  "private_alpha_local_package_manual_validation_state" \
  "private_alpha_local_package_manual_validation_decision" \
  "manual_private_alpha_only" \
  "public_release_ready" \
  "manual_validation_required" \
  "macos_package_planning_required" \
  "macos_package_planning_present" \
  "safety_review_required" \
  "network_leak_manual_validation_required" \
  "signing_added" \
  "notarization_added" \
  "github_release_automation_added" \
  "tor_binary_bundled" \
  "cef_sdk_bundled" \
  "third_party_binary_download_added" \
  "network_request_performed" \
  "resource_fetch_performed" \
  "tor_process_spawned_in_ci_or_default" \
  "tor_binary_executed_in_ci_or_default" \
  "cef_runtime_launched_in_ci_or_default" \
  "cef_proxy_apply_performed_by_default" \
  "external_browsing_unlocked_by_default" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "does_not_prove_anonymity" \
  "not_production_ready" \
  "not_for_high_risk_browsing" \
  "next_step_recommendation"
do
  require_pattern_in "$validation_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "private_alpha_local_package_manual_validation_scaffold_only" \
  "continue_local_package_manual_validation" \
  "manual_validation_review_required" \
  "ready_for_private_alpha_usage_docs" \
  "blocked_missing_package_planning" \
  "blocked_missing_safety_review" \
  "blocked_public_release_not_ready"
do
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "private-alpha local package manual validation only" \
  "not a public release" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "diagnostics/check-only" \
  "CI remains network-free"
do
  require_pattern_in "$doc_content" "$safe_phrase" "doc safe wording $safe_phrase"
done

for boundary in \
  "does not sign macOS apps" \
  "does not notarize macOS apps" \
  "does not create GitHub releases" \
  "does not bundle Tor binaries" \
  "does not bundle CEF SDK files" \
  "does not fetch or download third-party binaries" \
  "does not make network requests" \
  "does not launch Tor" \
  "does not launch CEF runtime" \
  "does not apply live CEF proxy settings" \
  "does not unlock external browsing" \
  "does not add direct clearnet fallback" \
  "does not add proxy bypass rules"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$validation_content" "plan_private_alpha_local_package_manual_validation" "rust plan function"
require_pattern_in "$validation_content" "PrivateAlphaLocalPackageManualValidationDiagnostics" "rust diagnostics struct"
require_pattern_in "$validation_content" "plan_macos_private_alpha_tor_enabled_package" "rust upstream package planning"
require_pattern_in "$validation_content" "is_local_package_manual_validation_conservative_and_inert_by_default" "rust inert check"
require_pattern_absent_in "$validation_content" "attempt_private_alpha_local_package_manual_validation" "no live attempt function"
require_pattern_in "$session_content" "private_alpha_local_package_manual_validation_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "private-alpha-local-package-manual-validation-check" "prototype check command"
require_pattern_in "$cef_enforcement_content" "private-alpha-local-package-manual-validation.md" "cef enforcement cross-reference"
require_pattern_in "$macos_package_content" "private-alpha-local-package-manual-validation.md" "macos package cross-reference"
require_pattern_in "$local_macos_content" "private-alpha-local-package-manual-validation.md" "local macOS package cross-reference"

echo "OK: private-alpha local package manual validation scaffold validated (CI-safe; diagnostics/check-only)."
