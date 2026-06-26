#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Download permission decision for CEF OnBeforeDownload scaffolding (not live enforcement).
enum class CefDownloadPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_download_permission_decision_label(CefDownloadPermissionDecision decision);

/// Locked download permission policy diagnostics (not wired to live CEF callbacks).
struct CefDownloadPermissionPolicySummary {
  bool cef_download_permission_policy_present = true;
  std::string cef_download_permission_default = "deny";
  std::string cef_download_permission_enforcement_mode = "locked_scaffold";
  bool cef_download_handler_hook_wired = false;
  bool cef_download_save_dialog_allowed = false;
  bool cef_download_auto_open_allowed = false;
  bool cef_download_metadata_persistence_allowed = false;
  bool cef_download_allows_external_urls = false;
  bool cef_download_permission_allows_downloads = false;
};

/// Result from placeholder OnBeforeDownload permission evaluation.
struct CefDownloadPermissionPlaceholderResult {
  CefDownloadPermissionDecision decision = CefDownloadPermissionDecision::Deny;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool save_dialog_allowed = false;
  bool auto_open_allowed = false;
  bool metadata_persistence_allowed = false;
};

CefDownloadPermissionPolicySummary build_cef_download_permission_policy_summary();

CefDownloadPermissionPolicySummary apply_cef_download_permission_scaffold_defaults(
    CefDownloadPermissionPolicySummary summary);

void print_cef_download_permission_policy_report(
    std::ostream& output,
    const CefDownloadPermissionPolicySummary& summary);

/// Documents future CefDownloadHandler wiring without save dialogs or network calls.
class CefDownloadPermissionPolicyScaffold {
 public:
  static CefDownloadPermissionPolicySummary locked_defaults();

  /// Returns true when default policy denies downloads for private alpha.
  static bool denies_downloads_by_default(const CefDownloadPermissionPolicySummary& summary);

  /// Placeholder OnBeforeDownload permission check (always deny under locked defaults).
  static CefDownloadPermissionPlaceholderResult evaluate_on_before_download_placeholder(
      const std::string& url);
};

}  // namespace ltor_cef
