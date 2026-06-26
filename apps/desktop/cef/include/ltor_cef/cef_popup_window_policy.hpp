#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Popup/new-window permission decision for CEF OnBeforePopup scaffolding (not live enforcement).
enum class CefPopupWindowPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_popup_window_permission_decision_label(CefPopupWindowPermissionDecision decision);

/// Locked popup/new-window permission policy diagnostics (not wired to live CEF callbacks).
struct CefPopupWindowPolicySummary {
  bool cef_popup_window_policy_present = true;
  std::string cef_popup_window_permission_default = "deny";
  std::string cef_popup_window_permission_enforcement_mode = "locked_scaffold";
  bool cef_popup_handler_hook_wired = false;
  bool cef_popup_new_tab_allowed = false;
  bool cef_popup_target_blank_allowed = false;
  bool cef_popup_secondary_window_allowed = false;
  bool cef_popup_system_browser_allowed = false;
  bool cef_popup_allows_external_urls = false;
  bool cef_popup_permission_allows_popups = false;
};

/// Result from placeholder OnBeforePopup permission evaluation.
struct CefPopupWindowPlaceholderResult {
  CefPopupWindowPermissionDecision decision = CefPopupWindowPermissionDecision::Deny;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool new_tab_allowed = false;
  bool target_blank_allowed = false;
  bool secondary_window_allowed = false;
};

CefPopupWindowPolicySummary build_cef_popup_window_policy_summary();

CefPopupWindowPolicySummary apply_cef_popup_window_scaffold_defaults(
    CefPopupWindowPolicySummary summary);

void print_cef_popup_window_policy_report(std::ostream& output,
                                          const CefPopupWindowPolicySummary& summary);

/// Documents future CefLifeSpanHandler::OnBeforePopup wiring without opening windows.
class CefPopupWindowPolicyScaffold {
 public:
  static CefPopupWindowPolicySummary locked_defaults();

  /// Returns true when default policy denies popups/new windows for private alpha.
  static bool denies_popups_by_default(const CefPopupWindowPolicySummary& summary);

  /// Placeholder OnBeforePopup permission check (always deny under locked defaults).
  static CefPopupWindowPlaceholderResult evaluate_on_before_popup_placeholder(
      const std::string& target_url,
      const std::string& opener_url = "");
};

}  // namespace ltor_cef
