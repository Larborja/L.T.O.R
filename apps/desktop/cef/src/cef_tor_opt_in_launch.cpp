#include "ltor_cef/cef_tor_opt_in_launch.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_tor_opt_in_launch_state_label(CefTorOptInLaunchState state) {
  switch (state) {
    case CefTorOptInLaunchState::Disabled:
      return "disabled";
    case CefTorOptInLaunchState::NotConfigured:
      return "not_configured";
    case CefTorOptInLaunchState::OptInRequired:
      return "opt_in_required";
    case CefTorOptInLaunchState::Planned:
      return "planned";
    case CefTorOptInLaunchState::ManualValidationOnly:
      return "manual_validation_only";
    case CefTorOptInLaunchState::LaunchBlockedByDefault:
      return "launch_blocked_by_default";
    case CefTorOptInLaunchState::Unknown:
      return "unknown";
  }
  return "unknown";
}

const char* cef_tor_opt_in_launch_decision_label(CefTorOptInLaunchDecision decision) {
  switch (decision) {
    case CefTorOptInLaunchDecision::Deny:
      return "deny";
    case CefTorOptInLaunchDecision::Block:
      return "block";
    case CefTorOptInLaunchDecision::AllowOnlyWithExplicitPrivateAlphaOptIn:
      return "allow_only_with_explicit_private_alpha_opt_in";
    case CefTorOptInLaunchDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefTorOptInLaunchSummary build_cef_tor_opt_in_launch_summary() {
  return apply_cef_tor_opt_in_launch_scaffold_defaults(
      CefTorOptInLaunchScaffold::locked_defaults());
}

CefTorOptInLaunchSummary apply_cef_tor_opt_in_launch_scaffold_defaults(
    CefTorOptInLaunchSummary summary) {
  summary.cef_tor_opt_in_launch_present = true;
  summary.cef_tor_opt_in_launch_enforcement_mode = "locked_scaffold";
  summary.tor_local_launch_scaffold_enabled = true;
  summary.tor_local_launch_enabled_by_default = false;
  summary.tor_local_launch_requires_explicit_opt_in = true;
  summary.tor_local_launch_manual_validation_only = true;
  summary.tor_local_launch_state = "launch_blocked_by_default";
  summary.tor_binary_bundled = false;
  summary.tor_binary_path_configured = false;
  summary.tor_spawn_attempted = false;
  summary.tor_process_supervision_live = false;
  summary.tor_control_port_used = false;
  summary.tor_socks_port_label = "9050";
  summary.tor_control_port_label = "not_configured";
  summary.tor_launch_network_validation_performed = false;
  summary.tor_launch_unlocks_external_browsing = false;
  summary.cef_proxy_apply_after_launch = false;
  summary.cef_tor_opt_in_launch_handler_hook_wired = false;
  summary.placeholder_only = true;
  return summary;
}

void print_cef_tor_opt_in_launch_report(std::ostream& output,
                                        const CefTorOptInLaunchSummary& summary) {
  output << "\n== CEF opt-in local Tor launch (locked scaffold) ==\n";
  output << "  cef_tor_opt_in_launch_present: "
         << (summary.cef_tor_opt_in_launch_present ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_enforcement_mode: "
         << summary.cef_tor_opt_in_launch_enforcement_mode << '\n';
  output << "  tor_local_launch_scaffold_enabled: "
         << (summary.tor_local_launch_scaffold_enabled ? "true" : "false") << '\n';
  output << "  tor_local_launch_enabled_by_default: "
         << (summary.tor_local_launch_enabled_by_default ? "true" : "false") << '\n';
  output << "  tor_local_launch_requires_explicit_opt_in: "
         << (summary.tor_local_launch_requires_explicit_opt_in ? "true" : "false") << '\n';
  output << "  tor_local_launch_manual_validation_only: "
         << (summary.tor_local_launch_manual_validation_only ? "true" : "false") << '\n';
  output << "  tor_local_launch_state: " << summary.tor_local_launch_state << '\n';
  output << "  tor_binary_bundled: " << (summary.tor_binary_bundled ? "true" : "false") << '\n';
  output << "  tor_binary_path_configured: "
         << (summary.tor_binary_path_configured ? "true" : "false") << '\n';
  output << "  tor_spawn_attempted: " << (summary.tor_spawn_attempted ? "true" : "false") << '\n';
  output << "  tor_process_supervision_live: "
         << (summary.tor_process_supervision_live ? "true" : "false") << '\n';
  output << "  tor_control_port_used: " << (summary.tor_control_port_used ? "true" : "false")
         << '\n';
  output << "  tor_socks_port_label: " << summary.tor_socks_port_label << '\n';
  output << "  tor_control_port_label: " << summary.tor_control_port_label << '\n';
  output << "  tor_launch_network_validation_performed: "
         << (summary.tor_launch_network_validation_performed ? "true" : "false") << '\n';
  output << "  tor_launch_unlocks_external_browsing: "
         << (summary.tor_launch_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_after_launch: "
         << (summary.cef_proxy_apply_after_launch ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_handler_hook_wired: "
         << (summary.cef_tor_opt_in_launch_handler_hook_wired ? "true" : "false") << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: Tor is not launched by default and no Tor binary is bundled.\n";
  output << "  Note: explicit private-alpha opt-in required for future local launch validation.\n";
  output << "  Note: Tor control port is not used; no network validation in normal CI.\n";
  output << "  Note: CEF proxy settings remain blocked; external browsing remains locked.\n";
  output << "  Note: does not guarantee anonymity; manual validation required later.\n";
}

CefTorOptInLaunchSummary CefTorOptInLaunchScaffold::locked_defaults() {
  return apply_cef_tor_opt_in_launch_scaffold_defaults(CefTorOptInLaunchSummary{});
}

bool CefTorOptInLaunchScaffold::blocks_local_launch_by_default(
    const CefTorOptInLaunchSummary& summary) {
  return summary.cef_tor_opt_in_launch_present &&
         summary.cef_tor_opt_in_launch_enforcement_mode == "locked_scaffold" &&
         summary.tor_local_launch_scaffold_enabled && !summary.tor_local_launch_enabled_by_default &&
         summary.tor_local_launch_requires_explicit_opt_in && !summary.tor_spawn_attempted &&
         !summary.tor_process_supervision_live && !summary.tor_control_port_used &&
         !summary.tor_launch_network_validation_performed &&
         !summary.tor_launch_unlocks_external_browsing && !summary.cef_proxy_apply_after_launch &&
         !summary.cef_tor_opt_in_launch_handler_hook_wired;
}

namespace {

CefTorOptInLaunchPlaceholderResult make_blocked_result(
    CefTorOptInLaunchState state,
    const char* reason_code,
    const char* user_safe_message) {
  CefTorOptInLaunchPlaceholderResult result;
  result.state = state;
  result.decision = CefTorOptInLaunchDecision::Block;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.spawn_allowed = false;
  result.external_browsing_unlocked = false;
  result.cef_proxy_apply_allowed = false;
  return result;
}

}  // namespace

CefTorOptInLaunchPlaceholderResult CefTorOptInLaunchScaffold::evaluate_tor_local_launch_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchState::LaunchBlockedByDefault,
      "tor_local_launch_blocked_by_default",
      "Local Tor launch is scaffold-only and blocked by default; explicit private-alpha opt-in required.");
}

CefTorOptInLaunchPlaceholderResult CefTorOptInLaunchScaffold::evaluate_tor_binary_path_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchState::OptInRequired,
      "tor_binary_path_planning_only",
      "Tor binary path planning is passive only; no Tor binary is bundled or required by default.");
}

CefTorOptInLaunchPlaceholderResult
CefTorOptInLaunchScaffold::evaluate_tor_process_supervision_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchState::LaunchBlockedByDefault,
      "tor_process_supervision_not_live",
      "Tor process supervision is scaffold-only; no live Tor process is spawned.");
}

CefTorOptInLaunchPlaceholderResult
CefTorOptInLaunchScaffold::evaluate_tor_launch_network_validation_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchState::ManualValidationOnly,
      "tor_launch_network_validation_deferred",
      "Tor launch network validation is deferred; no DNS or network checks in normal validation.");
}

CefTorOptInLaunchPlaceholderResult
CefTorOptInLaunchScaffold::evaluate_external_browsing_unlock_after_launch_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchState::LaunchBlockedByDefault,
      "external_browsing_locked_after_launch",
      "External browsing remains blocked; Tor launch does not unlock browsing in this scaffold.");
}

}  // namespace ltor_cef
