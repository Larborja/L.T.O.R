#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Opt-in local Tor launch lifecycle state for CEF scaffolding (not live enforcement).
enum class CefTorOptInLaunchState {
  Disabled,
  NotConfigured,
  OptInRequired,
  Planned,
  ManualValidationOnly,
  LaunchBlockedByDefault,
  Unknown,
};

/// Opt-in local Tor launch decision for placeholder evaluation.
enum class CefTorOptInLaunchDecision {
  Deny,
  Block,
  AllowOnlyWithExplicitPrivateAlphaOptIn,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_tor_opt_in_launch_state_label(CefTorOptInLaunchState state);

const char* cef_tor_opt_in_launch_decision_label(CefTorOptInLaunchDecision decision);

/// Locked opt-in local Tor launch diagnostics (not wired to live Tor spawn).
struct CefTorOptInLaunchSummary {
  bool cef_tor_opt_in_launch_present = true;
  std::string cef_tor_opt_in_launch_enforcement_mode = "locked_scaffold";
  bool tor_local_launch_scaffold_enabled = true;
  bool tor_local_launch_enabled_by_default = false;
  bool tor_local_launch_requires_explicit_opt_in = true;
  bool tor_local_launch_manual_validation_only = true;
  std::string tor_local_launch_state = "launch_blocked_by_default";
  bool tor_binary_bundled = false;
  bool tor_binary_path_configured = false;
  bool tor_spawn_attempted = false;
  bool tor_process_supervision_live = false;
  bool tor_control_port_used = false;
  std::string tor_socks_port_label = "9050";
  std::string tor_control_port_label = "not_configured";
  bool tor_launch_network_validation_performed = false;
  bool tor_launch_unlocks_external_browsing = false;
  bool cef_proxy_apply_after_launch = false;
  bool cef_tor_opt_in_launch_handler_hook_wired = false;
  bool placeholder_only = true;
};

/// Result from placeholder opt-in local Tor launch evaluation.
struct CefTorOptInLaunchPlaceholderResult {
  CefTorOptInLaunchState state = CefTorOptInLaunchState::LaunchBlockedByDefault;
  CefTorOptInLaunchDecision decision = CefTorOptInLaunchDecision::Block;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool spawn_allowed = false;
  bool external_browsing_unlocked = false;
  bool cef_proxy_apply_allowed = false;
};

CefTorOptInLaunchSummary build_cef_tor_opt_in_launch_summary();

CefTorOptInLaunchSummary apply_cef_tor_opt_in_launch_scaffold_defaults(
    CefTorOptInLaunchSummary summary);

void print_cef_tor_opt_in_launch_report(std::ostream& output,
                                        const CefTorOptInLaunchSummary& summary);

/// Documents future opt-in local Tor launch wiring without spawning Tor or applying proxy.
class CefTorOptInLaunchScaffold {
 public:
  static CefTorOptInLaunchSummary locked_defaults();

  /// Returns true when local Tor launch remains blocked and not live-applied by default.
  static bool blocks_local_launch_by_default(const CefTorOptInLaunchSummary& summary);

  static CefTorOptInLaunchPlaceholderResult evaluate_tor_local_launch_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchPlaceholderResult evaluate_tor_binary_path_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchPlaceholderResult evaluate_tor_process_supervision_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchPlaceholderResult evaluate_tor_launch_network_validation_placeholder(
      const std::string& context_label = "");

  static CefTorOptInLaunchPlaceholderResult evaluate_external_browsing_unlock_after_launch_placeholder(
      const std::string& context_label = "");
};

}  // namespace ltor_cef
