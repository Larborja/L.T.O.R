#!/bin/sh
# CI-safe validator for Tor runtime supervision plan docs and scaffold.
# No Tor spawn, network, signing, or bundled Tor binaries required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/tor-runtime-supervision-plan.md"
SUPERVISION_RS="$ROOT/crates/ltor-tor/src/supervision.rs"
DETECTION_RS="$ROOT/crates/ltor-tor/src/detection.rs"
BOOTSTRAP_READINESS_RS="$ROOT/crates/ltor-tor/src/bootstrap_readiness.rs"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
PROXY_RS="$ROOT/crates/ltor-tor/src/proxy.rs"
CEF_ENFORCEMENT_DOC="$ROOT/docs/cef-enforcement-plan.md"
CEF_PROXY_CPP="$ROOT/apps/desktop/cef/src/cef_proxy_settings.cpp"
CEF_RUNTIME_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp"
README="$ROOT/README.md"
ROADMAP="$ROOT/docs/prototype-roadmap.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates Tor runtime supervision plan documentation and scaffold boundaries.
CI-safe: no Tor, network, or spawn required.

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

require_file "$DOC" "supervision plan doc"
require_file "$SUPERVISION_RS" "supervision rust module"
require_file "$DETECTION_RS" "detection rust module"
require_file "$BOOTSTRAP_READINESS_RS" "bootstrap readiness rust module"
require_file "$PROXY_RS" "cef proxy planning rust module"
require_file "$CEF_PROXY_CPP" "cef proxy settings"
require_file "$CEF_RUNTIME_HPP" "cef browser runtime header"

doc_content="$(cat "$DOC")"
supervision_content="$(cat "$SUPERVISION_RS")"
detection_content="$(cat "$DETECTION_RS")"
bootstrap_readiness_content="$(cat "$BOOTSTRAP_READINESS_RS")"
proxy_content="$(cat "$PROXY_RS")"
cef_proxy_content="$(cat "$CEF_PROXY_CPP")"
cef_runtime_content="$(cat "$CEF_RUNTIME_HPP")"
readme_content="$(cat "$README")"
roadmap_content="$(cat "$ROADMAP")"
all_content="$doc_content
$supervision_content
$detection_content
$bootstrap_readiness_content
$proxy_content
$cef_proxy_content
$cef_runtime_content
$readme_content
$roadmap_content"

echo "==> L.T.O.R Tor runtime supervision plan check"
echo "Repository: $ROOT"
echo

for state in \
  not_configured \
  tor_binary_missing \
  tor_config_detected \
  launch_deferred \
  launching \
  bootstrap_in_progress \
  bootstrap_complete \
  failed \
  stopped
do
  require_pattern_in "$doc_content" "$state" "supervision state $state"
  require_pattern_in "$supervision_content" "$state" "rust state $state"
done

for field in \
  "tor_supervision_enabled" \
  "tor_launch_in_normal_validation" \
  "tor_binary_bundled" \
  "tor_bootstrap_verified" \
  "browsing_locked_until_tor_ready" \
  "clearnet_fallback_allowed"
do
  require_pattern_in "$doc_content" "$field" "doc diagnostic $field"
  require_pattern_in "$supervision_content" "$field" "rust diagnostic $field"
done

require_pattern_in "$doc_content" "scaffold_only" "supervision enabled scaffold_only"
require_pattern_in "$doc_content" "Tor browsing is not active yet" "tor not active yet"
require_pattern_in "$doc_content" "does not guarantee anonymity" "anonymity boundary"
require_pattern_in "$doc_content" "not production ready" "not production ready"
require_pattern_in "$doc_content" "external browsing" "external browsing boundary"
require_pattern_in "$doc_content" "No clearnet fallback" "no clearnet fallback"
require_pattern_in "$doc_content" "check-tor-runtime-supervision-plan.sh" "checker self-reference"
require_pattern_in "$doc_content" "feature/tor-runtime-supervision-plan" "doc roadmap branch"

require_pattern_in "$supervision_content" "TorSupervisionState" "supervision enum"
require_pattern_in "$supervision_content" "TorSupervisionDiagnostics" "diagnostics struct"
require_pattern_in "$supervision_content" "TorBrowsingGateDecision" "browsing gate struct"
require_pattern_in "$supervision_content" "does_not_claim_tor_browsing_active" "no tor browsing claim"

for field in \
  "tor_binary_configured" \
  "tor_binary_path_label" \
  "tor_binary_detected" \
  "tor_config_source" \
  "tor_socks_endpoint_configured" \
  "tor_control_port_configured" \
  "tor_detection_mode" \
  "tor_detection_launches_process" \
  "tor_detection_makes_network_calls" \
  "tor_browsing_enabled"
do
  require_pattern_in "$doc_content" "$field" "doc detection $field"
  require_pattern_in "$detection_content" "$field" "rust detection $field"
done

require_pattern_in "$doc_content" "passive_only" "passive detection mode"
require_pattern_in "$doc_content" "LTOR_TOR_CONTROL_PORT" "control port env"
require_pattern_in "$doc_content" "feature/tor-binary-detection-scaffold" "detection branch"
require_pattern_in "$detection_content" "detect_passive_tor_configuration" "passive detection API"
require_pattern_in "$detection_content" "does_not_launch_or_connect" "no launch or connect"
require_pattern_in "$detection_content" "TorDetectionDiagnostics" "detection struct"

for state in \
  bootstrap_not_checked \
  control_port_not_configured \
  control_connection_deferred \
  bootstrap_status_unknown \
  bootstrap_in_progress \
  bootstrap_complete \
  bootstrap_failed
do
  require_pattern_in "$doc_content" "$state" "doc bootstrap readiness $state"
  require_pattern_in "$bootstrap_readiness_content" "$state" "rust bootstrap readiness $state"
done

for field in \
  "tor_bootstrap_check_mode" \
  "tor_control_connection_attempted" \
  "tor_control_auth_attempted" \
  "tor_bootstrap_percent_label" \
  "tor_bootstrap_status_label" \
  "tor_browsing_unlocked_by_bootstrap"
do
  require_pattern_in "$doc_content" "$field" "doc bootstrap readiness $field"
  require_pattern_in "$bootstrap_readiness_content" "$field" "rust bootstrap readiness $field"
done

require_pattern_in "$doc_content" "scaffold_only" "bootstrap check mode scaffold_only"
require_pattern_in "$doc_content" "control port" "control port deferred doc"
require_pattern_in "$doc_content" "feature/tor-bootstrap-readiness-scaffold" "bootstrap readiness branch"
require_pattern_in "$bootstrap_readiness_content" "resolve_passive_bootstrap_readiness" "passive bootstrap API"
require_pattern_in "$bootstrap_readiness_content" "does_not_connect_or_verify" "no control connection"
require_pattern_in "$bootstrap_readiness_content" "TorBootstrapReadinessDiagnostics" "bootstrap readiness struct"
require_pattern_in "$supervision_content" "bootstrap_readiness" "supervision bootstrap readiness field"

for field in \
  "cef_proxy_mode" \
  "cef_proxy_scheme" \
  "cef_proxy_host_label" \
  "cef_proxy_port_label" \
  "cef_proxy_dns_mode" \
  "cef_proxy_bypass_list_policy" \
  "cef_proxy_applied_to_command_line" \
  "cef_proxy_enforcement_enabled" \
  "cef_proxy_requires_tor_bootstrap" \
  "cef_proxy_waits_for_tor_ready" \
  "cef_external_browsing_unlocked"
do
  require_pattern_in "$doc_content" "$field" "doc cef proxy $field"
  require_pattern_in "$cef_proxy_content" "$field" "cef proxy $field"
done

require_pattern_in "$doc_content" "feature/cef-tor-proxy-settings-scaffold" "cef proxy scaffold branch"
require_pattern_in "$doc_content" "not routed through Tor yet" "cef not routed claim"
require_pattern_in "$doc_content" "no_bypass_planned" "no bypass policy"
require_pattern_in "$proxy_content" "plan_cef_tor_proxy_settings" "rust cef proxy planning API"
require_pattern_in "$proxy_content" "CefTorProxyPlanningDiagnostics" "rust cef proxy planning struct"
require_pattern_in "$proxy_content" "does_not_apply_or_enable_browsing" "rust no browsing unlock"
require_pattern_in "$cef_proxy_content" "apply_cef_tor_proxy_settings_scaffold_defaults" "cef proxy scaffold defaults"
require_pattern_in "$cef_proxy_content" "not routed through Tor yet" "cef not routed note"
require_pattern_in "$cef_runtime_content" "cef_proxy_applied_to_command_line" "cef runtime proxy applied false"

require_pattern_in "$cef_proxy_content" "tor_bootstrap_status_label" "cef bootstrap status label"
require_pattern_in "$cef_proxy_content" "apply_tor_bootstrap_readiness_scaffold_defaults" "cef bootstrap readiness defaults"
require_pattern_in "$cef_proxy_content" "bootstrap readiness is scaffold only" "cef bootstrap no connection note"
require_pattern_in "$cef_runtime_content" "tor_bootstrap_check_mode" "cef runtime bootstrap check mode"
require_pattern_in "$cef_proxy_content" "scaffold_only" "cef scaffold_only"
require_pattern_in "$cef_proxy_content" "tor_detection_mode" "cef detection mode"
require_pattern_in "$cef_proxy_content" "apply_tor_detection_scaffold_defaults" "cef detection defaults"
require_pattern_in "$cef_proxy_content" "passive Tor detection does not launch" "cef no launch note"
require_pattern_in "$cef_runtime_content" "tor_detection_launches_process" "cef runtime detection launch false"
require_pattern_in "$cef_proxy_content" "scaffold_only" "cef scaffold_only"
require_pattern_in "$cef_proxy_content" "browsing_locked_until_tor_ready" "cef browsing lock"
require_pattern_in "$cef_runtime_content" "tor_supervision_state" "cef runtime supervision state"

require_pattern_in "$readme_content" "tor-runtime-supervision-plan" "README supervision doc"
require_pattern_in "$roadmap_content" "feature/tor-runtime-supervision-plan" "roadmap supervision branch"
require_pattern_in "$roadmap_content" "feature/tor-binary-detection-scaffold" "roadmap detection branch"
require_pattern_in "$roadmap_content" "feature/tor-bootstrap-readiness-scaffold" "roadmap bootstrap readiness branch"
require_pattern_in "$roadmap_content" "feature/cef-tor-proxy-settings-scaffold" "roadmap cef proxy scaffold branch"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|do not describe|do not claim|not active yet|not implemented|not wired|not production|not bundled|not launched|false|scaffold|placeholder|disabled|deferred|locked|planning only|no spawn|no clearnet|no external|assert!|Do \*\*not\*\*|must not|forbidden|avoid|without.*claim|does_not_claim|not contain|not enabled|not required'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'Do \*\*not\*\*|^- |must not|error: unsafe'
}

unsafe_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi
  for phrase in \
    'guaranteed anonymous' \
    leak-free \
    fingerprint-proof \
    'production ready' \
    'Tor browsing works' \
    'Tor browsing enabled'
  do
    if printf '%s' "$trimmed" | grep -Eqi "$phrase"; then
      if is_negated_context "$trimmed"; then
        continue
      fi
      if is_prohibited_list_context "$trimmed"; then
        continue
      fi
      echo "error: unsafe standalone claim detected ($phrase): $trimmed" >&2
      unsafe_found=1
    fi
  done
done <<EOF
$all_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: Tor runtime supervision plan validated."
echo "  supervision states: documented in Rust and docs"
echo "  passive Tor detection fields: present"
echo "  bootstrap readiness scaffold: present"
echo "  cef tor proxy settings scaffold: present"
echo "  scaffold diagnostics: present"
echo "  browsing lock / no clearnet fallback: documented"
echo "  Tor not launched in normal validation: documented"
echo "  unsafe standalone claims: none detected"
