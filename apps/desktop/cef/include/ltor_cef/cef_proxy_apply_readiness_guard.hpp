#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

enum class CefProxyApplyReadinessGuardState {
  NotRequested,
  Planned,
  BlockedUntilTorReady,
  ReadyLabelOnly,
  ManualValidationRequired,
  Unknown,
};

enum class CefProxyApplyReadinessGuardDecision {
  Deny,
  Block,
  AllowOnlyWhenTorReady,
  AllowPrivateAlphaManualOverride,
};

const char* cef_proxy_apply_readiness_guard_state_label(CefProxyApplyReadinessGuardState state);

const char* cef_proxy_apply_readiness_guard_decision_label(
    CefProxyApplyReadinessGuardDecision decision);

struct CefProxyApplyReadinessGuardSummary {
  bool cef_proxy_apply_guard_present = true;
  std::string cef_proxy_apply_guard_enforcement_mode = "locked_scaffold";
  bool cef_proxy_apply_guard_enabled = true;
  bool cef_proxy_apply_requested = true;
  bool cef_proxy_apply_live_enabled_by_default = false;
  bool cef_proxy_apply_requires_tor_readiness = true;
  std::string cef_proxy_apply_current_state = "blocked_until_tor_ready";
  bool cef_proxy_apply_blocked_until_tor_ready = true;
  bool cef_proxy_apply_ready_label_only = false;
  bool cef_proxy_apply_performed = false;
  bool cef_proxy_apply_network_validation_performed = false;
  bool cef_proxy_apply_unlocks_external_browsing = false;
  bool cef_proxy_apply_direct_clearnet_fallback_allowed = false;
  bool cef_proxy_apply_proxy_bypass_allowed = false;
  bool cef_proxy_apply_manual_validation_required = true;
  bool cef_proxy_apply_guard_handler_hook_wired = false;
  bool placeholder_only = true;
};

struct CefProxyApplyReadinessGuardPlaceholderResult {
  CefProxyApplyReadinessGuardState state = CefProxyApplyReadinessGuardState::BlockedUntilTorReady;
  CefProxyApplyReadinessGuardDecision decision = CefProxyApplyReadinessGuardDecision::Block;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool live_apply_allowed = false;
  bool external_browsing_unlocked = false;
  bool clearnet_fallback_allowed = false;
  bool bypass_allowed = false;
  bool network_validation_performed = false;
};

CefProxyApplyReadinessGuardSummary build_cef_proxy_apply_readiness_guard_summary();

CefProxyApplyReadinessGuardSummary apply_cef_proxy_apply_readiness_guard_scaffold_defaults(
    CefProxyApplyReadinessGuardSummary summary);

void print_cef_proxy_apply_readiness_guard_report(
    std::ostream& output,
    const CefProxyApplyReadinessGuardSummary& summary);

class CefProxyApplyReadinessGuardScaffold {
 public:
  static CefProxyApplyReadinessGuardSummary locked_defaults();

  static bool blocks_live_proxy_apply_by_default(const CefProxyApplyReadinessGuardSummary& summary);

  static CefProxyApplyReadinessGuardPlaceholderResult evaluate_cef_proxy_apply_guard_placeholder(
      const std::string& context_label = "");

  static CefProxyApplyReadinessGuardPlaceholderResult evaluate_cef_proxy_apply_request_placeholder(
      const std::string& context_label = "");

  static CefProxyApplyReadinessGuardPlaceholderResult
  evaluate_cef_proxy_apply_tor_readiness_placeholder(const std::string& context_label = "");

  static CefProxyApplyReadinessGuardPlaceholderResult
  evaluate_cef_proxy_apply_external_unlock_placeholder(const std::string& context_label = "");

  static CefProxyApplyReadinessGuardPlaceholderResult
  evaluate_cef_proxy_apply_network_validation_placeholder(const std::string& context_label = "");
};

}  // namespace ltor_cef
