#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// JavaScript dialog kinds covered by the locked scaffold (not live enforcement).
enum class CefJavascriptDialogKind {
  Alert,
  Confirm,
  Prompt,
  BeforeUnload,
};

const char* cef_javascript_dialog_kind_label(CefJavascriptDialogKind kind);

/// JavaScript dialog permission decision for CEF OnJSDialog scaffolding (not live enforcement).
enum class CefJavascriptDialogPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_javascript_dialog_permission_decision_label(
    CefJavascriptDialogPermissionDecision decision);

/// Locked JavaScript dialog permission policy diagnostics (not wired to live CEF callbacks).
struct CefJavascriptDialogPolicySummary {
  bool cef_javascript_dialog_policy_present = true;
  std::string cef_javascript_dialog_permission_default = "auto_dismiss";
  std::string cef_javascript_dialog_permission_enforcement_mode = "locked_scaffold";
  bool cef_javascript_dialog_handler_hook_wired = false;
  bool cef_javascript_dialog_alert_allowed = false;
  bool cef_javascript_dialog_confirm_allowed = false;
  bool cef_javascript_dialog_prompt_allowed = false;
  bool cef_javascript_dialog_beforeunload_allowed = false;
  bool cef_javascript_dialog_native_ui_allowed = false;
  bool cef_javascript_dialog_permission_allows_dialogs = false;
};

/// Result from placeholder OnJSDialog / OnBeforeUnloadDialog evaluation.
struct CefJavascriptDialogPlaceholderResult {
  CefJavascriptDialogPermissionDecision decision =
      CefJavascriptDialogPermissionDecision::Deny;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool auto_dismiss = true;
  bool native_dialog_shown = false;
  bool user_input_collected = false;
};

CefJavascriptDialogPolicySummary build_cef_javascript_dialog_policy_summary();

CefJavascriptDialogPolicySummary apply_cef_javascript_dialog_scaffold_defaults(
    CefJavascriptDialogPolicySummary summary);

void print_cef_javascript_dialog_policy_report(
    std::ostream& output,
    const CefJavascriptDialogPolicySummary& summary);

/// Documents future CefJSDialogHandler wiring without native modal UI.
class CefJavascriptDialogPolicyScaffold {
 public:
  static CefJavascriptDialogPolicySummary locked_defaults();

  /// Returns true when default policy auto-dismisses/denies JavaScript dialogs.
  static bool denies_javascript_dialogs_by_default(
      const CefJavascriptDialogPolicySummary& summary);

  /// Placeholder OnJSDialog check (always deny/auto-dismiss under locked defaults).
  static CefJavascriptDialogPlaceholderResult evaluate_on_js_dialog_placeholder(
      CefJavascriptDialogKind kind,
      const std::string& message);

  /// Placeholder OnBeforeUnloadDialog check (always deny/auto-dismiss under locked defaults).
  static CefJavascriptDialogPlaceholderResult evaluate_on_before_unload_dialog_placeholder(
      const std::string& message,
      bool is_reload);
};

}  // namespace ltor_cef
