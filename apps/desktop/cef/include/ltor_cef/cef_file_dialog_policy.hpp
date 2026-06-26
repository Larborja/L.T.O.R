#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// File dialog permission decision for CEF scaffolding (not live enforcement).
enum class CefFileDialogPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// File dialog operation kind for placeholder evaluation.
enum class CefFileDialogOperation {
  OpenFile,
  OpenMultipleFiles,
  OpenDirectory,
  SaveFile,
  UploadFile,
  Unknown,
};

const char* cef_file_dialog_permission_decision_label(CefFileDialogPermissionDecision decision);

const char* cef_file_dialog_operation_label(CefFileDialogOperation operation);

/// Locked file dialog policy diagnostics (not wired to live CEF callbacks).
struct CefFileDialogPolicySummary {
  bool cef_file_dialog_policy_present = true;
  std::string cef_file_dialog_permission_default = "deny";
  std::string cef_file_dialog_permission_enforcement_mode = "locked_scaffold";
  bool cef_file_dialog_handler_hook_wired = false;
  bool cef_file_dialog_open_file_allowed = false;
  bool cef_file_dialog_open_multiple_files_allowed = false;
  bool cef_file_dialog_open_directory_allowed = false;
  bool cef_file_dialog_save_file_allowed = false;
  bool cef_file_dialog_upload_file_allowed = false;
  bool cef_file_dialog_native_chooser_allowed = false;
  bool cef_file_dialog_permission_allows_file_dialogs = false;
};

/// Result from placeholder file dialog evaluation.
struct CefFileDialogPlaceholderResult {
  CefFileDialogPermissionDecision decision = CefFileDialogPermissionDecision::Deny;
  CefFileDialogOperation operation = CefFileDialogOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool file_dialog_allowed = false;
  bool native_chooser_shown = false;
};

CefFileDialogPolicySummary build_cef_file_dialog_policy_summary();

CefFileDialogPolicySummary apply_cef_file_dialog_scaffold_defaults(
    CefFileDialogPolicySummary summary);

void print_cef_file_dialog_policy_report(std::ostream& output,
                                         const CefFileDialogPolicySummary& summary);

/// Documents future CefDialogHandler / file upload wiring without showing native dialogs.
class CefFileDialogPolicyScaffold {
 public:
  static CefFileDialogPolicySummary locked_defaults();

  /// Returns true when default policy denies file dialogs for private alpha.
  static bool denies_file_dialogs_by_default(const CefFileDialogPolicySummary& summary);

  /// Placeholder open-file / open-directory check (always deny under locked defaults).
  static CefFileDialogPlaceholderResult evaluate_file_dialog_placeholder(
      CefFileDialogOperation operation);

  /// Placeholder file upload / input[type=file] check (always deny under locked defaults).
  static CefFileDialogPlaceholderResult evaluate_file_upload_placeholder(
      const std::string& origin_label = "");

  /// Placeholder save-file dialog check (always deny under locked defaults).
  static CefFileDialogPlaceholderResult evaluate_save_dialog_placeholder(
      const std::string& suggested_filename = "");
};

}  // namespace ltor_cef
