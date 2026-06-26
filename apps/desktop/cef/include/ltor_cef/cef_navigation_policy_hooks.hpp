#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Planned CEF handler coverage for future policy enforcement (scaffold only).
struct CefNavigationPolicyHookCoverage {
  bool navigation_requests = true;
  bool resource_loads = true;
  bool popups_new_windows = true;
  bool downloads = true;
  bool external_protocols = true;
  bool permission_prompts = true;
  bool local_file_access = true;
};

/// Locked CEF navigation/policy hook diagnostics (not wired to live CEF callbacks).
struct CefNavigationPolicyHooksSummary {
  bool cef_navigation_policy_hooks_present = true;
  std::string cef_navigation_default_action = "block_external_until_tor_ready";
  std::string cef_resource_load_policy = "block_external_until_tor_ready";
  std::string cef_popup_policy = "block";
  std::string cef_download_policy = "block";
  std::string cef_external_protocol_policy = "block";
  std::string cef_permission_prompt_policy = "deny";
  std::string cef_local_file_policy = "allow_packaged_start_page_only";
  std::string cef_policy_enforcement_mode = "locked_scaffold";
  bool cef_policy_allows_external_browsing = false;
  CefNavigationPolicyHookCoverage hook_coverage;
};

/// Default locked policy hook summary for CI-safe reporting.
CefNavigationPolicyHooksSummary build_cef_navigation_policy_hooks_summary();

/// Applies locked scaffold defaults (no external browsing unlock).
CefNavigationPolicyHooksSummary apply_cef_navigation_policy_scaffold_defaults(
    CefNavigationPolicyHooksSummary summary);

void print_cef_navigation_policy_hooks_report(std::ostream& output,
                                              const CefNavigationPolicyHooksSummary& summary);

/// Documents future CEF handler wiring without registering callbacks or making network calls.
class CefNavigationPolicyHookScaffold {
 public:
  static CefNavigationPolicyHooksSummary locked_defaults();

  /// Returns true when all default policies keep external browsing blocked/deferred.
  static bool keeps_external_browsing_locked(const CefNavigationPolicyHooksSummary& summary);

  /// Returns true when packaged local start pages remain allowed under local file policy.
  static bool allows_packaged_start_page_only(const CefNavigationPolicyHooksSummary& summary);
};

}  // namespace ltor_cef
