#include "ltor_cef/cef_context_menu_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_context_menu_command_kind_label(CefContextMenuCommandKind kind) {
  switch (kind) {
    case CefContextMenuCommandKind::OpenLink:
      return "open_link";
    case CefContextMenuCommandKind::SavePage:
      return "save_page";
    case CefContextMenuCommandKind::Download:
      return "download";
    case CefContextMenuCommandKind::CopyLink:
      return "copy_link";
    case CefContextMenuCommandKind::InspectElement:
      return "inspect_element";
    case CefContextMenuCommandKind::Print:
      return "print";
    case CefContextMenuCommandKind::ViewSource:
      return "view_source";
    case CefContextMenuCommandKind::OpenInNewTab:
      return "open_in_new_tab";
    case CefContextMenuCommandKind::OpenInNewWindow:
      return "open_in_new_window";
    case CefContextMenuCommandKind::SystemBrowser:
      return "system_browser";
  }
  return "unknown";
}

const char* cef_context_menu_permission_decision_label(
    CefContextMenuPermissionDecision decision) {
  switch (decision) {
    case CefContextMenuPermissionDecision::Deny:
      return "deny";
    case CefContextMenuPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefContextMenuPolicySummary build_cef_context_menu_policy_summary() {
  return apply_cef_context_menu_scaffold_defaults(
      CefContextMenuPolicyScaffold::locked_defaults());
}

CefContextMenuPolicySummary apply_cef_context_menu_scaffold_defaults(
    CefContextMenuPolicySummary summary) {
  summary.cef_context_menu_policy_present = true;
  summary.cef_context_menu_permission_default = "suppress";
  summary.cef_context_menu_permission_enforcement_mode = "locked_scaffold";
  summary.cef_context_menu_handler_hook_wired = false;
  summary.cef_context_menu_display_allowed = false;
  summary.cef_context_menu_navigation_commands_allowed = false;
  summary.cef_context_menu_save_download_commands_allowed = false;
  summary.cef_context_menu_copy_link_commands_allowed = false;
  summary.cef_context_menu_inspect_devtools_allowed = false;
  summary.cef_context_menu_print_view_source_allowed = false;
  summary.cef_context_menu_open_new_tab_window_allowed = false;
  summary.cef_context_menu_system_browser_allowed = false;
  summary.cef_context_menu_permission_allows_menus = false;
  return summary;
}

void print_cef_context_menu_policy_report(std::ostream& output,
                                          const CefContextMenuPolicySummary& summary) {
  output << "\n== CEF context menu policy (locked scaffold) ==\n";
  output << "  cef_context_menu_policy_present: "
         << (summary.cef_context_menu_policy_present ? "true" : "false") << '\n';
  output << "  cef_context_menu_permission_default: "
         << summary.cef_context_menu_permission_default << '\n';
  output << "  cef_context_menu_permission_enforcement_mode: "
         << summary.cef_context_menu_permission_enforcement_mode << '\n';
  output << "  cef_context_menu_handler_hook_wired: "
         << (summary.cef_context_menu_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_context_menu_display_allowed: "
         << (summary.cef_context_menu_display_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_navigation_commands_allowed: "
         << (summary.cef_context_menu_navigation_commands_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_save_download_commands_allowed: "
         << (summary.cef_context_menu_save_download_commands_allowed ? "true" : "false")
         << '\n';
  output << "  cef_context_menu_copy_link_commands_allowed: "
         << (summary.cef_context_menu_copy_link_commands_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_inspect_devtools_allowed: "
         << (summary.cef_context_menu_inspect_devtools_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_print_view_source_allowed: "
         << (summary.cef_context_menu_print_view_source_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_open_new_tab_window_allowed: "
         << (summary.cef_context_menu_open_new_tab_window_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_system_browser_allowed: "
         << (summary.cef_context_menu_system_browser_allowed ? "true" : "false") << '\n';
  output << "  cef_context_menu_permission_allows_menus: "
         << (summary.cef_context_menu_permission_allows_menus ? "true" : "false") << '\n';
  output << "  Note: context menu policy is scaffolded only; CefContextMenuHandler is not wired.\n";
  output << "  Note: right-click menus and commands are suppressed by default in private alpha.\n";
  output << "  Note: no open/save/download/copy-link/inspect/print/view-source menu actions.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefContextMenuPolicySummary CefContextMenuPolicyScaffold::locked_defaults() {
  CefContextMenuPolicySummary summary;
  summary.cef_context_menu_policy_present = true;
  return apply_cef_context_menu_scaffold_defaults(std::move(summary));
}

bool CefContextMenuPolicyScaffold::suppresses_context_menus_by_default(
    const CefContextMenuPolicySummary& summary) {
  return summary.cef_context_menu_policy_present
         && summary.cef_context_menu_permission_default == "suppress"
         && summary.cef_context_menu_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_context_menu_handler_hook_wired
         && !summary.cef_context_menu_display_allowed
         && !summary.cef_context_menu_navigation_commands_allowed
         && !summary.cef_context_menu_save_download_commands_allowed
         && !summary.cef_context_menu_copy_link_commands_allowed
         && !summary.cef_context_menu_inspect_devtools_allowed
         && !summary.cef_context_menu_print_view_source_allowed
         && !summary.cef_context_menu_open_new_tab_window_allowed
         && !summary.cef_context_menu_system_browser_allowed
         && !summary.cef_context_menu_permission_allows_menus;
}

CefContextMenuPlaceholderResult
CefContextMenuPolicyScaffold::evaluate_on_before_context_menu_placeholder(
    const std::string& page_url) {
  (void)page_url;
  return CefContextMenuPlaceholderResult{
      CefContextMenuPermissionDecision::Deny,
      "context_menu_suppressed_default",
      "Context menus are suppressed by default in the private alpha scaffold.",
      true,
      true,
      false,
      false,
  };
}

CefContextMenuPlaceholderResult
CefContextMenuPolicyScaffold::evaluate_on_context_menu_command_placeholder(
    CefContextMenuCommandKind command,
    const std::string& link_url) {
  (void)command;
  (void)link_url;
  return CefContextMenuPlaceholderResult{
      CefContextMenuPermissionDecision::Deny,
      "context_menu_command_denied_default",
      "Context menu commands are blocked by default in the private alpha scaffold.",
      true,
      true,
      false,
      false,
  };
}

}  // namespace ltor_cef
