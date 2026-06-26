#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Tor readiness state for gated runtime scaffolding (not live enforcement).
enum class CefTorReadinessGateState {
  Unknown,
  NotReady,
  Ready,
  BlockedUntilReady,
  ManualValidationRequired,
};

/// Tor readiness gate decision for placeholder evaluation.
enum class CefTorReadinessGateDecision {
  Deny,
  Block,
  AllowWhenTorReady,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_tor_readiness_gate_state_label(CefTorReadinessGateState state);

const char* cef_tor_readiness_gate_decision_label(CefTorReadinessGateDecision decision);

/// Locked Tor-readiness gated runtime diagnostics (not wired to live CEF/Tor runtime).
struct CefTorReadinessGateSummary {
  bool cef_tor_readiness_gate_present = true;
  std::string cef_tor_readiness_gate_enforcement_mode = "locked_scaffold";
  bool tor_readiness_gate_enabled = true;
  bool tor_readiness_required_for_cef_proxy = true;
  bool tor_readiness_required_for_external_browsing = true;
  std::string tor_readiness_current_state = "not_ready";
  bool cef_proxy_apply_blocked_until_tor_ready = true;
  bool external_navigation_blocked_until_tor_ready = true;
  bool direct_clearnet_fallback_allowed = false;
  bool proxy_bypass_allowed = false;
  bool network_validation_performed = false;
  bool manual_validation_required = true;
  bool cef_tor_readiness_gate_handler_hook_wired = false;
  bool placeholder_only = true;
};

/// Result from placeholder Tor-readiness gate evaluation.
struct CefTorReadinessGatePlaceholderResult {
  CefTorReadinessGateState state = CefTorReadinessGateState::BlockedUntilReady;
  CefTorReadinessGateDecision decision = CefTorReadinessGateDecision::Block;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool live_apply_allowed = false;
  bool external_browsing_unlocked = false;
  bool clearnet_fallback_allowed = false;
  bool bypass_allowed = false;
};

CefTorReadinessGateSummary build_cef_tor_readiness_gate_summary();

CefTorReadinessGateSummary apply_cef_tor_readiness_gate_scaffold_defaults(
    CefTorReadinessGateSummary summary);

void print_cef_tor_readiness_gate_report(std::ostream& output,
                                         const CefTorReadinessGateSummary& summary);

/// Documents future Tor-readiness gated runtime wiring without launching Tor or applying proxy.
class CefTorReadinessGateScaffold {
 public:
  static CefTorReadinessGateSummary locked_defaults();

  /// Returns true when CEF proxy apply and external browsing remain blocked by default.
  static bool blocks_runtime_unlock_by_default(const CefTorReadinessGateSummary& summary);

  /// Placeholder Tor readiness gate check (always block until Tor ready under locked defaults).
  static CefTorReadinessGatePlaceholderResult evaluate_tor_readiness_gate_placeholder(
      const std::string& context_label = "");

  /// Placeholder CEF proxy apply gate check (always block live apply until Tor ready).
  static CefTorReadinessGatePlaceholderResult evaluate_cef_proxy_apply_gate_placeholder(
      const std::string& context_label = "");

  /// Placeholder external browsing unlock gate check (always block until Tor ready).
  static CefTorReadinessGatePlaceholderResult evaluate_external_browsing_unlock_gate_placeholder(
      const std::string& context_label = "");

  /// Placeholder direct clearnet fallback check (always deny under locked defaults).
  static CefTorReadinessGatePlaceholderResult evaluate_direct_clearnet_fallback_placeholder(
      const std::string& context_label = "");
};

}  // namespace ltor_cef
