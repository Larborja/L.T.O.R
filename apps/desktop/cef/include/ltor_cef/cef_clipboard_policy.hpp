#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Clipboard permission decision for CEF scaffolding (not live enforcement).
enum class CefClipboardPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Clipboard operation kind for placeholder evaluation.
enum class CefClipboardOperation {
  Read,
  Write,
  Copy,
  Cut,
  Paste,
  PasteAndMatchStyle,
  Unknown,
};

const char* cef_clipboard_permission_decision_label(CefClipboardPermissionDecision decision);

const char* cef_clipboard_operation_label(CefClipboardOperation operation);

/// Locked clipboard policy diagnostics (not wired to live CEF callbacks).
struct CefClipboardPolicySummary {
  bool cef_clipboard_policy_present = true;
  std::string cef_clipboard_permission_default = "deny";
  std::string cef_clipboard_permission_enforcement_mode = "locked_scaffold";
  bool cef_clipboard_handler_hook_wired = false;
  bool cef_clipboard_read_allowed = false;
  bool cef_clipboard_write_allowed = false;
  bool cef_clipboard_copy_command_allowed = false;
  bool cef_clipboard_cut_command_allowed = false;
  bool cef_clipboard_paste_command_allowed = false;
  bool cef_clipboard_paste_and_match_style_command_allowed = false;
  bool cef_clipboard_native_permission_prompt_allowed = false;
  bool cef_clipboard_permission_allows_clipboard = false;
};

/// Result from placeholder clipboard evaluation.
struct CefClipboardPlaceholderResult {
  CefClipboardPermissionDecision decision = CefClipboardPermissionDecision::Deny;
  CefClipboardOperation operation = CefClipboardOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool clipboard_access_allowed = false;
  bool native_permission_prompt_shown = false;
};

CefClipboardPolicySummary build_cef_clipboard_policy_summary();

CefClipboardPolicySummary apply_cef_clipboard_scaffold_defaults(CefClipboardPolicySummary summary);

void print_cef_clipboard_policy_report(std::ostream& output,
                                       const CefClipboardPolicySummary& summary);

/// Documents future clipboard / command wiring without enabling clipboard access.
class CefClipboardPolicyScaffold {
 public:
  static CefClipboardPolicySummary locked_defaults();

  /// Returns true when default policy denies clipboard access for private alpha.
  static bool denies_clipboard_by_default(const CefClipboardPolicySummary& summary);

  /// Placeholder JavaScript clipboard-read check (always deny under locked defaults).
  static CefClipboardPlaceholderResult evaluate_clipboard_read_placeholder(
      const std::string& origin_label = "");

  /// Placeholder JavaScript clipboard-write check (always deny under locked defaults).
  static CefClipboardPlaceholderResult evaluate_clipboard_write_placeholder(
      const std::string& origin_label = "");

  /// Placeholder copy/cut/paste command check (always deny under locked defaults).
  static CefClipboardPlaceholderResult evaluate_clipboard_command_placeholder(
      CefClipboardOperation operation);
};

}  // namespace ltor_cef
