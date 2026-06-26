#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

enum class CefTorOptInLaunchCommandState {
  Disabled,
  NotConfigured,
  ExplicitOptInRequired,
  ManualValidationOnly,
  CommandPlanned,
  LaunchBlockedByDefault,
  Unknown,
};

enum class CefTorOptInLaunchCommandDecision {
  Deny,
  Block,
  AllowOnlyWithExplicitPrivateAlphaOptIn,
  AllowPrivateAlphaManualOverride,
};

const char* cef_tor_opt_in_launch_command_state_label(CefTorOptInLaunchCommandState state);

const char* cef_tor_opt_in_launch_command_decision_label(CefTorOptInLaunchCommandDecision decision);

struct CefTorOptInLaunchCommandSummary {
  bool cef_tor_opt_in_launch_command_present = true;
  std::string cef_tor_opt_in_launch_command_enforcement_mode = "locked_scaffold";
  bool tor_opt_in_launch_command_scaffold_enabled = true;
  bool tor_opt_in_launch_command_available_for_manual_validation = true;
  bool tor_opt_in_launch_command_enabled_by_default = false;
  bool tor_opt_in_launch_requires_explicit_env = true;
  bool tor_opt_in_launch_requires_binary_path = true;
  std::string tor_opt_in_launch_command_state = "launch_blocked_by_default";
  std::string tor_opt_in_launch_env_gate_label = "LTOR_RUN_TOR_RUNTIME_TESTS";
  std::string tor_opt_in_launch_binary_env_label = "LTOR_TOR_BINARY";
  bool tor_opt_in_launch_binary_bundled = false;
  bool tor_opt_in_launch_binary_path_configured = false;
  bool tor_opt_in_launch_spawn_attempted = false;
  bool tor_opt_in_launch_connect_attempted = false;
  bool tor_opt_in_launch_control_port_used = false;
  bool tor_opt_in_launch_network_validation_performed = false;
  bool tor_opt_in_launch_unlocks_external_browsing = false;
  bool tor_opt_in_launch_applies_cef_proxy = false;
  bool tor_opt_in_launch_manual_validation_only = true;
  bool cef_tor_opt_in_launch_command_handler_hook_wired = false;
  bool placeholder_only = true;
};

struct CefTorOptInLaunchCommandPlaceholderResult {
  CefTorOptInLaunchCommandState state = CefTorOptInLaunchCommandState::LaunchBlockedByDefault;
  CefTorOptInLaunchCommandDecision decision = CefTorOptInLaunchCommandDecision::Block;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool spawn_allowed = false;
  bool connect_allowed = false;
  bool external_browsing_unlocked = false;
  bool cef_proxy_apply_allowed = false;
};

CefTorOptInLaunchCommandSummary build_cef_tor_opt_in_launch_command_summary();

CefTorOptInLaunchCommandSummary apply_cef_tor_opt_in_launch_command_scaffold_defaults(
    CefTorOptInLaunchCommandSummary summary);

void print_cef_tor_opt_in_launch_command_report(std::ostream& output,
                                                const CefTorOptInLaunchCommandSummary& summary);

class CefTorOptInLaunchCommandScaffold {
 public:
  static CefTorOptInLaunchCommandSummary locked_defaults();

  static bool blocks_launch_command_by_default(const CefTorOptInLaunchCommandSummary& summary);

  static CefTorOptInLaunchCommandPlaceholderResult evaluate_tor_opt_in_launch_command_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchCommandPlaceholderResult evaluate_tor_opt_in_launch_env_gate_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchCommandPlaceholderResult evaluate_tor_opt_in_launch_binary_path_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchCommandPlaceholderResult evaluate_tor_opt_in_launch_spawn_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchCommandPlaceholderResult evaluate_tor_opt_in_launch_external_unlock_placeholder(
      const std::string& context_label = "");
};

}  // namespace ltor_cef
