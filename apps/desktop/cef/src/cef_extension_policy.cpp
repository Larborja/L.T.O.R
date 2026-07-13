#include "ltor_cef/cef_extension_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_extension_permission_decision_label(CefExtensionPermissionDecision decision) {
  switch (decision) {
    case CefExtensionPermissionDecision::Deny:
      return "deny";
    case CefExtensionPermissionDecision::Block:
      return "block";
    case CefExtensionPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_extension_operation_label(CefExtensionOperation operation) {
  switch (operation) {
    case CefExtensionOperation::ExtensionLoad:
      return "extension_load";
    case CefExtensionOperation::UnpackedExtensionLoad:
      return "unpacked_extension_load";
    case CefExtensionOperation::PackedExtensionLoad:
      return "packed_extension_load";
    case CefExtensionOperation::ExtensionInstall:
      return "extension_install";
    case CefExtensionOperation::ExtensionUpdate:
      return "extension_update";
    case CefExtensionOperation::ExtensionPermissionRequest:
      return "extension_permission_request";
    case CefExtensionOperation::ExtensionBackgroundPage:
      return "extension_background_page";
    case CefExtensionOperation::ExtensionBackgroundWorker:
      return "extension_background_worker";
    case CefExtensionOperation::ExtensionContentScript:
      return "extension_content_script";
    case CefExtensionOperation::ExtensionStorage:
      return "extension_storage";
    case CefExtensionOperation::ExtensionNetworkRequest:
      return "extension_network_request";
    case CefExtensionOperation::ExtensionNativeMessaging:
      return "extension_native_messaging";
    case CefExtensionOperation::ExtensionFileAccess:
      return "extension_file_access";
    case CefExtensionOperation::ExtensionDevtoolsPanel:
      return "extension_devtools_panel";
    case CefExtensionOperation::ExtensionManagementUi:
      return "extension_management_ui";
    case CefExtensionOperation::ExtensionEnumeration:
      return "extension_enumeration";
    case CefExtensionOperation::ExtensionImport:
      return "extension_import";
    case CefExtensionOperation::ExtensionExport:
      return "extension_export";
    case CefExtensionOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefExtensionPolicySummary build_cef_extension_policy_summary() {
  return apply_cef_extension_scaffold_defaults(CefExtensionPolicyScaffold::locked_defaults());
}

CefExtensionPolicySummary apply_cef_extension_scaffold_defaults(CefExtensionPolicySummary summary) {
  summary.cef_extension_policy_present = true;
  summary.cef_extension_permission_default = "deny";
  summary.cef_extension_permission_enforcement_mode = "locked_scaffold";
  summary.cef_extension_handler_hook_wired = false;
  summary.cef_extension_load_allowed = false;
  summary.cef_unpacked_extension_load_allowed = false;
  summary.cef_packed_extension_load_allowed = false;
  summary.cef_extension_install_allowed = false;
  summary.cef_extension_update_allowed = false;
  summary.cef_extension_permission_request_allowed = false;
  summary.cef_extension_background_page_allowed = false;
  summary.cef_extension_background_worker_allowed = false;
  summary.cef_extension_content_script_allowed = false;
  summary.cef_extension_storage_allowed = false;
  summary.cef_extension_network_request_allowed = false;
  summary.cef_extension_native_messaging_allowed = false;
  summary.cef_extension_file_access_allowed = false;
  summary.cef_extension_devtools_panel_allowed = false;
  summary.cef_extension_management_ui_allowed = false;
  summary.cef_extension_enumeration_allowed = false;
  summary.cef_extension_import_allowed = false;
  summary.cef_extension_export_allowed = false;
  summary.cef_extension_persistence_allowed = false;
  summary.cef_extension_local_file_read_allowed = false;
  summary.cef_extension_local_file_write_allowed = false;
  summary.cef_extension_permission_allows_extensions = false;
  return summary;
}

void print_cef_extension_policy_report(std::ostream& output,
                                       const CefExtensionPolicySummary& summary) {
  output << "\n== CEF extension policy (locked scaffold) ==\n";
  output << "  cef_extension_policy_present: "
         << (summary.cef_extension_policy_present ? "true" : "false") << '\n';
  output << "  cef_extension_permission_default: " << summary.cef_extension_permission_default
         << '\n';
  output << "  cef_extension_permission_enforcement_mode: "
         << summary.cef_extension_permission_enforcement_mode << '\n';
  output << "  cef_extension_handler_hook_wired: "
         << (summary.cef_extension_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_extension_load_allowed: "
         << (summary.cef_extension_load_allowed ? "true" : "false") << '\n';
  output << "  cef_unpacked_extension_load_allowed: "
         << (summary.cef_unpacked_extension_load_allowed ? "true" : "false") << '\n';
  output << "  cef_packed_extension_load_allowed: "
         << (summary.cef_packed_extension_load_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_install_allowed: "
         << (summary.cef_extension_install_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_update_allowed: "
         << (summary.cef_extension_update_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_permission_request_allowed: "
         << (summary.cef_extension_permission_request_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_background_page_allowed: "
         << (summary.cef_extension_background_page_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_background_worker_allowed: "
         << (summary.cef_extension_background_worker_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_content_script_allowed: "
         << (summary.cef_extension_content_script_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_storage_allowed: "
         << (summary.cef_extension_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_network_request_allowed: "
         << (summary.cef_extension_network_request_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_native_messaging_allowed: "
         << (summary.cef_extension_native_messaging_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_file_access_allowed: "
         << (summary.cef_extension_file_access_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_devtools_panel_allowed: "
         << (summary.cef_extension_devtools_panel_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_management_ui_allowed: "
         << (summary.cef_extension_management_ui_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_enumeration_allowed: "
         << (summary.cef_extension_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_import_allowed: "
         << (summary.cef_extension_import_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_export_allowed: "
         << (summary.cef_extension_export_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_persistence_allowed: "
         << (summary.cef_extension_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_local_file_read_allowed: "
         << (summary.cef_extension_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_local_file_write_allowed: "
         << (summary.cef_extension_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_extension_permission_allows_extensions: "
         << (summary.cef_extension_permission_allows_extensions ? "true" : "false") << '\n';
  output << "  Note: extension policy is scaffolded only; live extension callbacks are not "
            "wired.\n";
  output << "  Note: extension loading, install/update, and permission requests are blocked by "
            "default.\n";
  output << "  Note: content scripts, background pages/workers, native messaging, and extension "
            "storage remain blocked.\n";
  output << "  Note: no extension allowlists or extension persistence paths in private alpha.\n";
  output << "  Note: no local file reads/writes from extension paths.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefExtensionPolicySummary CefExtensionPolicyScaffold::locked_defaults() {
  CefExtensionPolicySummary summary;
  summary.cef_extension_policy_present = true;
  return apply_cef_extension_scaffold_defaults(std::move(summary));
}

bool CefExtensionPolicyScaffold::blocks_extensions_by_default(
    const CefExtensionPolicySummary& summary) {
  return summary.cef_extension_policy_present
         && summary.cef_extension_permission_default == "deny"
         && summary.cef_extension_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_extension_handler_hook_wired
         && !summary.cef_extension_load_allowed
         && !summary.cef_unpacked_extension_load_allowed
         && !summary.cef_packed_extension_load_allowed
         && !summary.cef_extension_install_allowed
         && !summary.cef_extension_update_allowed
         && !summary.cef_extension_permission_request_allowed
         && !summary.cef_extension_background_page_allowed
         && !summary.cef_extension_background_worker_allowed
         && !summary.cef_extension_content_script_allowed
         && !summary.cef_extension_storage_allowed
         && !summary.cef_extension_network_request_allowed
         && !summary.cef_extension_native_messaging_allowed
         && !summary.cef_extension_file_access_allowed
         && !summary.cef_extension_devtools_panel_allowed
         && !summary.cef_extension_management_ui_allowed
         && !summary.cef_extension_enumeration_allowed
         && !summary.cef_extension_import_allowed
         && !summary.cef_extension_export_allowed
         && !summary.cef_extension_persistence_allowed
         && !summary.cef_extension_local_file_read_allowed
         && !summary.cef_extension_local_file_write_allowed
         && !summary.cef_extension_permission_allows_extensions;
}

namespace {

CefExtensionPlaceholderResult make_block_result(CefExtensionOperation operation,
                                              const std::string& reason_code,
                                              const std::string& user_safe_message) {
  return CefExtensionPlaceholderResult{
      CefExtensionPermissionDecision::Block,
      operation,
      reason_code,
      user_safe_message,
      true,
      true,
      false,
      false,
      false,
      false,
  };
}

const char* extension_block_message(CefExtensionOperation operation) {
  switch (operation) {
    case CefExtensionOperation::ExtensionLoad:
      return "Extension loading is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::UnpackedExtensionLoad:
      return "Unpacked extension loading is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::PackedExtensionLoad:
      return "Packed extension loading is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionInstall:
      return "Extension install is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionUpdate:
      return "Extension update is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionPermissionRequest:
      return "Extension permission requests are blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionBackgroundPage:
      return "Extension background pages are blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionBackgroundWorker:
      return "Extension background workers are blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionContentScript:
      return "Extension content scripts are blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionStorage:
      return "Extension storage is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionNetworkRequest:
      return "Extension network requests are blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionNativeMessaging:
      return "Extension native messaging is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionFileAccess:
      return "Extension file access is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionDevtoolsPanel:
      return "Extension DevTools panels are blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionManagementUi:
      return "Extension management UI is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionEnumeration:
      return "Extension enumeration is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionImport:
      return "Extension import is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::ExtensionExport:
      return "Extension export is blocked by default in the private alpha scaffold.";
    case CefExtensionOperation::Unknown:
      return "Extension access is blocked by default in the private alpha scaffold.";
  }
  return "Extension access is blocked by default in the private alpha scaffold.";
}

std::string extension_reason_code(CefExtensionOperation operation) {
  return std::string("extension_") + cef_extension_operation_label(operation) + "_blocked_default";
}

}  // namespace

CefExtensionPlaceholderResult CefExtensionPolicyScaffold::evaluate_extension_load_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefExtensionOperation::ExtensionLoad,
      "extension_load_blocked_default",
      "Extension loading is blocked by default in the private alpha scaffold.");
}

CefExtensionPlaceholderResult CefExtensionPolicyScaffold::evaluate_extension_install_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefExtensionOperation::ExtensionInstall,
      "extension_install_blocked_default",
      "Extension install is blocked by default in the private alpha scaffold.");
}

CefExtensionPlaceholderResult CefExtensionPolicyScaffold::evaluate_extension_permission_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefExtensionOperation::ExtensionPermissionRequest,
      "extension_permission_request_blocked_default",
      "Extension permission requests are blocked by default in the private alpha scaffold.");
}

CefExtensionPlaceholderResult
CefExtensionPolicyScaffold::evaluate_extension_content_script_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefExtensionOperation::ExtensionContentScript,
      "extension_content_script_blocked_default",
      "Extension content scripts are blocked by default in the private alpha scaffold.");
}

CefExtensionPlaceholderResult
CefExtensionPolicyScaffold::evaluate_extension_native_messaging_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefExtensionOperation::ExtensionNativeMessaging,
      "extension_native_messaging_blocked_default",
      "Extension native messaging is blocked by default in the private alpha scaffold.");
}

CefExtensionPlaceholderResult CefExtensionPolicyScaffold::evaluate_extension_storage_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefExtensionOperation::ExtensionStorage,
      "extension_storage_blocked_default",
      "Extension storage is blocked by default in the private alpha scaffold.");
}

CefExtensionPlaceholderResult CefExtensionPolicyScaffold::evaluate_extension_operation_placeholder(
    CefExtensionOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      operation,
      extension_reason_code(operation),
      extension_block_message(operation));
}

}  // namespace ltor_cef
