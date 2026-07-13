#include "ltor_cef/cef_devtools_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_devtools_permission_decision_label(CefDevtoolsPermissionDecision decision) {
  switch (decision) {
    case CefDevtoolsPermissionDecision::Deny:
      return "deny";
    case CefDevtoolsPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefDevtoolsPolicySummary build_cef_devtools_policy_summary() {
  return apply_cef_devtools_scaffold_defaults(CefDevtoolsPolicyScaffold::locked_defaults());
}

CefDevtoolsPolicySummary apply_cef_devtools_scaffold_defaults(CefDevtoolsPolicySummary summary) {
  summary.cef_devtools_policy_present = true;
  summary.cef_devtools_permission_default = "deny";
  summary.cef_devtools_permission_enforcement_mode = "locked_scaffold";
  summary.cef_devtools_handler_hook_wired = false;
  summary.cef_devtools_show_allowed = false;
  summary.cef_devtools_inspect_element_allowed = false;
  summary.cef_devtools_remote_debugging_allowed = false;
  summary.cef_devtools_debug_ui_allowed = false;
  summary.cef_devtools_remote_debugging_port_exposed = false;
  summary.cef_devtools_permission_allows_devtools = false;
  return summary;
}

void print_cef_devtools_policy_report(std::ostream& output,
                                      const CefDevtoolsPolicySummary& summary) {
  output << "\n== CEF DevTools/inspection policy (locked scaffold) ==\n";
  output << "  cef_devtools_policy_present: "
         << (summary.cef_devtools_policy_present ? "true" : "false") << '\n';
  output << "  cef_devtools_permission_default: " << summary.cef_devtools_permission_default
         << '\n';
  output << "  cef_devtools_permission_enforcement_mode: "
         << summary.cef_devtools_permission_enforcement_mode << '\n';
  output << "  cef_devtools_handler_hook_wired: "
         << (summary.cef_devtools_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_devtools_show_allowed: "
         << (summary.cef_devtools_show_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_inspect_element_allowed: "
         << (summary.cef_devtools_inspect_element_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_remote_debugging_allowed: "
         << (summary.cef_devtools_remote_debugging_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_debug_ui_allowed: "
         << (summary.cef_devtools_debug_ui_allowed ? "true" : "false") << '\n';
  output << "  cef_devtools_remote_debugging_port_exposed: "
         << (summary.cef_devtools_remote_debugging_port_exposed ? "true" : "false") << '\n';
  output << "  cef_devtools_permission_allows_devtools: "
         << (summary.cef_devtools_permission_allows_devtools ? "true" : "false") << '\n';
  output << "  Note: DevTools policy is scaffolded only; CefDevTools callbacks are not wired.\n";
  output << "  Note: DevTools, inspect element, and remote debugging are denied by default.\n";
  output << "  Note: no remote debugging ports are exposed in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefDevtoolsPolicySummary CefDevtoolsPolicyScaffold::locked_defaults() {
  CefDevtoolsPolicySummary summary;
  summary.cef_devtools_policy_present = true;
  return apply_cef_devtools_scaffold_defaults(std::move(summary));
}

bool CefDevtoolsPolicyScaffold::denies_devtools_by_default(
    const CefDevtoolsPolicySummary& summary) {
  return summary.cef_devtools_policy_present
         && summary.cef_devtools_permission_default == "deny"
         && summary.cef_devtools_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_devtools_handler_hook_wired
         && !summary.cef_devtools_show_allowed
         && !summary.cef_devtools_inspect_element_allowed
         && !summary.cef_devtools_remote_debugging_allowed
         && !summary.cef_devtools_debug_ui_allowed
         && !summary.cef_devtools_remote_debugging_port_exposed
         && !summary.cef_devtools_permission_allows_devtools;
}

namespace {

CefDevtoolsPlaceholderResult make_deny_result(const std::string& reason_code,
                                             const std::string& user_safe_message) {
  return CefDevtoolsPlaceholderResult{
      CefDevtoolsPermissionDecision::Deny,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
      false,
  };
}

}  // namespace

CefDevtoolsPlaceholderResult CefDevtoolsPolicyScaffold::evaluate_show_devtools_placeholder(
    const std::string& trigger_source) {
  (void)trigger_source;
  return make_deny_result(
      "devtools_denied_default",
      "DevTools are blocked by default in the private alpha scaffold.");
}

CefDevtoolsPlaceholderResult CefDevtoolsPolicyScaffold::evaluate_inspect_element_placeholder(
    int x,
    int y) {
  (void)x;
  (void)y;
  return make_deny_result(
      "inspect_element_denied_default",
      "Inspect element is blocked by default in the private alpha scaffold.");
}

CefDevtoolsPlaceholderResult CefDevtoolsPolicyScaffold::evaluate_remote_debugging_placeholder(
    int port) {
  (void)port;
  return make_deny_result(
      "remote_debugging_denied_default",
      "Remote debugging is blocked by default in the private alpha scaffold.");
}

}  // namespace ltor_cef
