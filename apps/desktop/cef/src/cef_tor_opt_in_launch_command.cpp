#include "ltor_cef/cef_tor_opt_in_launch_command.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_tor_opt_in_launch_command_state_label(CefTorOptInLaunchCommandState state) {
  switch (state) {
    case CefTorOptInLaunchCommandState::Disabled:
      return "disabled";
    case CefTorOptInLaunchCommandState::NotConfigured:
      return "not_configured";
    case CefTorOptInLaunchCommandState::ExplicitOptInRequired:
      return "explicit_opt_in_required";
    case CefTorOptInLaunchCommandState::ManualValidationOnly:
      return "manual_validation_only";
    case CefTorOptInLaunchCommandState::CommandPlanned:
      return "command_planned";
    case CefTorOptInLaunchCommandState::LaunchBlockedByDefault:
      return "launch_blocked_by_default";
    case CefTorOptInLaunchCommandState::Unknown:
      return "unknown";
  }
  return "unknown";
}

const char* cef_tor_opt_in_launch_command_decision_label(CefTorOptInLaunchCommandDecision decision) {
  switch (decision) {
    case CefTorOptInLaunchCommandDecision::Deny:
      return "deny";
    case CefTorOptInLaunchCommandDecision::Block:
      return "block";
    case CefTorOptInLaunchCommandDecision::AllowOnlyWithExplicitPrivateAlphaOptIn:
      return "allow_only_with_explicit_private_alpha_opt_in";
    case CefTorOptInLaunchCommandDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefTorOptInLaunchCommandSummary build_cef_tor_opt_in_launch_command_summary() {
  return apply_cef_tor_opt_in_launch_command_scaffold_defaults(
      CefTorOptInLaunchCommandScaffold::locked_defaults());
}

CefTorOptInLaunchCommandSummary apply_cef_tor_opt_in_launch_command_scaffold_defaults(
    CefTorOptInLaunchCommandSummary summary) {
  summary.cef_tor_opt_in_launch_command_present = true;
  summary.cef_tor_opt_in_launch_command_enforcement_mode = "locked_scaffold";
  summary.tor_opt_in_launch_command_scaffold_enabled = true;
  summary.tor_opt_in_launch_command_available_for_manual_validation = true;
  summary.tor_opt_in_launch_command_enabled_by_default = false;
  summary.tor_opt_in_launch_requires_explicit_env = true;
  summary.tor_opt_in_launch_requires_binary_path = true;
  summary.tor_opt_in_launch_command_state = "launch_blocked_by_default";
  summary.tor_opt_in_launch_env_gate_label = "LTOR_RUN_TOR_RUNTIME_TESTS";
  summary.tor_opt_in_launch_binary_env_label = "LTOR_TOR_BINARY";
  summary.tor_opt_in_launch_binary_bundled = false;
  summary.tor_opt_in_launch_binary_path_configured = false;
  summary.tor_opt_in_launch_spawn_attempted = false;
  summary.tor_opt_in_launch_connect_attempted = false;
  summary.tor_opt_in_launch_control_port_used = false;
  summary.tor_opt_in_launch_network_validation_performed = false;
  summary.tor_opt_in_launch_unlocks_external_browsing = false;
  summary.tor_opt_in_launch_applies_cef_proxy = false;
  summary.tor_opt_in_launch_manual_validation_only = true;
  summary.cef_tor_opt_in_launch_command_handler_hook_wired = false;
  summary.placeholder_only = true;
  return summary;
}

void print_cef_tor_opt_in_launch_command_report(std::ostream& output,
                                                const CefTorOptInLaunchCommandSummary& summary) {
  output << "\n== CEF opt-in Tor launch command (locked scaffold) ==\n";
  output << "  cef_tor_opt_in_launch_command_present: "
         << (summary.cef_tor_opt_in_launch_command_present ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_command_enforcement_mode: "
         << summary.cef_tor_opt_in_launch_command_enforcement_mode << '\n';
  output << "  tor_opt_in_launch_command_scaffold_enabled: "
         << (summary.tor_opt_in_launch_command_scaffold_enabled ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_command_available_for_manual_validation: "
         << (summary.tor_opt_in_launch_command_available_for_manual_validation ? "true" : "false")
         << '\n';
  output << "  tor_opt_in_launch_command_enabled_by_default: "
         << (summary.tor_opt_in_launch_command_enabled_by_default ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_requires_explicit_env: "
         << (summary.tor_opt_in_launch_requires_explicit_env ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_requires_binary_path: "
         << (summary.tor_opt_in_launch_requires_binary_path ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_command_state: " << summary.tor_opt_in_launch_command_state
         << '\n';
  output << "  tor_opt_in_launch_env_gate_label: " << summary.tor_opt_in_launch_env_gate_label
         << '\n';
  output << "  tor_opt_in_launch_binary_env_label: " << summary.tor_opt_in_launch_binary_env_label
         << '\n';
  output << "  tor_opt_in_launch_binary_bundled: "
         << (summary.tor_opt_in_launch_binary_bundled ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_binary_path_configured: "
         << (summary.tor_opt_in_launch_binary_path_configured ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_spawn_attempted: "
         << (summary.tor_opt_in_launch_spawn_attempted ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_connect_attempted: "
         << (summary.tor_opt_in_launch_connect_attempted ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_control_port_used: "
         << (summary.tor_opt_in_launch_control_port_used ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_network_validation_performed: "
         << (summary.tor_opt_in_launch_network_validation_performed ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_unlocks_external_browsing: "
         << (summary.tor_opt_in_launch_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_applies_cef_proxy: "
         << (summary.tor_opt_in_launch_applies_cef_proxy ? "true" : "false") << '\n';
  output << "  tor_opt_in_launch_manual_validation_only: "
         << (summary.tor_opt_in_launch_manual_validation_only ? "true" : "false") << '\n';
  output << "  cef_tor_opt_in_launch_command_handler_hook_wired: "
         << (summary.cef_tor_opt_in_launch_command_handler_hook_wired ? "true" : "false") << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: Tor launch command is planning/check only; no Tor spawn by default.\n";
  output << "  Note: requires explicit private-alpha env opt-in for future manual validation.\n";
  output << "  Note: CEF proxy settings remain blocked; external browsing remains locked.\n";
  output << "  Note: does not guarantee anonymity; manual validation required later.\n";
}

CefTorOptInLaunchCommandSummary CefTorOptInLaunchCommandScaffold::locked_defaults() {
  return apply_cef_tor_opt_in_launch_command_scaffold_defaults(CefTorOptInLaunchCommandSummary{});
}

bool CefTorOptInLaunchCommandScaffold::blocks_launch_command_by_default(
    const CefTorOptInLaunchCommandSummary& summary) {
  return summary.cef_tor_opt_in_launch_command_present &&
         summary.cef_tor_opt_in_launch_command_enforcement_mode == "locked_scaffold" &&
         summary.tor_opt_in_launch_command_scaffold_enabled &&
         !summary.tor_opt_in_launch_command_enabled_by_default &&
         summary.tor_opt_in_launch_requires_explicit_env && !summary.tor_opt_in_launch_spawn_attempted &&
         !summary.tor_opt_in_launch_connect_attempted && !summary.tor_opt_in_launch_control_port_used &&
         !summary.tor_opt_in_launch_network_validation_performed &&
         !summary.tor_opt_in_launch_unlocks_external_browsing &&
         !summary.tor_opt_in_launch_applies_cef_proxy && summary.tor_opt_in_launch_manual_validation_only &&
         !summary.cef_tor_opt_in_launch_command_handler_hook_wired;
}

namespace {

CefTorOptInLaunchCommandPlaceholderResult make_blocked_result(
    CefTorOptInLaunchCommandState state,
    const char* reason_code,
    const char* user_safe_message) {
  CefTorOptInLaunchCommandPlaceholderResult result;
  result.state = state;
  result.decision = CefTorOptInLaunchCommandDecision::Block;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.spawn_allowed = false;
  result.connect_allowed = false;
  result.external_browsing_unlocked = false;
  result.cef_proxy_apply_allowed = false;
  return result;
}

}  // namespace

CefTorOptInLaunchCommandPlaceholderResult
CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_command_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchCommandState::LaunchBlockedByDefault,
      "tor_opt_in_launch_command_blocked_by_default",
      "Explicit opt-in Tor launch command is scaffold-only and blocked by default.");
}

CefTorOptInLaunchCommandPlaceholderResult
CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_env_gate_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchCommandState::ExplicitOptInRequired,
      "tor_opt_in_launch_env_gate_required",
      "Tor launch command requires explicit private-alpha env opt-in; not enabled by default.");
}

CefTorOptInLaunchCommandPlaceholderResult
CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_binary_path_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchCommandState::ExplicitOptInRequired,
      "tor_opt_in_launch_binary_path_planning_only",
      "Tor binary path is planning-only; no Tor binary is bundled or required by default.");
}

CefTorOptInLaunchCommandPlaceholderResult
CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_spawn_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchCommandState::LaunchBlockedByDefault,
      "tor_opt_in_launch_spawn_not_attempted",
      "Tor launch command does not spawn Tor in CI or default runtime.");
}

CefTorOptInLaunchCommandPlaceholderResult
CefTorOptInLaunchCommandScaffold::evaluate_tor_opt_in_launch_external_unlock_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorOptInLaunchCommandState::LaunchBlockedByDefault,
      "tor_opt_in_launch_external_browsing_locked",
      "Tor launch command does not unlock external browsing in this scaffold.");
}

}  // namespace ltor_cef
