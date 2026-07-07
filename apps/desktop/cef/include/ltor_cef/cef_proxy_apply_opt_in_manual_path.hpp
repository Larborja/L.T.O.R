#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

enum class CefProxyApplyOptInManualPathState {
  Disabled,
  NotRequested,
  ExplicitOptInRequired,
  BlockedUntilTorReady,
  DryRunRequired,
  ManualValidationRequired,
  Unknown,
};

enum class CefProxyApplyOptInManualPathDecision {
  Deny,
  Block,
  RequireExplicitPrivateAlphaOptIn,
  AllowOnlyWhenOptedInAndTorReady,
  AllowPrivateAlphaManualOverride,
};

const char* cef_proxy_apply_opt_in_manual_path_state_label(CefProxyApplyOptInManualPathState state);

const char* cef_proxy_apply_opt_in_manual_path_decision_label(
    CefProxyApplyOptInManualPathDecision decision);

struct CefProxyApplyOptInManualPathSummary {
  bool cef_proxy_apply_opt_in_manual_path_present = true;
  std::string cef_proxy_apply_opt_in_manual_path_enforcement_mode = "locked_scaffold";
  bool cef_proxy_apply_opt_in_manual_path_enabled = true;
  bool cef_proxy_apply_opt_in_manual_path_enabled_by_default = false;
  bool cef_proxy_apply_opt_in_required = true;
  bool cef_proxy_apply_manual_validation_required = true;
  bool cef_proxy_apply_requires_tor_readiness = true;
  bool cef_proxy_apply_requires_dry_run_report = true;
  std::string cef_proxy_apply_current_state = "explicit_opt_in_required";
  bool cef_proxy_apply_performed = false;
  bool cef_proxy_apply_live_mutation_api_called = false;
  bool cef_proxy_apply_unlocks_external_browsing = false;
  bool cef_proxy_apply_direct_clearnet_fallback_allowed = false;
  bool cef_proxy_apply_proxy_bypass_allowed = false;
  bool cef_proxy_apply_network_validation_performed = false;
  bool cef_proxy_apply_dns_leak_warning_present = true;
  bool cef_proxy_apply_opt_in_manual_path_handler_hook_wired = false;
  bool placeholder_only = true;
};

struct CefProxyApplyOptInManualPathPlaceholderResult {
  CefProxyApplyOptInManualPathState state =
      CefProxyApplyOptInManualPathState::ExplicitOptInRequired;
  CefProxyApplyOptInManualPathDecision decision =
      CefProxyApplyOptInManualPathDecision::RequireExplicitPrivateAlphaOptIn;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool live_apply_allowed = false;
  bool live_mutation_api_called = false;
  bool external_browsing_unlocked = false;
  bool clearnet_fallback_allowed = false;
  bool bypass_allowed = false;
  bool network_validation_performed = false;
};

CefProxyApplyOptInManualPathSummary build_cef_proxy_apply_opt_in_manual_path_summary();

CefProxyApplyOptInManualPathSummary apply_cef_proxy_apply_opt_in_manual_path_scaffold_defaults(
    CefProxyApplyOptInManualPathSummary summary);

void print_cef_proxy_apply_opt_in_manual_path(std::ostream& output,
                                              const CefProxyApplyOptInManualPathSummary& summary);

class CefProxyApplyOptInManualPathScaffold {
 public:
  static CefProxyApplyOptInManualPathSummary locked_defaults();

  static bool is_disabled_and_inert_by_default(const CefProxyApplyOptInManualPathSummary& summary);

  static CefProxyApplyOptInManualPathPlaceholderResult
  evaluate_cef_proxy_apply_opt_in_manual_path_placeholder(const std::string& context_label = "");

  static CefProxyApplyOptInManualPathPlaceholderResult
  evaluate_cef_proxy_apply_manual_opt_in_placeholder(const std::string& context_label = "");

  static CefProxyApplyOptInManualPathPlaceholderResult
  evaluate_cef_proxy_apply_manual_tor_readiness_placeholder(const std::string& context_label = "");

  static CefProxyApplyOptInManualPathPlaceholderResult
  evaluate_cef_proxy_apply_manual_dry_run_required_placeholder(const std::string& context_label = "");

  static CefProxyApplyOptInManualPathPlaceholderResult
  evaluate_cef_proxy_apply_manual_live_mutation_placeholder(const std::string& context_label = "");
};

}  // namespace ltor_cef
