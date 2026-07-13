#include "ltor_cef/cef_proxy_apply_readiness_guard.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_proxy_apply_readiness_guard_state_label(CefProxyApplyReadinessGuardState state) {
  switch (state) {
    case CefProxyApplyReadinessGuardState::NotRequested:
      return "not_requested";
    case CefProxyApplyReadinessGuardState::Planned:
      return "planned";
    case CefProxyApplyReadinessGuardState::BlockedUntilTorReady:
      return "blocked_until_tor_ready";
    case CefProxyApplyReadinessGuardState::ReadyLabelOnly:
      return "ready_label_only";
    case CefProxyApplyReadinessGuardState::ManualValidationRequired:
      return "manual_validation_required";
    case CefProxyApplyReadinessGuardState::Unknown:
      return "unknown";
  }
  return "unknown";
}

const char* cef_proxy_apply_readiness_guard_decision_label(
    CefProxyApplyReadinessGuardDecision decision) {
  switch (decision) {
    case CefProxyApplyReadinessGuardDecision::Deny:
      return "deny";
    case CefProxyApplyReadinessGuardDecision::Block:
      return "block";
    case CefProxyApplyReadinessGuardDecision::AllowOnlyWhenTorReady:
      return "allow_only_when_tor_ready";
    case CefProxyApplyReadinessGuardDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefProxyApplyReadinessGuardSummary build_cef_proxy_apply_readiness_guard_summary() {
  return apply_cef_proxy_apply_readiness_guard_scaffold_defaults(
      CefProxyApplyReadinessGuardScaffold::locked_defaults());
}

CefProxyApplyReadinessGuardSummary apply_cef_proxy_apply_readiness_guard_scaffold_defaults(
    CefProxyApplyReadinessGuardSummary summary) {
  summary.cef_proxy_apply_guard_present = true;
  summary.cef_proxy_apply_guard_enforcement_mode = "locked_scaffold";
  summary.cef_proxy_apply_guard_enabled = true;
  summary.cef_proxy_apply_requested = true;
  summary.cef_proxy_apply_live_enabled_by_default = false;
  summary.cef_proxy_apply_requires_tor_readiness = true;
  summary.cef_proxy_apply_current_state = "blocked_until_tor_ready";
  summary.cef_proxy_apply_blocked_until_tor_ready = true;
  summary.cef_proxy_apply_ready_label_only = false;
  summary.cef_proxy_apply_performed = false;
  summary.cef_proxy_apply_network_validation_performed = false;
  summary.cef_proxy_apply_unlocks_external_browsing = false;
  summary.cef_proxy_apply_direct_clearnet_fallback_allowed = false;
  summary.cef_proxy_apply_proxy_bypass_allowed = false;
  summary.cef_proxy_apply_manual_validation_required = true;
  summary.cef_proxy_apply_guard_handler_hook_wired = false;
  summary.placeholder_only = true;
  return summary;
}

void print_cef_proxy_apply_readiness_guard_report(
    std::ostream& output,
    const CefProxyApplyReadinessGuardSummary& summary) {
  output << "\n== CEF proxy-apply readiness guard (locked scaffold) ==\n";
  output << "  cef_proxy_apply_guard_present: "
         << (summary.cef_proxy_apply_guard_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_guard_enforcement_mode: "
         << summary.cef_proxy_apply_guard_enforcement_mode << '\n';
  output << "  cef_proxy_apply_guard_enabled: "
         << (summary.cef_proxy_apply_guard_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_requested: "
         << (summary.cef_proxy_apply_requested ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_live_enabled_by_default: "
         << (summary.cef_proxy_apply_live_enabled_by_default ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_requires_tor_readiness: "
         << (summary.cef_proxy_apply_requires_tor_readiness ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_current_state: " << summary.cef_proxy_apply_current_state << '\n';
  output << "  cef_proxy_apply_blocked_until_tor_ready: "
         << (summary.cef_proxy_apply_blocked_until_tor_ready ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_ready_label_only: "
         << (summary.cef_proxy_apply_ready_label_only ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_performed: "
         << (summary.cef_proxy_apply_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_network_validation_performed: "
         << (summary.cef_proxy_apply_network_validation_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_unlocks_external_browsing: "
         << (summary.cef_proxy_apply_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_direct_clearnet_fallback_allowed: "
         << (summary.cef_proxy_apply_direct_clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_proxy_bypass_allowed: "
         << (summary.cef_proxy_apply_proxy_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_manual_validation_required: "
         << (summary.cef_proxy_apply_manual_validation_required ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_guard_handler_hook_wired: "
         << (summary.cef_proxy_apply_guard_handler_hook_wired ? "true" : "false") << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: live CEF proxy settings are not applied in this scaffold.\n";
  output << "  Note: proxy apply remains blocked until Tor readiness is verified.\n";
  output << "  Note: external browsing is not unlocked by proxy apply.\n";
  output << "  Note: no clearnet fallback; proxy bypass rules remain denied.\n";
  output << "  Note: does not guarantee anonymity; manual validation required later.\n";
}

CefProxyApplyReadinessGuardSummary CefProxyApplyReadinessGuardScaffold::locked_defaults() {
  return apply_cef_proxy_apply_readiness_guard_scaffold_defaults(
      CefProxyApplyReadinessGuardSummary{});
}

bool CefProxyApplyReadinessGuardScaffold::blocks_live_proxy_apply_by_default(
    const CefProxyApplyReadinessGuardSummary& summary) {
  return summary.cef_proxy_apply_guard_present &&
         summary.cef_proxy_apply_guard_enforcement_mode == "locked_scaffold" &&
         summary.cef_proxy_apply_guard_enabled && !summary.cef_proxy_apply_live_enabled_by_default &&
         summary.cef_proxy_apply_requires_tor_readiness &&
         summary.cef_proxy_apply_blocked_until_tor_ready && !summary.cef_proxy_apply_performed &&
         !summary.cef_proxy_apply_network_validation_performed &&
         !summary.cef_proxy_apply_unlocks_external_browsing &&
         !summary.cef_proxy_apply_direct_clearnet_fallback_allowed &&
         !summary.cef_proxy_apply_proxy_bypass_allowed &&
         summary.cef_proxy_apply_manual_validation_required &&
         !summary.cef_proxy_apply_guard_handler_hook_wired;
}

namespace {

CefProxyApplyReadinessGuardPlaceholderResult make_blocked_result(
    CefProxyApplyReadinessGuardState state,
    const char* reason_code,
    const char* user_safe_message) {
  CefProxyApplyReadinessGuardPlaceholderResult result;
  result.state = state;
  result.decision = CefProxyApplyReadinessGuardDecision::Block;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.live_apply_allowed = false;
  result.external_browsing_unlocked = false;
  result.clearnet_fallback_allowed = false;
  result.bypass_allowed = false;
  result.network_validation_performed = false;
  return result;
}

}  // namespace

CefProxyApplyReadinessGuardPlaceholderResult
CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_guard_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyReadinessGuardState::BlockedUntilTorReady,
      "cef_proxy_apply_guard_blocked_by_default",
      "CEF proxy-apply readiness guard is scaffold-only; live apply blocked by default.");
}

CefProxyApplyReadinessGuardPlaceholderResult
CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_request_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyReadinessGuardState::Planned,
      "cef_proxy_apply_request_planned_only",
      "CEF proxy apply is planned only; live proxy flags are not applied.");
}

CefProxyApplyReadinessGuardPlaceholderResult
CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_tor_readiness_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyReadinessGuardState::BlockedUntilTorReady,
      "cef_proxy_apply_requires_tor_readiness",
      "CEF proxy apply requires Tor readiness; Tor is not ready by default.");
}

CefProxyApplyReadinessGuardPlaceholderResult
CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_external_unlock_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyReadinessGuardState::BlockedUntilTorReady,
      "cef_proxy_apply_external_browsing_locked",
      "CEF proxy apply does not unlock external browsing in this scaffold.");
}

CefProxyApplyReadinessGuardPlaceholderResult
CefProxyApplyReadinessGuardScaffold::evaluate_cef_proxy_apply_network_validation_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyReadinessGuardState::ManualValidationRequired,
      "cef_proxy_apply_network_validation_deferred",
      "No DNS/network/leak validation is performed by the proxy-apply guard.");
}

}  // namespace ltor_cef
