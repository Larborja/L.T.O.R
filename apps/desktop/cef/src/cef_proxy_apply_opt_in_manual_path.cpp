#include "ltor_cef/cef_proxy_apply_opt_in_manual_path.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_proxy_apply_opt_in_manual_path_state_label(CefProxyApplyOptInManualPathState state) {
  switch (state) {
    case CefProxyApplyOptInManualPathState::Disabled:
      return "disabled";
    case CefProxyApplyOptInManualPathState::NotRequested:
      return "not_requested";
    case CefProxyApplyOptInManualPathState::ExplicitOptInRequired:
      return "explicit_opt_in_required";
    case CefProxyApplyOptInManualPathState::BlockedUntilTorReady:
      return "blocked_until_tor_ready";
    case CefProxyApplyOptInManualPathState::DryRunRequired:
      return "dry_run_required";
    case CefProxyApplyOptInManualPathState::ManualValidationRequired:
      return "manual_validation_required";
    case CefProxyApplyOptInManualPathState::Unknown:
      return "unknown";
  }
  return "unknown";
}

const char* cef_proxy_apply_opt_in_manual_path_decision_label(
    CefProxyApplyOptInManualPathDecision decision) {
  switch (decision) {
    case CefProxyApplyOptInManualPathDecision::Deny:
      return "deny";
    case CefProxyApplyOptInManualPathDecision::Block:
      return "block";
    case CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn:
      return "require_explicit_private_alpha_opt_in";
    case CefProxyApplyOptInManualPathDecision::AllowOnlyWhenOptedInAndTorReady:
      return "allow_only_when_opted_in_and_tor_ready";
    case CefProxyApplyOptInManualPathDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefProxyApplyOptInManualPathSummary build_cef_proxy_apply_opt_in_manual_path_summary() {
  return apply_cef_proxy_apply_opt_in_manual_path_scaffold_defaults(
      CefProxyApplyOptInManualPathScaffold::locked_defaults());
}

CefProxyApplyOptInManualPathSummary apply_cef_proxy_apply_opt_in_manual_path_scaffold_defaults(
    CefProxyApplyOptInManualPathSummary summary) {
  summary.cef_proxy_apply_opt_in_manual_path_present = true;
  summary.cef_proxy_apply_opt_in_manual_path_enforcement_mode = "locked_scaffold";
  summary.cef_proxy_apply_opt_in_manual_path_enabled = true;
  summary.cef_proxy_apply_opt_in_manual_path_enabled_by_default = false;
  summary.cef_proxy_apply_opt_in_required = true;
  summary.cef_proxy_apply_manual_validation_required = true;
  summary.cef_proxy_apply_requires_tor_readiness = true;
  summary.cef_proxy_apply_requires_dry_run_report = true;
  summary.cef_proxy_apply_current_state = "explicit_opt_in_required";
  summary.cef_proxy_apply_performed = false;
  summary.cef_proxy_apply_live_mutation_api_called = false;
  summary.cef_proxy_apply_unlocks_external_browsing = false;
  summary.cef_proxy_apply_direct_clearnet_fallback_allowed = false;
  summary.cef_proxy_apply_proxy_bypass_allowed = false;
  summary.cef_proxy_apply_network_validation_performed = false;
  summary.cef_proxy_apply_dns_leak_warning_present = true;
  summary.cef_proxy_apply_opt_in_manual_path_handler_hook_wired = false;
  summary.placeholder_only = true;
  return summary;
}

void print_cef_proxy_apply_opt_in_manual_path(std::ostream& output,
                                              const CefProxyApplyOptInManualPathSummary& summary) {
  output << "\n== CEF proxy-apply opt-in/manual path (locked scaffold) ==\n";
  output << "  cef_proxy_apply_opt_in_manual_path_present: "
         << (summary.cef_proxy_apply_opt_in_manual_path_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_enforcement_mode: "
         << summary.cef_proxy_apply_opt_in_manual_path_enforcement_mode << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_enabled: "
         << (summary.cef_proxy_apply_opt_in_manual_path_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_enabled_by_default: "
         << (summary.cef_proxy_apply_opt_in_manual_path_enabled_by_default ? "true" : "false")
         << '\n';
  output << "  cef_proxy_apply_opt_in_required: "
         << (summary.cef_proxy_apply_opt_in_required ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_manual_validation_required: "
         << (summary.cef_proxy_apply_manual_validation_required ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_requires_tor_readiness: "
         << (summary.cef_proxy_apply_requires_tor_readiness ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_requires_dry_run_report: "
         << (summary.cef_proxy_apply_requires_dry_run_report ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_current_state: " << summary.cef_proxy_apply_current_state << '\n';
  output << "  cef_proxy_apply_performed: "
         << (summary.cef_proxy_apply_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_live_mutation_api_called: "
         << (summary.cef_proxy_apply_live_mutation_api_called ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_unlocks_external_browsing: "
         << (summary.cef_proxy_apply_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_direct_clearnet_fallback_allowed: "
         << (summary.cef_proxy_apply_direct_clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_proxy_bypass_allowed: "
         << (summary.cef_proxy_apply_proxy_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_network_validation_performed: "
         << (summary.cef_proxy_apply_network_validation_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dns_leak_warning_present: "
         << (summary.cef_proxy_apply_dns_leak_warning_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_opt_in_manual_path_handler_hook_wired: "
         << (summary.cef_proxy_apply_opt_in_manual_path_handler_hook_wired ? "true" : "false")
         << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: opt-in/manual path is scaffold-only; live CEF proxy settings are not applied.\n";
  output << "  Note: explicit private-alpha opt-in and Tor readiness required before future apply.\n";
  output << "  Note: dry-run report must be reviewed first; external browsing not unlocked.\n";
  output << "  Note: no clearnet fallback; bypass list empty; DNS leak warning documented.\n";
  output << "  Note: does not guarantee anonymity; manual validation required later.\n";
}

CefProxyApplyOptInManualPathSummary CefProxyApplyOptInManualPathScaffold::locked_defaults() {
  return apply_cef_proxy_apply_opt_in_manual_path_scaffold_defaults(
      CefProxyApplyOptInManualPathSummary{});
}

bool CefProxyApplyOptInManualPathScaffold::is_disabled_and_inert_by_default(
    const CefProxyApplyOptInManualPathSummary& summary) {
  return summary.cef_proxy_apply_opt_in_manual_path_present &&
         summary.cef_proxy_apply_opt_in_manual_path_enforcement_mode == "locked_scaffold" &&
         summary.cef_proxy_apply_opt_in_manual_path_enabled &&
         !summary.cef_proxy_apply_opt_in_manual_path_enabled_by_default &&
         summary.cef_proxy_apply_opt_in_required && summary.cef_proxy_apply_requires_tor_readiness &&
         summary.cef_proxy_apply_requires_dry_run_report && !summary.cef_proxy_apply_performed &&
         !summary.cef_proxy_apply_live_mutation_api_called &&
         !summary.cef_proxy_apply_unlocks_external_browsing &&
         !summary.cef_proxy_apply_direct_clearnet_fallback_allowed &&
         !summary.cef_proxy_apply_proxy_bypass_allowed &&
         !summary.cef_proxy_apply_network_validation_performed &&
         summary.cef_proxy_apply_dns_leak_warning_present &&
         summary.cef_proxy_apply_manual_validation_required &&
         !summary.cef_proxy_apply_opt_in_manual_path_handler_hook_wired;
}

namespace {

CefProxyApplyOptInManualPathPlaceholderResult make_blocked_result(
    CefProxyApplyOptInManualPathState state,
    CefProxyApplyOptInManualPathDecision decision,
    const char* reason_code,
    const char* user_safe_message) {
  CefProxyApplyOptInManualPathPlaceholderResult result;
  result.state = state;
  result.decision = decision;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.live_apply_allowed = false;
  result.live_mutation_api_called = false;
  result.external_browsing_unlocked = false;
  result.clearnet_fallback_allowed = false;
  result.bypass_allowed = false;
  result.network_validation_performed = false;
  return result;
}

}  // namespace

CefProxyApplyOptInManualPathPlaceholderResult
CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_opt_in_manual_path_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyOptInManualPathState::ExplicitOptInRequired,
      CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn,
      "cef_proxy_apply_opt_in_manual_path_disabled_by_default",
      "CEF proxy-apply opt-in/manual path is scaffold-only and disabled by default.");
}

CefProxyApplyOptInManualPathPlaceholderResult
CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_opt_in_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyOptInManualPathState::ExplicitOptInRequired,
      CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn,
      "cef_proxy_apply_manual_opt_in_required",
      "Explicit private-alpha opt-in is required before future CEF proxy apply.");
}

CefProxyApplyOptInManualPathPlaceholderResult
CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_tor_readiness_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyOptInManualPathState::BlockedUntilTorReady,
      CefProxyApplyOptInManualPathDecision::Block,
      "cef_proxy_apply_manual_tor_readiness_required",
      "Tor readiness is required before future CEF proxy apply.");
}

CefProxyApplyOptInManualPathPlaceholderResult
CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_dry_run_required_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyOptInManualPathState::DryRunRequired,
      CefProxyApplyOptInManualPathDecision::Block,
      "cef_proxy_apply_manual_dry_run_required",
      "Dry-run report must be reviewed before future CEF proxy apply.");
}

CefProxyApplyOptInManualPathPlaceholderResult
CefProxyApplyOptInManualPathScaffold::evaluate_cef_proxy_apply_manual_live_mutation_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefProxyApplyOptInManualPathState::ManualValidationRequired,
      CefProxyApplyOptInManualPathDecision::Deny,
      "cef_proxy_apply_manual_live_mutation_denied",
      "Live CEF proxy mutation APIs are not called by the opt-in/manual path scaffold.");
}

}  // namespace ltor_cef
