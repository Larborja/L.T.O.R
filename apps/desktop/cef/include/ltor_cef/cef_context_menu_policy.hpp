#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Context menu command kinds covered by the locked scaffold (not live enforcement).
enum class CefContextMenuCommandKind {
  OpenLink,
  SavePage,
  Download,
  CopyLink,
  InspectElement,
  Print,
  ViewSource,
  OpenInNewTab,
  OpenInNewWindow,
  SystemBrowser,
};

const char* cef_context_menu_command_kind_label(CefContextMenuCommandKind kind);

/// Context menu permission decision for CEF context menu scaffolding (not live enforcement).
enum class CefContextMenuPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

const char* cef_context_menu_permission_decision_label(CefContextMenuPermissionDecision decision);

/// Locked context menu permission policy diagnostics (not wired to live CEF callbacks).
struct CefContextMenuPolicySummary {
  bool cef_context_menu_policy_present = true;
  std::string cef_context_menu_permission_default = "suppress";
  std::string cef_context_menu_permission_enforcement_mode = "locked_scaffold";
  bool cef_context_menu_handler_hook_wired = false;
  bool cef_context_menu_display_allowed = false;
  bool cef_context_menu_navigation_commands_allowed = false;
  bool cef_context_menu_save_download_commands_allowed = false;
  bool cef_context_menu_copy_link_commands_allowed = false;
  bool cef_context_menu_inspect_devtools_allowed = false;
  bool cef_context_menu_print_view_source_allowed = false;
  bool cef_context_menu_open_new_tab_window_allowed = false;
  bool cef_context_menu_system_browser_allowed = false;
  bool cef_context_menu_permission_allows_menus = false;
};

/// Result from placeholder OnBeforeContextMenu / OnContextMenuCommand evaluation.
struct CefContextMenuPlaceholderResult {
  CefContextMenuPermissionDecision decision = CefContextMenuPermissionDecision::Deny;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool menu_suppressed = true;
  bool command_executed = false;
  bool native_menu_shown = false;
};

CefContextMenuPolicySummary build_cef_context_menu_policy_summary();

CefContextMenuPolicySummary apply_cef_context_menu_scaffold_defaults(
    CefContextMenuPolicySummary summary);

void print_cef_context_menu_policy_report(std::ostream& output,
                                          const CefContextMenuPolicySummary& summary);

/// Documents future CefContextMenuHandler wiring without native context menus.
class CefContextMenuPolicyScaffold {
 public:
  static CefContextMenuPolicySummary locked_defaults();

  /// Returns true when default policy suppresses/denies context menus for private alpha.
  static bool suppresses_context_menus_by_default(const CefContextMenuPolicySummary& summary);

  /// Placeholder OnBeforeContextMenu check (always suppress under locked defaults).
  static CefContextMenuPlaceholderResult evaluate_on_before_context_menu_placeholder(
      const std::string& page_url);

  /// Placeholder OnContextMenuCommand check (always deny under locked defaults).
  static CefContextMenuPlaceholderResult evaluate_on_context_menu_command_placeholder(
      CefContextMenuCommandKind command,
      const std::string& link_url = "");
};

}  // namespace ltor_cef
