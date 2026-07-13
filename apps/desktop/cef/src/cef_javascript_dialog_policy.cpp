#include "ltor_cef/cef_javascript_dialog_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_javascript_dialog_kind_label(CefJavascriptDialogKind kind) {
  switch (kind) {
    case CefJavascriptDialogKind::Alert:
      return "alert";
    case CefJavascriptDialogKind::Confirm:
      return "confirm";
    case CefJavascriptDialogKind::Prompt:
      return "prompt";
    case CefJavascriptDialogKind::BeforeUnload:
      return "beforeunload";
  }
  return "unknown";
}

const char* cef_javascript_dialog_permission_decision_label(
    CefJavascriptDialogPermissionDecision decision) {
  switch (decision) {
    case CefJavascriptDialogPermissionDecision::Deny:
      return "deny";
    case CefJavascriptDialogPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefJavascriptDialogPolicySummary build_cef_javascript_dialog_policy_summary() {
  return apply_cef_javascript_dialog_scaffold_defaults(
      CefJavascriptDialogPolicyScaffold::locked_defaults());
}

CefJavascriptDialogPolicySummary apply_cef_javascript_dialog_scaffold_defaults(
    CefJavascriptDialogPolicySummary summary) {
  summary.cef_javascript_dialog_policy_present = true;
  summary.cef_javascript_dialog_permission_default = "auto_dismiss";
  summary.cef_javascript_dialog_permission_enforcement_mode = "locked_scaffold";
  summary.cef_javascript_dialog_handler_hook_wired = false;
  summary.cef_javascript_dialog_alert_allowed = false;
  summary.cef_javascript_dialog_confirm_allowed = false;
  summary.cef_javascript_dialog_prompt_allowed = false;
  summary.cef_javascript_dialog_beforeunload_allowed = false;
  summary.cef_javascript_dialog_native_ui_allowed = false;
  summary.cef_javascript_dialog_permission_allows_dialogs = false;
  return summary;
}

void print_cef_javascript_dialog_policy_report(
    std::ostream& output,
    const CefJavascriptDialogPolicySummary& summary) {
  output << "\n== CEF JavaScript dialog policy (locked scaffold) ==\n";
  output << "  cef_javascript_dialog_policy_present: "
         << (summary.cef_javascript_dialog_policy_present ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_permission_default: "
         << summary.cef_javascript_dialog_permission_default << '\n';
  output << "  cef_javascript_dialog_permission_enforcement_mode: "
         << summary.cef_javascript_dialog_permission_enforcement_mode << '\n';
  output << "  cef_javascript_dialog_handler_hook_wired: "
         << (summary.cef_javascript_dialog_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_alert_allowed: "
         << (summary.cef_javascript_dialog_alert_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_confirm_allowed: "
         << (summary.cef_javascript_dialog_confirm_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_prompt_allowed: "
         << (summary.cef_javascript_dialog_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_beforeunload_allowed: "
         << (summary.cef_javascript_dialog_beforeunload_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_native_ui_allowed: "
         << (summary.cef_javascript_dialog_native_ui_allowed ? "true" : "false") << '\n';
  output << "  cef_javascript_dialog_permission_allows_dialogs: "
         << (summary.cef_javascript_dialog_permission_allows_dialogs ? "true" : "false")
         << '\n';
  output << "  Note: JavaScript dialog policy is scaffolded only; CefJSDialogHandler is not wired.\n";
  output << "  Note: alert/confirm/prompt/beforeunload dialogs are auto-dismissed by default.\n";
  output << "  Note: no native modal UI, prompt input, or file chooser in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefJavascriptDialogPolicySummary CefJavascriptDialogPolicyScaffold::locked_defaults() {
  CefJavascriptDialogPolicySummary summary;
  summary.cef_javascript_dialog_policy_present = true;
  return apply_cef_javascript_dialog_scaffold_defaults(std::move(summary));
}

bool CefJavascriptDialogPolicyScaffold::denies_javascript_dialogs_by_default(
    const CefJavascriptDialogPolicySummary& summary) {
  return summary.cef_javascript_dialog_policy_present
         && summary.cef_javascript_dialog_permission_default == "auto_dismiss"
         && summary.cef_javascript_dialog_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_javascript_dialog_handler_hook_wired
         && !summary.cef_javascript_dialog_alert_allowed
         && !summary.cef_javascript_dialog_confirm_allowed
         && !summary.cef_javascript_dialog_prompt_allowed
         && !summary.cef_javascript_dialog_beforeunload_allowed
         && !summary.cef_javascript_dialog_native_ui_allowed
         && !summary.cef_javascript_dialog_permission_allows_dialogs;
}

namespace {

CefJavascriptDialogPlaceholderResult make_auto_dismiss_result(
    CefJavascriptDialogKind kind,
    const std::string& reason_code,
    const std::string& user_safe_message) {
  (void)kind;
  return CefJavascriptDialogPlaceholderResult{
      CefJavascriptDialogPermissionDecision::Deny,
      reason_code,
      user_safe_message,
      true,
      true,
      false,
      false,
  };
}

}  // namespace

CefJavascriptDialogPlaceholderResult
CefJavascriptDialogPolicyScaffold::evaluate_on_js_dialog_placeholder(
    CefJavascriptDialogKind kind,
    const std::string& message) {
  (void)message;
  return make_auto_dismiss_result(
      kind,
      "javascript_dialog_auto_dismiss_default",
      "JavaScript dialogs are auto-dismissed by default in the private alpha scaffold.");
}

CefJavascriptDialogPlaceholderResult
CefJavascriptDialogPolicyScaffold::evaluate_on_before_unload_dialog_placeholder(
    const std::string& message,
    bool is_reload) {
  (void)message;
  (void)is_reload;
  return make_auto_dismiss_result(
      CefJavascriptDialogKind::BeforeUnload,
      "beforeunload_dialog_auto_dismiss_default",
      "Beforeunload dialogs are auto-dismissed by default in the private alpha scaffold.");
}

}  // namespace ltor_cef
