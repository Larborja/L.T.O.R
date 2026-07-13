#include "ltor_cef/cef_popup_window_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_popup_window_permission_decision_label(
    CefPopupWindowPermissionDecision decision) {
  switch (decision) {
    case CefPopupWindowPermissionDecision::Deny:
      return "deny";
    case CefPopupWindowPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefPopupWindowPolicySummary build_cef_popup_window_policy_summary() {
  return apply_cef_popup_window_scaffold_defaults(
      CefPopupWindowPolicyScaffold::locked_defaults());
}

CefPopupWindowPolicySummary apply_cef_popup_window_scaffold_defaults(
    CefPopupWindowPolicySummary summary) {
  summary.cef_popup_window_policy_present = true;
  summary.cef_popup_window_permission_default = "deny";
  summary.cef_popup_window_permission_enforcement_mode = "locked_scaffold";
  summary.cef_popup_handler_hook_wired = false;
  summary.cef_popup_new_tab_allowed = false;
  summary.cef_popup_target_blank_allowed = false;
  summary.cef_popup_secondary_window_allowed = false;
  summary.cef_popup_system_browser_allowed = false;
  summary.cef_popup_allows_external_urls = false;
  summary.cef_popup_permission_allows_popups = false;
  return summary;
}

void print_cef_popup_window_policy_report(std::ostream& output,
                                          const CefPopupWindowPolicySummary& summary) {
  output << "\n== CEF popup/new-window policy (locked scaffold) ==\n";
  output << "  cef_popup_window_policy_present: "
         << (summary.cef_popup_window_policy_present ? "true" : "false") << '\n';
  output << "  cef_popup_window_permission_default: "
         << summary.cef_popup_window_permission_default << '\n';
  output << "  cef_popup_window_permission_enforcement_mode: "
         << summary.cef_popup_window_permission_enforcement_mode << '\n';
  output << "  cef_popup_handler_hook_wired: "
         << (summary.cef_popup_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_popup_new_tab_allowed: "
         << (summary.cef_popup_new_tab_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_target_blank_allowed: "
         << (summary.cef_popup_target_blank_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_secondary_window_allowed: "
         << (summary.cef_popup_secondary_window_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_system_browser_allowed: "
         << (summary.cef_popup_system_browser_allowed ? "true" : "false") << '\n';
  output << "  cef_popup_allows_external_urls: "
         << (summary.cef_popup_allows_external_urls ? "true" : "false") << '\n';
  output << "  cef_popup_permission_allows_popups: "
         << (summary.cef_popup_permission_allows_popups ? "true" : "false") << '\n';
  output << "  Note: popup/new-window policy is scaffolded only; CefLifeSpanHandler is not wired.\n";
  output << "  Note: no new tabs, target=_blank windows, or secondary browser windows in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefPopupWindowPolicySummary CefPopupWindowPolicyScaffold::locked_defaults() {
  CefPopupWindowPolicySummary summary;
  summary.cef_popup_window_policy_present = true;
  return apply_cef_popup_window_scaffold_defaults(std::move(summary));
}

bool CefPopupWindowPolicyScaffold::denies_popups_by_default(
    const CefPopupWindowPolicySummary& summary) {
  return summary.cef_popup_window_policy_present
         && summary.cef_popup_window_permission_default == "deny"
         && summary.cef_popup_window_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_popup_handler_hook_wired
         && !summary.cef_popup_new_tab_allowed
         && !summary.cef_popup_target_blank_allowed
         && !summary.cef_popup_secondary_window_allowed
         && !summary.cef_popup_system_browser_allowed
         && !summary.cef_popup_allows_external_urls
         && !summary.cef_popup_permission_allows_popups;
}

CefPopupWindowPlaceholderResult CefPopupWindowPolicyScaffold::evaluate_on_before_popup_placeholder(
    const std::string& target_url,
    const std::string& opener_url) {
  (void)target_url;
  (void)opener_url;
  return CefPopupWindowPlaceholderResult{
      CefPopupWindowPermissionDecision::Deny,
      "popup_window_denied_default",
      "Popup and new-window creation is blocked by default in the private alpha scaffold.",
      true,
      false,
      false,
      false,
  };
}

}  // namespace ltor_cef
