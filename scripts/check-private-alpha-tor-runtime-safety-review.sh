#!/bin/sh
# CI-safe validator for private-alpha Tor runtime safety review.
# Safety review is diagnostics/check-only. This check performs no Tor launch, proxy apply,
# browsing unlock, network request, resource fetch, SOCKS probe, control-port query, leak test,
# signing, notarization, or release automation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-runtime-safety-review.md"
REVIEW_RS="$ROOT/crates/ltor-tor/src/private_alpha_tor_runtime_safety_review.rs"
SESSION_RS="$ROOT/crates/ltor-session/src/lib.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private-alpha Tor runtime safety-review documentation and gating.
CI-safe: no Tor launch, proxy apply, browsing unlock, network, leak tests, signing, or release automation.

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

require_file "$DOC" "private-alpha Tor runtime safety review doc"
require_file "$REVIEW_RS" "private-alpha Tor runtime safety review rust module"
require_file "$SESSION_RS" "ltor-session"
require_file "$PROTOTYPE" "ltor-prototype script"

doc_content="$(cat "$DOC")"
review_content="$(cat "$REVIEW_RS")"
session_content="$(cat "$SESSION_RS")"
prototype_content="$(cat "$PROTOTYPE")"
cef_enforcement_content="$(cat "$CEF_ENFORCEMENT_DOC")"

echo "==> L.T.O.R private-alpha Tor runtime safety review check"
echo "Repository: $ROOT"
echo

for field in \
  "private_alpha_tor_runtime_safety_review_enabled" \
  "private_alpha_tor_runtime_safety_review_diagnostics_only" \
  "private_alpha_tor_runtime_safety_review_enabled_by_default" \
  "private_alpha_tor_runtime_safety_review_state" \
  "private_alpha_tor_runtime_safety_review_decision" \
  "manual_private_alpha_only" \
  "tor_spawn_manual_only" \
  "tor_handle_capture_manual_only" \
  "tor_output_capture_bounded" \
  "tor_output_capture_sanitized" \
  "tor_bootstrap_readiness_diagnostic_only" \
  "tor_shutdown_cleanup_placeholder_only" \
  "cef_proxy_apply_gate_label_only" \
  "external_browsing_blocked_by_default" \
  "smoke_test_manual_only" \
  "network_leak_validation_manual_only" \
  "ci_default_runtime_inert" \
  "ci_network_free" \
  "network_request_performed" \
  "resource_fetch_performed" \
  "dns_leak_test_performed" \
  "ip_leak_test_performed" \
  "webrtc_leak_test_performed" \
  "automated_network_validation_performed" \
  "tor_process_spawned_in_ci_or_default" \
  "tor_binary_executed_in_ci_or_default" \
  "tor_control_port_used" \
  "tor_control_port_queried" \
  "tor_socks_port_probed" \
  "cef_proxy_apply_performed_by_default" \
  "cef_proxy_mutation_api_called_in_ci_or_default" \
  "external_browsing_unlocked_by_default" \
  "direct_clearnet_fallback_allowed" \
  "proxy_bypass_allowed" \
  "dns_leak_warning_present" \
  "proxy_failure_warning_present" \
  "webrtc_warning_present" \
  "public_release_ready" \
  "signing_or_notarization_added" \
  "release_automation_added" \
  "tor_binary_bundled" \
  "cef_sdk_bundled" \
  "does_not_prove_anonymity" \
  "not_production_ready" \
  "not_for_high_risk_browsing" \
  "next_step_recommendation"
do
  require_pattern_in "$review_content" "$field" "rust diagnostic $field"
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
done

for state in \
  "private_alpha_tor_runtime_safety_review_scaffold_only" \
  "continue_safety_review" \
  "manual_validation_review_required" \
  "blocked_missing_manual_validation" \
  "blocked_public_release_not_ready"
do
  require_pattern_in "$doc_content" "$state" "doc state $state"
done

for safe_phrase in \
  "experimental prototype" \
  "private alpha" \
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
  "does not make network requests" \
  "does not fetch resources" \
  "does not launch Tor" \
  "does not run automated DNS/IP/WebRTC/leak tests" \
  "does not probe SOCKS" \
  "does not query the control port" \
  "does not apply live CEF proxy settings" \
  "does not call CEF proxy mutation APIs" \
  "does not unlock external browsing" \
  "does not add signing/notarization/release automation" \
  "does not bundle Tor binaries or CEF SDK files"
do
  require_pattern_in "$doc_content" "$boundary" "doc boundary $boundary"
done

require_pattern_in "$review_content" "plan_private_alpha_tor_runtime_safety_review" "rust plan function"
require_pattern_in "$review_content" "PrivateAlphaTorRuntimeSafetyReviewDiagnostics" "rust diagnostics struct"
require_pattern_in "$review_content" "plan_private_alpha_network_leak_manual_validation" "rust upstream leak validation"
require_pattern_in "$review_content" "plan_tor_runtime_private_alpha_live_spawn_execution_implementation" "rust upstream spawn"
require_pattern_in "$review_content" "DEFAULT_PRIVATE_ALPHA_TOR_RUNTIME_SAFETY_REVIEW_DOES_NOT_PROVE_ANONYMITY" "rust does not prove anonymity"
require_pattern_in "$review_content" "is_safety_review_conservative_and_inert_by_default" "rust inertness helper"

require_pattern_absent_in "$review_content" "std::process::Command" "no Command spawn"
require_pattern_absent_in "$review_content" ".kill(" "no kill"
require_pattern_absent_in "$review_content" ".wait(" "no wait"
require_pattern_absent_in "$review_content" "127.0.0.1" "no socket connect literal"
require_pattern_absent_in "$review_content" "TcpStream" "no tcp connect"
require_pattern_absent_in "$review_content" "reqwest" "no http client"
require_pattern_absent_in "$review_content" "attempt_private_alpha_tor_runtime_safety_review" "no live attempt function"

require_pattern_in "$session_content" "private_alpha_tor_runtime_safety_review_diagnostics" "session diagnostics"
require_pattern_in "$prototype_content" "private-alpha-tor-runtime-safety-review-check" "prototype command"
require_pattern_in "$cef_enforcement_content" "feature/private-alpha-tor-runtime-safety-review" "cef enforcement branch ref"

echo "OK: private-alpha Tor runtime safety review validated."
echo "  document: present"
echo "  rust diagnostics: present"
echo "  safety review: conservative and inert by default"
echo "  session integration: present"
echo "  prototype check command: present"
echo
echo "Note: this check is CI-safe — no Tor launch, proxy apply, browsing unlock, network, leak tests, signing, or release automation."
