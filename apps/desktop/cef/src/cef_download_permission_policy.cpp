#include "ltor_cef/cef_download_permission_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_download_permission_decision_label(CefDownloadPermissionDecision decision) {
  switch (decision) {
    case CefDownloadPermissionDecision::Deny:
      return "deny";
    case CefDownloadPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefDownloadPermissionPolicySummary build_cef_download_permission_policy_summary() {
  return apply_cef_download_permission_scaffold_defaults(
      CefDownloadPermissionPolicyScaffold::locked_defaults());
}

CefDownloadPermissionPolicySummary apply_cef_download_permission_scaffold_defaults(
    CefDownloadPermissionPolicySummary summary) {
  summary.cef_download_permission_policy_present = true;
  summary.cef_download_permission_default = "deny";
  summary.cef_download_permission_enforcement_mode = "locked_scaffold";
  summary.cef_download_handler_hook_wired = false;
  summary.cef_download_save_dialog_allowed = false;
  summary.cef_download_auto_open_allowed = false;
  summary.cef_download_metadata_persistence_allowed = false;
  summary.cef_download_allows_external_urls = false;
  summary.cef_download_permission_allows_downloads = false;
  return summary;
}

void print_cef_download_permission_policy_report(
    std::ostream& output,
    const CefDownloadPermissionPolicySummary& summary) {
  output << "\n== CEF download permission policy (locked scaffold) ==\n";
  output << "  cef_download_permission_policy_present: "
         << (summary.cef_download_permission_policy_present ? "true" : "false") << '\n';
  output << "  cef_download_permission_default: " << summary.cef_download_permission_default
         << '\n';
  output << "  cef_download_permission_enforcement_mode: "
         << summary.cef_download_permission_enforcement_mode << '\n';
  output << "  cef_download_handler_hook_wired: "
         << (summary.cef_download_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_download_save_dialog_allowed: "
         << (summary.cef_download_save_dialog_allowed ? "true" : "false") << '\n';
  output << "  cef_download_auto_open_allowed: "
         << (summary.cef_download_auto_open_allowed ? "true" : "false") << '\n';
  output << "  cef_download_metadata_persistence_allowed: "
         << (summary.cef_download_metadata_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_download_allows_external_urls: "
         << (summary.cef_download_allows_external_urls ? "true" : "false") << '\n';
  output << "  cef_download_permission_allows_downloads: "
         << (summary.cef_download_permission_allows_downloads ? "true" : "false") << '\n';
  output << "  Note: download permission policy is scaffolded only; CefDownloadHandler is not wired.\n";
  output << "  Note: no save dialog, file chooser, or active download flow in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefDownloadPermissionPolicySummary CefDownloadPermissionPolicyScaffold::locked_defaults() {
  CefDownloadPermissionPolicySummary summary;
  summary.cef_download_permission_policy_present = true;
  return apply_cef_download_permission_scaffold_defaults(std::move(summary));
}

bool CefDownloadPermissionPolicyScaffold::denies_downloads_by_default(
    const CefDownloadPermissionPolicySummary& summary) {
  return summary.cef_download_permission_policy_present
         && summary.cef_download_permission_default == "deny"
         && summary.cef_download_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_download_handler_hook_wired
         && !summary.cef_download_save_dialog_allowed
         && !summary.cef_download_auto_open_allowed
         && !summary.cef_download_metadata_persistence_allowed
         && !summary.cef_download_allows_external_urls
         && !summary.cef_download_permission_allows_downloads;
}

CefDownloadPermissionPlaceholderResult
CefDownloadPermissionPolicyScaffold::evaluate_on_before_download_placeholder(
    const std::string& url) {
  (void)url;
  return CefDownloadPermissionPlaceholderResult{
      CefDownloadPermissionDecision::Deny,
      "download_permission_denied_default",
      "Downloads are blocked by default in the private alpha scaffold.",
      true,
      false,
      false,
      false,
  };
}

}  // namespace ltor_cef
