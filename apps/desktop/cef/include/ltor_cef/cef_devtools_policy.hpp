#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// DevTools permission decision for CEF inspection scaffolding (not live enforcement).
enum class CefDevtoolsPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_devtools_permission_decision_label(CefDevtoolsPermissionDecision decision);

/// Locked DevTools/inspection policy diagnostics (not wired to live CEF callbacks).
struct CefDevtoolsPolicySummary {
  bool cef_devtools_policy_present = true;
  std::string cef_devtools_permission_default = "deny";
  std::string cef_devtools_permission_enforcement_mode = "locked_scaffold";
  bool cef_devtools_handler_hook_wired = false;
  bool cef_devtools_show_allowed = false;
  bool cef_devtools_inspect_element_allowed = false;
  bool cef_devtools_remote_debugging_allowed = false;
  bool cef_devtools_debug_ui_allowed = false;
  bool cef_devtools_remote_debugging_port_exposed = false;
  bool cef_devtools_permission_allows_devtools = false;
};

/// Result from placeholder DevTools/inspection evaluation.
struct CefDevtoolsPlaceholderResult {
  CefDevtoolsPermissionDecision decision = CefDevtoolsPermissionDecision::Deny;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool devtools_shown = false;
  bool inspect_element_allowed = false;
  bool remote_debugging_enabled = false;
};

CefDevtoolsPolicySummary build_cef_devtools_policy_summary();

CefDevtoolsPolicySummary apply_cef_devtools_scaffold_defaults(CefDevtoolsPolicySummary summary);

void print_cef_devtools_policy_report(std::ostream& output,
                                        const CefDevtoolsPolicySummary& summary);

/// Documents future CefDevTools / inspection wiring without exposing debug UI.
class CefDevtoolsPolicyScaffold {
 public:
  static CefDevtoolsPolicySummary locked_defaults();

  /// Returns true when default policy denies DevTools/inspection for private alpha.
  static bool denies_devtools_by_default(const CefDevtoolsPolicySummary& summary);

  /// Placeholder ShowDevTools check (always deny under locked defaults).
  static CefDevtoolsPlaceholderResult evaluate_show_devtools_placeholder(
      const std::string& trigger_source = "");

  /// Placeholder inspect-element check (always deny under locked defaults).
  static CefDevtoolsPlaceholderResult evaluate_inspect_element_placeholder(
      int x,
      int y);

  /// Placeholder remote debugging check (always deny under locked defaults).
  static CefDevtoolsPlaceholderResult evaluate_remote_debugging_placeholder(
      int port);
};

}  // namespace ltor_cef
