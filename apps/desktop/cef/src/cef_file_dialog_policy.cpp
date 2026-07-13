#include "ltor_cef/cef_file_dialog_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_file_dialog_permission_decision_label(CefFileDialogPermissionDecision decision) {
  switch (decision) {
    case CefFileDialogPermissionDecision::Deny:
      return "deny";
    case CefFileDialogPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_file_dialog_operation_label(CefFileDialogOperation operation) {
  switch (operation) {
    case CefFileDialogOperation::OpenFile:
      return "open_file";
    case CefFileDialogOperation::OpenMultipleFiles:
      return "open_multiple_files";
    case CefFileDialogOperation::OpenDirectory:
      return "open_directory";
    case CefFileDialogOperation::SaveFile:
      return "save_file";
    case CefFileDialogOperation::UploadFile:
      return "upload_file";
    case CefFileDialogOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefFileDialogPolicySummary build_cef_file_dialog_policy_summary() {
  return apply_cef_file_dialog_scaffold_defaults(CefFileDialogPolicyScaffold::locked_defaults());
}

CefFileDialogPolicySummary apply_cef_file_dialog_scaffold_defaults(
    CefFileDialogPolicySummary summary) {
  summary.cef_file_dialog_policy_present = true;
  summary.cef_file_dialog_permission_default = "deny";
  summary.cef_file_dialog_permission_enforcement_mode = "locked_scaffold";
  summary.cef_file_dialog_handler_hook_wired = false;
  summary.cef_file_dialog_open_file_allowed = false;
  summary.cef_file_dialog_open_multiple_files_allowed = false;
  summary.cef_file_dialog_open_directory_allowed = false;
  summary.cef_file_dialog_save_file_allowed = false;
  summary.cef_file_dialog_upload_file_allowed = false;
  summary.cef_file_dialog_native_chooser_allowed = false;
  summary.cef_file_dialog_permission_allows_file_dialogs = false;
  return summary;
}

void print_cef_file_dialog_policy_report(std::ostream& output,
                                         const CefFileDialogPolicySummary& summary) {
  output << "\n== CEF file dialog policy (locked scaffold) ==\n";
  output << "  cef_file_dialog_policy_present: "
         << (summary.cef_file_dialog_policy_present ? "true" : "false") << '\n';
  output << "  cef_file_dialog_permission_default: " << summary.cef_file_dialog_permission_default
         << '\n';
  output << "  cef_file_dialog_permission_enforcement_mode: "
         << summary.cef_file_dialog_permission_enforcement_mode << '\n';
  output << "  cef_file_dialog_handler_hook_wired: "
         << (summary.cef_file_dialog_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_file_dialog_open_file_allowed: "
         << (summary.cef_file_dialog_open_file_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_open_multiple_files_allowed: "
         << (summary.cef_file_dialog_open_multiple_files_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_open_directory_allowed: "
         << (summary.cef_file_dialog_open_directory_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_save_file_allowed: "
         << (summary.cef_file_dialog_save_file_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_upload_file_allowed: "
         << (summary.cef_file_dialog_upload_file_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_native_chooser_allowed: "
         << (summary.cef_file_dialog_native_chooser_allowed ? "true" : "false") << '\n';
  output << "  cef_file_dialog_permission_allows_file_dialogs: "
         << (summary.cef_file_dialog_permission_allows_file_dialogs ? "true" : "false") << '\n';
  output << "  Note: file dialog policy is scaffolded only; CefDialogHandler callbacks are not "
            "wired.\n";
  output << "  Note: open/save/upload/directory file dialogs are denied by default.\n";
  output << "  Note: no native file chooser, save dialog, or upload prompt in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefFileDialogPolicySummary CefFileDialogPolicyScaffold::locked_defaults() {
  CefFileDialogPolicySummary summary;
  summary.cef_file_dialog_policy_present = true;
  return apply_cef_file_dialog_scaffold_defaults(std::move(summary));
}

bool CefFileDialogPolicyScaffold::denies_file_dialogs_by_default(
    const CefFileDialogPolicySummary& summary) {
  return summary.cef_file_dialog_policy_present
         && summary.cef_file_dialog_permission_default == "deny"
         && summary.cef_file_dialog_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_file_dialog_handler_hook_wired
         && !summary.cef_file_dialog_open_file_allowed
         && !summary.cef_file_dialog_open_multiple_files_allowed
         && !summary.cef_file_dialog_open_directory_allowed
         && !summary.cef_file_dialog_save_file_allowed
         && !summary.cef_file_dialog_upload_file_allowed
         && !summary.cef_file_dialog_native_chooser_allowed
         && !summary.cef_file_dialog_permission_allows_file_dialogs;
}

namespace {

CefFileDialogPlaceholderResult make_deny_result(CefFileDialogOperation operation,
                                                const std::string& reason_code,
                                                const std::string& user_safe_message) {
  return CefFileDialogPlaceholderResult{
      CefFileDialogPermissionDecision::Deny,
      operation,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
  };
}

}  // namespace

CefFileDialogPlaceholderResult CefFileDialogPolicyScaffold::evaluate_file_dialog_placeholder(
    CefFileDialogOperation operation) {
  switch (operation) {
    case CefFileDialogOperation::OpenFile:
      return make_deny_result(
          operation,
          "file_dialog_open_denied_default",
          "Open file dialog is blocked by default in the private alpha scaffold.");
    case CefFileDialogOperation::OpenMultipleFiles:
      return make_deny_result(
          operation,
          "file_dialog_open_multiple_denied_default",
          "Open multiple files dialog is blocked by default in the private alpha scaffold.");
    case CefFileDialogOperation::OpenDirectory:
      return make_deny_result(
          operation,
          "file_dialog_directory_denied_default",
          "Directory picker dialog is blocked by default in the private alpha scaffold.");
    case CefFileDialogOperation::SaveFile:
    case CefFileDialogOperation::UploadFile:
    case CefFileDialogOperation::Unknown:
      return make_deny_result(
          operation,
          "file_dialog_denied_default",
          "File dialog is blocked by default in the private alpha scaffold.");
  }
  return make_deny_result(
      CefFileDialogOperation::Unknown,
      "file_dialog_denied_default",
      "File dialog is blocked by default in the private alpha scaffold.");
}

CefFileDialogPlaceholderResult CefFileDialogPolicyScaffold::evaluate_file_upload_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      CefFileDialogOperation::UploadFile,
      "file_upload_denied_default",
      "File upload prompt is blocked by default in the private alpha scaffold.");
}

CefFileDialogPlaceholderResult CefFileDialogPolicyScaffold::evaluate_save_dialog_placeholder(
    const std::string& suggested_filename) {
  (void)suggested_filename;
  return make_deny_result(
      CefFileDialogOperation::SaveFile,
      "save_dialog_denied_default",
      "Save file dialog is blocked by default in the private alpha scaffold.");
}

}  // namespace ltor_cef
