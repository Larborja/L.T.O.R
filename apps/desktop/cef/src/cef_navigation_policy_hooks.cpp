#include "ltor_cef/cef_navigation_policy_hooks.hpp"

#include <ostream>

namespace ltor_cef {

CefNavigationPolicyHooksSummary build_cef_navigation_policy_hooks_summary() {
  return apply_cef_navigation_policy_scaffold_defaults(
      CefNavigationPolicyHookScaffold::locked_defaults());
}

CefNavigationPolicyHooksSummary apply_cef_navigation_policy_scaffold_defaults(
    CefNavigationPolicyHooksSummary summary) {
  summary.cef_navigation_policy_hooks_present = true;
  summary.cef_navigation_default_action = "block_external_until_tor_ready";
  summary.cef_resource_load_policy = "block_external_until_tor_ready";
  summary.cef_popup_policy = "block";
  summary.cef_download_policy = "block";
  summary.cef_external_protocol_policy = "block";
  summary.cef_permission_prompt_policy = "deny";
  summary.cef_local_file_policy = "allow_packaged_start_page_only";
  summary.cef_policy_enforcement_mode = "locked_scaffold";
  summary.cef_policy_allows_external_browsing = false;
  summary.hook_coverage = CefNavigationPolicyHookCoverage{};
  return summary;
}

void print_cef_navigation_policy_hooks_report(
    std::ostream& output,
    const CefNavigationPolicyHooksSummary& summary) {
  output << "\n== CEF navigation/policy hooks (locked scaffold) ==\n";
  output << "  cef_navigation_policy_hooks_present: "
         << (summary.cef_navigation_policy_hooks_present ? "true" : "false") << '\n';
  output << "  cef_navigation_default_action: " << summary.cef_navigation_default_action
         << '\n';
  output << "  cef_resource_load_policy: " << summary.cef_resource_load_policy << '\n';
  output << "  cef_popup_policy: " << summary.cef_popup_policy << '\n';
  output << "  cef_download_policy: " << summary.cef_download_policy << '\n';
  output << "  cef_external_protocol_policy: " << summary.cef_external_protocol_policy
         << '\n';
  output << "  cef_permission_prompt_policy: " << summary.cef_permission_prompt_policy
         << '\n';
  output << "  cef_local_file_policy: " << summary.cef_local_file_policy << '\n';
  output << "  cef_policy_enforcement_mode: " << summary.cef_policy_enforcement_mode
         << '\n';
  output << "  cef_policy_allows_external_browsing: "
         << (summary.cef_policy_allows_external_browsing ? "true" : "false") << '\n';
  output << "  hook_coverage.navigation_requests: "
         << (summary.hook_coverage.navigation_requests ? "true" : "false") << '\n';
  output << "  hook_coverage.resource_loads: "
         << (summary.hook_coverage.resource_loads ? "true" : "false") << '\n';
  output << "  hook_coverage.popups_new_windows: "
         << (summary.hook_coverage.popups_new_windows ? "true" : "false") << '\n';
  output << "  hook_coverage.downloads: "
         << (summary.hook_coverage.downloads ? "true" : "false") << '\n';
  output << "  hook_coverage.external_protocols: "
         << (summary.hook_coverage.external_protocols ? "true" : "false") << '\n';
  output << "  hook_coverage.permission_prompts: "
         << (summary.hook_coverage.permission_prompts ? "true" : "false") << '\n';
  output << "  hook_coverage.local_file_access: "
         << (summary.hook_coverage.local_file_access ? "true" : "false") << '\n';
  output << "  Note: policy hooks are scaffolded only; CEF callbacks are not registered.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: packaged local start pages may pass placeholder gates only.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefNavigationPolicyHooksSummary CefNavigationPolicyHookScaffold::locked_defaults() {
  CefNavigationPolicyHooksSummary summary;
  summary.cef_navigation_policy_hooks_present = true;
  summary.hook_coverage.navigation_requests = true;
  summary.hook_coverage.resource_loads = true;
  summary.hook_coverage.popups_new_windows = true;
  summary.hook_coverage.downloads = true;
  summary.hook_coverage.external_protocols = true;
  summary.hook_coverage.permission_prompts = true;
  summary.hook_coverage.local_file_access = true;
  return apply_cef_navigation_policy_scaffold_defaults(std::move(summary));
}

bool CefNavigationPolicyHookScaffold::keeps_external_browsing_locked(
    const CefNavigationPolicyHooksSummary& summary) {
  return !summary.cef_policy_allows_external_browsing
         && summary.cef_navigation_default_action == "block_external_until_tor_ready"
         && summary.cef_resource_load_policy == "block_external_until_tor_ready"
         && summary.cef_popup_policy == "block"
         && summary.cef_download_policy == "block"
         && summary.cef_external_protocol_policy == "block"
         && summary.cef_permission_prompt_policy == "deny"
         && summary.cef_policy_enforcement_mode == "locked_scaffold";
}

bool CefNavigationPolicyHookScaffold::allows_packaged_start_page_only(
    const CefNavigationPolicyHooksSummary& summary) {
  return summary.cef_local_file_policy == "allow_packaged_start_page_only";
}

}  // namespace ltor_cef
