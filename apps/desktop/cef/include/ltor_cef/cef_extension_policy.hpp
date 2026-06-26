#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Extension permission decision for CEF scaffolding (not live enforcement).
enum class CefExtensionPermissionDecision {
  Deny,
  Block,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Extension operation kind for placeholder evaluation.
enum class CefExtensionOperation {
  ExtensionLoad,
  UnpackedExtensionLoad,
  PackedExtensionLoad,
  ExtensionInstall,
  ExtensionUpdate,
  ExtensionPermissionRequest,
  ExtensionBackgroundPage,
  ExtensionBackgroundWorker,
  ExtensionContentScript,
  ExtensionStorage,
  ExtensionNetworkRequest,
  ExtensionNativeMessaging,
  ExtensionFileAccess,
  ExtensionDevtoolsPanel,
  ExtensionManagementUi,
  ExtensionEnumeration,
  ExtensionImport,
  ExtensionExport,
  Unknown,
};

const char* cef_extension_permission_decision_label(CefExtensionPermissionDecision decision);

const char* cef_extension_operation_label(CefExtensionOperation operation);

/// Locked extension policy diagnostics (not wired to live CEF callbacks).
struct CefExtensionPolicySummary {
  bool cef_extension_policy_present = true;
  std::string cef_extension_permission_default = "deny";
  std::string cef_extension_permission_enforcement_mode = "locked_scaffold";
  bool cef_extension_handler_hook_wired = false;
  bool cef_extension_load_allowed = false;
  bool cef_unpacked_extension_load_allowed = false;
  bool cef_packed_extension_load_allowed = false;
  bool cef_extension_install_allowed = false;
  bool cef_extension_update_allowed = false;
  bool cef_extension_permission_request_allowed = false;
  bool cef_extension_background_page_allowed = false;
  bool cef_extension_background_worker_allowed = false;
  bool cef_extension_content_script_allowed = false;
  bool cef_extension_storage_allowed = false;
  bool cef_extension_network_request_allowed = false;
  bool cef_extension_native_messaging_allowed = false;
  bool cef_extension_file_access_allowed = false;
  bool cef_extension_devtools_panel_allowed = false;
  bool cef_extension_management_ui_allowed = false;
  bool cef_extension_enumeration_allowed = false;
  bool cef_extension_import_allowed = false;
  bool cef_extension_export_allowed = false;
  bool cef_extension_persistence_allowed = false;
  bool cef_extension_local_file_read_allowed = false;
  bool cef_extension_local_file_write_allowed = false;
  bool cef_extension_permission_allows_extensions = false;
};

/// Result from placeholder extension evaluation.
struct CefExtensionPlaceholderResult {
  CefExtensionPermissionDecision decision = CefExtensionPermissionDecision::Block;
  CefExtensionOperation operation = CefExtensionOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool blocked = true;
  bool extension_allowed = false;
  bool persistence_enabled = false;
  bool local_file_read = false;
  bool local_file_write = false;
};

CefExtensionPolicySummary build_cef_extension_policy_summary();

CefExtensionPolicySummary apply_cef_extension_scaffold_defaults(CefExtensionPolicySummary summary);

void print_cef_extension_policy_report(std::ostream& output,
                                       const CefExtensionPolicySummary& summary);

/// Documents future extension wiring without loading, install, or persistence.
class CefExtensionPolicyScaffold {
 public:
  static CefExtensionPolicySummary locked_defaults();

  /// Returns true when default policy blocks extension access and persistence.
  static bool blocks_extensions_by_default(const CefExtensionPolicySummary& summary);

  /// Placeholder extension load check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_load_placeholder(
      const std::string& origin_label = "");

  /// Placeholder extension install check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_install_placeholder(
      const std::string& origin_label = "");

  /// Placeholder extension permission check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_permission_placeholder(
      const std::string& origin_label = "");

  /// Placeholder extension content script check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_content_script_placeholder(
      const std::string& origin_label = "");

  /// Placeholder extension native messaging check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_native_messaging_placeholder(
      const std::string& origin_label = "");

  /// Placeholder extension storage check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_storage_placeholder(
      const std::string& origin_label = "");

  /// Placeholder generic extension operation check (always block under locked defaults).
  static CefExtensionPlaceholderResult evaluate_extension_operation_placeholder(
      CefExtensionOperation operation,
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
