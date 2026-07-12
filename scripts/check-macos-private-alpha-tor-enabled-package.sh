#!/bin/sh
# CI-safe validator for macOS private-alpha Tor-enabled package planning.
# Package planning is diagnostics/check-only. This check performs no signing, notarization, release
# automation, Tor launch, CEF runtime launch, proxy apply, browsing unlock, network request,
# resource fetch, or third-party binary download.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/macos-private-alpha-tor-enabled-package.md"
PACKAGE_RS="$ROOT/crates/ltor-tor/src/macos_private_alpha_tor_enabled_package.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
LOCAL_MACOS_DOC="$ROOT/docs/local-macos-alpha-package.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates macOS private-alpha Tor-enabled package planning documentation and gating.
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

require_file "$DOC" "macOS private-alpha Tor-enabled package doc"
require_file "$PACKAGE_RS" "macOS private-alpha Tor-enabled package rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
package_content="$(cat "$PACKAGE_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"
local_macos_content="$(cat "$LOCAL_MACOS_DOC")"

echo "==> L.T.O.R macOS private-alpha Tor-enabled package planning check"
echo "Repository: $ROOT"
echo

for field in \
  "macos_private_alpha_tor_enabled_package_enabled" \
  "macos_private_alpha_tor_enabled_package_diagnostics_only" \
  "macos_private_alpha_tor_enabled_package_enabled_by_default" \
  "macos_private_alpha_tor_enabled_package_state" \
  "macos_private_alpha_tor_enabled_package_decision" \
  "private_alpha_package_only" \
  "public_release_ready" \
  "manual_validation_required" \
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
  require_pattern_in "$package_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "macos_private_alpha_tor_enabled_package_scaffold_only" \
  "continue_private_alpha_packaging_planning" \
  "manual_validation_review_required" \
  "ready_for_private_alpha_local_package_manual_validation" \
  "blocked_missing_safety_review" \
  "blocked_public_release_not_ready"
do
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
  "private-alpha packaging planning only" \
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

require_pattern_in "$package_content" "plan_macos_private_alpha_tor_enabled_package" "rust plan function"
require_pattern_in "$package_content" "MacosPrivateAlphaTorEnabledPackageDiagnostics" "rust diagnostics struct"
require_pattern_in "$package_content" "plan_private_alpha_tor_runtime_safety_review" "rust upstream safety review"
require_pattern_in "$package_content" "is_macos_private_alpha_tor_enabled_package_conservative_and_inert_by_default" "rust inert check"
require_pattern_absent_in "$package_content" "attempt_macos_private_alpha_tor_enabled_package" "no live attempt function"
require_pattern_in "$session_content" "macos_private_alpha_tor_enabled_package_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "macos-private-alpha-tor-enabled-package-check" "prototype check command"
require_pattern_in "$cef_enforcement_content" "macos-private-alpha-tor-enabled-package.md" "cef enforcement cross-reference"
require_pattern_in "$local_macos_content" "macos-private-alpha-tor-enabled-package.md" "local macOS package cross-reference"

echo "OK: macOS private-alpha Tor-enabled package planning scaffold validated (CI-safe; diagnostics/check-only)."
