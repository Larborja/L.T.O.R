#include "ltor_cef/cef_tor_readiness_gate.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_tor_readiness_gate_state_label(CefTorReadinessGateState state) {
  switch (state) {
    case CefTorReadinessGateState::Unknown:
      return "unknown";
    case CefTorReadinessGateState::NotReady:
      return "not_ready";
    case CefTorReadinessGateState::Ready:
      return "ready";
    case CefTorReadinessGateState::BlockedUntilReady:
      return "blocked_until_ready";
    case CefTorReadinessGateState::ManualValidationRequired:
      return "manual_validation_required";
  }
  return "unknown";
}

const char* cef_tor_readiness_gate_decision_label(CefTorReadinessGateDecision decision) {
  switch (decision) {
    case CefTorReadinessGateDecision::Deny:
      return "deny";
    case CefTorReadinessGateDecision::Block:
      return "block";
    case CefTorReadinessGateDecision::AllowWhenTorReady:
      return "allow_when_tor_ready";
    case CefTorReadinessGateDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefTorReadinessGateSummary build_cef_tor_readiness_gate_summary() {
  return apply_cef_tor_readiness_gate_scaffold_defaults(
      CefTorReadinessGateScaffold::locked_defaults());
}

CefTorReadinessGateSummary apply_cef_tor_readiness_gate_scaffold_defaults(
    CefTorReadinessGateSummary summary) {
  summary.cef_tor_readiness_gate_present = true;
  summary.cef_tor_readiness_gate_enforcement_mode = "locked_scaffold";
  summary.tor_readiness_gate_enabled = true;
  summary.tor_readiness_required_for_cef_proxy = true;
  summary.tor_readiness_required_for_external_browsing = true;
  summary.tor_readiness_current_state = "not_ready";
  summary.cef_proxy_apply_blocked_until_tor_ready = true;
  summary.external_navigation_blocked_until_tor_ready = true;
  summary.direct_clearnet_fallback_allowed = false;
  summary.proxy_bypass_allowed = false;
  summary.network_validation_performed = false;
  summary.manual_validation_required = true;
  summary.cef_tor_readiness_gate_handler_hook_wired = false;
  summary.placeholder_only = true;
  return summary;
}

void print_cef_tor_readiness_gate_report(std::ostream& output,
                                         const CefTorReadinessGateSummary& summary) {
  output << "\n== CEF Tor-readiness gated runtime (locked scaffold) ==\n";
  output << "  cef_tor_readiness_gate_present: "
         << (summary.cef_tor_readiness_gate_present ? "true" : "false") << '\n';
  output << "  cef_tor_readiness_gate_enforcement_mode: "
         << summary.cef_tor_readiness_gate_enforcement_mode << '\n';
  output << "  tor_readiness_gate_enabled: "
         << (summary.tor_readiness_gate_enabled ? "true" : "false") << '\n';
  output << "  tor_readiness_required_for_cef_proxy: "
         << (summary.tor_readiness_required_for_cef_proxy ? "true" : "false") << '\n';
  output << "  tor_readiness_required_for_external_browsing: "
         << (summary.tor_readiness_required_for_external_browsing ? "true" : "false") << '\n';
  output << "  tor_readiness_current_state: " << summary.tor_readiness_current_state << '\n';
  output << "  cef_proxy_apply_blocked_until_tor_ready: "
         << (summary.cef_proxy_apply_blocked_until_tor_ready ? "true" : "false") << '\n';
  output << "  external_navigation_blocked_until_tor_ready: "
         << (summary.external_navigation_blocked_until_tor_ready ? "true" : "false") << '\n';
  output << "  direct_clearnet_fallback_allowed: "
         << (summary.direct_clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  proxy_bypass_allowed: " << (summary.proxy_bypass_allowed ? "true" : "false") << '\n';
  output << "  network_validation_performed: "
         << (summary.network_validation_performed ? "true" : "false") << '\n';
  output << "  manual_validation_required: "
         << (summary.manual_validation_required ? "true" : "false") << '\n';
  output << "  cef_tor_readiness_gate_handler_hook_wired: "
         << (summary.cef_tor_readiness_gate_handler_hook_wired ? "true" : "false") << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: Tor is not launched and no connection to Tor is attempted.\n";
  output << "  Note: CEF proxy settings remain blocked until Tor readiness is verified.\n";
  output << "  Note: external browsing remains blocked until Tor readiness is verified.\n";
  output << "  Note: no clearnet fallback; proxy bypass rules remain denied.\n";
  output << "  Note: DNS/network validation deferred; manual validation required later.\n";
  output << "  Note: does not guarantee anonymity; not production ready.\n";
}

CefTorReadinessGateSummary CefTorReadinessGateScaffold::locked_defaults() {
  return apply_cef_tor_readiness_gate_scaffold_defaults(CefTorReadinessGateSummary{});
}

bool CefTorReadinessGateScaffold::blocks_runtime_unlock_by_default(
    const CefTorReadinessGateSummary& summary) {
  return summary.cef_tor_readiness_gate_present &&
         summary.cef_tor_readiness_gate_enforcement_mode == "locked_scaffold" &&
         summary.tor_readiness_gate_enabled && summary.cef_proxy_apply_blocked_until_tor_ready &&
         summary.external_navigation_blocked_until_tor_ready &&
         !summary.direct_clearnet_fallback_allowed && !summary.proxy_bypass_allowed &&
         !summary.network_validation_performed && summary.manual_validation_required &&
         !summary.cef_tor_readiness_gate_handler_hook_wired;
}

namespace {

CefTorReadinessGatePlaceholderResult make_blocked_result(
    CefTorReadinessGateState state,
    const char* reason_code,
    const char* user_safe_message) {
  CefTorReadinessGatePlaceholderResult result;
  result.state = state;
  result.decision = CefTorReadinessGateDecision::Block;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.live_apply_allowed = false;
  result.external_browsing_unlocked = false;
  result.clearnet_fallback_allowed = false;
  result.bypass_allowed = false;
  return result;
}

}  // namespace

CefTorReadinessGatePlaceholderResult
CefTorReadinessGateScaffold::evaluate_tor_readiness_gate_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorReadinessGateState::BlockedUntilReady,
      "tor_readiness_required",
      "Tor readiness is required before CEF proxy application or external browsing unlock.");
}

CefTorReadinessGatePlaceholderResult
CefTorReadinessGateScaffold::evaluate_cef_proxy_apply_gate_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorReadinessGateState::BlockedUntilReady,
      "cef_proxy_apply_blocked_until_tor_ready",
      "CEF Tor proxy settings remain planned and are not live-applied until Tor readiness.");
}

CefTorReadinessGatePlaceholderResult
CefTorReadinessGateScaffold::evaluate_external_browsing_unlock_gate_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorReadinessGateState::BlockedUntilReady,
      "external_navigation_blocked_until_tor_ready",
      "External browsing remains blocked until Tor readiness is verified.");
}

CefTorReadinessGatePlaceholderResult
CefTorReadinessGateScaffold::evaluate_direct_clearnet_fallback_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorReadinessGateState::BlockedUntilReady,
      "no_clearnet_fallback",
      "Direct clearnet fallback is denied by Tor-readiness gated runtime policy.");
}

}  // namespace ltor_cef
