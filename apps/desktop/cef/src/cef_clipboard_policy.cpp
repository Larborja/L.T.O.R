#include "ltor_cef/cef_clipboard_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_clipboard_permission_decision_label(CefClipboardPermissionDecision decision) {
  switch (decision) {
    case CefClipboardPermissionDecision::Deny:
      return "deny";
    case CefClipboardPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_clipboard_operation_label(CefClipboardOperation operation) {
  switch (operation) {
    case CefClipboardOperation::Read:
      return "read";
    case CefClipboardOperation::Write:
      return "write";
    case CefClipboardOperation::Copy:
      return "copy";
    case CefClipboardOperation::Cut:
      return "cut";
    case CefClipboardOperation::Paste:
      return "paste";
    case CefClipboardOperation::PasteAndMatchStyle:
      return "paste_and_match_style";
    case CefClipboardOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefClipboardPolicySummary build_cef_clipboard_policy_summary() {
  return apply_cef_clipboard_scaffold_defaults(CefClipboardPolicyScaffold::locked_defaults());
}

CefClipboardPolicySummary apply_cef_clipboard_scaffold_defaults(CefClipboardPolicySummary summary) {
  summary.cef_clipboard_policy_present = true;
  summary.cef_clipboard_permission_default = "deny";
  summary.cef_clipboard_permission_enforcement_mode = "locked_scaffold";
  summary.cef_clipboard_handler_hook_wired = false;
  summary.cef_clipboard_read_allowed = false;
  summary.cef_clipboard_write_allowed = false;
  summary.cef_clipboard_copy_command_allowed = false;
  summary.cef_clipboard_cut_command_allowed = false;
  summary.cef_clipboard_paste_command_allowed = false;
  summary.cef_clipboard_paste_and_match_style_command_allowed = false;
  summary.cef_clipboard_native_permission_prompt_allowed = false;
  summary.cef_clipboard_permission_allows_clipboard = false;
  return summary;
}

void print_cef_clipboard_policy_report(std::ostream& output,
                                       const CefClipboardPolicySummary& summary) {
  output << "\n== CEF clipboard policy (locked scaffold) ==\n";
  output << "  cef_clipboard_policy_present: "
         << (summary.cef_clipboard_policy_present ? "true" : "false") << '\n';
  output << "  cef_clipboard_permission_default: " << summary.cef_clipboard_permission_default
         << '\n';
  output << "  cef_clipboard_permission_enforcement_mode: "
         << summary.cef_clipboard_permission_enforcement_mode << '\n';
  output << "  cef_clipboard_handler_hook_wired: "
         << (summary.cef_clipboard_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_clipboard_read_allowed: "
         << (summary.cef_clipboard_read_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_write_allowed: "
         << (summary.cef_clipboard_write_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_copy_command_allowed: "
         << (summary.cef_clipboard_copy_command_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_cut_command_allowed: "
         << (summary.cef_clipboard_cut_command_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_paste_command_allowed: "
         << (summary.cef_clipboard_paste_command_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_paste_and_match_style_command_allowed: "
         << (summary.cef_clipboard_paste_and_match_style_command_allowed ? "true" : "false")
         << '\n';
  output << "  cef_clipboard_native_permission_prompt_allowed: "
         << (summary.cef_clipboard_native_permission_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_clipboard_permission_allows_clipboard: "
         << (summary.cef_clipboard_permission_allows_clipboard ? "true" : "false") << '\n';
  output << "  Note: clipboard policy is scaffolded only; CefPermissionHandler clipboard "
            "callbacks are not wired.\n";
  output << "  Note: clipboard read/write and copy/cut/paste commands are denied by default.\n";
  output << "  Note: no native clipboard permission prompts in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefClipboardPolicySummary CefClipboardPolicyScaffold::locked_defaults() {
  CefClipboardPolicySummary summary;
  summary.cef_clipboard_policy_present = true;
  return apply_cef_clipboard_scaffold_defaults(std::move(summary));
}

bool CefClipboardPolicyScaffold::denies_clipboard_by_default(
    const CefClipboardPolicySummary& summary) {
  return summary.cef_clipboard_policy_present
         && summary.cef_clipboard_permission_default == "deny"
         && summary.cef_clipboard_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_clipboard_handler_hook_wired
         && !summary.cef_clipboard_read_allowed
         && !summary.cef_clipboard_write_allowed
         && !summary.cef_clipboard_copy_command_allowed
         && !summary.cef_clipboard_cut_command_allowed
         && !summary.cef_clipboard_paste_command_allowed
         && !summary.cef_clipboard_paste_and_match_style_command_allowed
         && !summary.cef_clipboard_native_permission_prompt_allowed
         && !summary.cef_clipboard_permission_allows_clipboard;
}

namespace {

CefClipboardPlaceholderResult make_deny_result(CefClipboardOperation operation,
                                               const std::string& reason_code,
                                               const std::string& user_safe_message) {
  return CefClipboardPlaceholderResult{
      CefClipboardPermissionDecision::Deny,
      operation,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
  };
}

}  // namespace

CefClipboardPlaceholderResult CefClipboardPolicyScaffold::evaluate_clipboard_read_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      CefClipboardOperation::Read,
      "clipboard_read_denied_default",
      "JavaScript clipboard read is blocked by default in the private alpha scaffold.");
}

CefClipboardPlaceholderResult CefClipboardPolicyScaffold::evaluate_clipboard_write_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      CefClipboardOperation::Write,
      "clipboard_write_denied_default",
      "JavaScript clipboard write is blocked by default in the private alpha scaffold.");
}

CefClipboardPlaceholderResult CefClipboardPolicyScaffold::evaluate_clipboard_command_placeholder(
    CefClipboardOperation operation) {
  switch (operation) {
    case CefClipboardOperation::Copy:
      return make_deny_result(
          operation,
          "clipboard_copy_denied_default",
          "Copy command is blocked by default in the private alpha scaffold.");
    case CefClipboardOperation::Cut:
      return make_deny_result(
          operation,
          "clipboard_cut_denied_default",
          "Cut command is blocked by default in the private alpha scaffold.");
    case CefClipboardOperation::Paste:
      return make_deny_result(
          operation,
          "clipboard_paste_denied_default",
          "Paste command is blocked by default in the private alpha scaffold.");
    case CefClipboardOperation::PasteAndMatchStyle:
      return make_deny_result(
          operation,
          "clipboard_paste_and_match_style_denied_default",
          "Paste-and-match-style command is blocked by default in the private alpha scaffold.");
    case CefClipboardOperation::Read:
    case CefClipboardOperation::Write:
    case CefClipboardOperation::Unknown:
      return make_deny_result(
          operation,
          "clipboard_command_denied_default",
          "Clipboard command is blocked by default in the private alpha scaffold.");
  }
  return make_deny_result(
      CefClipboardOperation::Unknown,
      "clipboard_command_denied_default",
      "Clipboard command is blocked by default in the private alpha scaffold.");
}

}  // namespace ltor_cef
