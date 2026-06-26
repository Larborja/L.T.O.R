#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Drag-and-drop permission decision for CEF scaffolding (not live enforcement).
enum class CefDragDropPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Drag-and-drop operation kind for placeholder evaluation.
enum class CefDragDropOperation {
  FileDrop,
  UrlDrop,
  TextDrop,
  HtmlDrop,
  DragIn,
  DragOut,
  DragOutDownload,
  ExternalNavigationDrop,
  Unknown,
};

const char* cef_drag_drop_permission_decision_label(CefDragDropPermissionDecision decision);

const char* cef_drag_drop_operation_label(CefDragDropOperation operation);

/// Locked drag-and-drop policy diagnostics (not wired to live CEF callbacks).
struct CefDragDropPolicySummary {
  bool cef_drag_drop_policy_present = true;
  std::string cef_drag_drop_permission_default = "deny";
  std::string cef_drag_drop_permission_enforcement_mode = "locked_scaffold";
  bool cef_drag_drop_handler_hook_wired = false;
  bool cef_drag_drop_file_drop_allowed = false;
  bool cef_drag_drop_url_drop_allowed = false;
  bool cef_drag_drop_text_drop_allowed = false;
  bool cef_drag_drop_html_drop_allowed = false;
  bool cef_drag_drop_drag_in_allowed = false;
  bool cef_drag_drop_drag_out_allowed = false;
  bool cef_drag_drop_drag_out_download_allowed = false;
  bool cef_drag_drop_external_navigation_drop_allowed = false;
  bool cef_drag_drop_local_file_read_allowed = false;
  bool cef_drag_drop_native_prompt_allowed = false;
  bool cef_drag_drop_permission_allows_drag_drop = false;
};

/// Result from placeholder drag-and-drop evaluation.
struct CefDragDropPlaceholderResult {
  CefDragDropPermissionDecision decision = CefDragDropPermissionDecision::Deny;
  CefDragDropOperation operation = CefDragDropOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool drag_drop_allowed = false;
  bool drop_handled = false;
  bool local_file_read = false;
  bool external_navigation_triggered = false;
  bool native_prompt_shown = false;
};

CefDragDropPolicySummary build_cef_drag_drop_policy_summary();

CefDragDropPolicySummary apply_cef_drag_drop_scaffold_defaults(CefDragDropPolicySummary summary);

void print_cef_drag_drop_policy_report(std::ostream& output, const CefDragDropPolicySummary& summary);

/// Documents future drag-and-drop wiring without file reads or external navigation.
class CefDragDropPolicyScaffold {
 public:
  static CefDragDropPolicySummary locked_defaults();

  /// Returns true when default policy denies/suppresses drag-and-drop for private alpha.
  static bool denies_drag_drop_by_default(const CefDragDropPolicySummary& summary);

  /// Placeholder drag enter check (always deny under locked defaults).
  static CefDragDropPlaceholderResult evaluate_drag_enter_placeholder(
      CefDragDropOperation operation = CefDragDropOperation::DragIn,
      const std::string& origin_label = "");

  /// Placeholder drag over check (always deny under locked defaults).
  static CefDragDropPlaceholderResult evaluate_drag_over_placeholder(
      CefDragDropOperation operation = CefDragDropOperation::DragIn,
      const std::string& origin_label = "");

  /// Placeholder drop check (always deny under locked defaults).
  static CefDragDropPlaceholderResult evaluate_drop_placeholder(
      CefDragDropOperation operation,
      const std::string& origin_label = "");

  /// Placeholder drag-out check (always deny under locked defaults).
  static CefDragDropPlaceholderResult evaluate_drag_out_placeholder(
      CefDragDropOperation operation = CefDragDropOperation::DragOut,
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
