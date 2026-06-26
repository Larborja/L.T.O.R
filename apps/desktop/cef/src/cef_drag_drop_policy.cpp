#include "ltor_cef/cef_drag_drop_policy.hpp"

namespace ltor_cef {

const char* cef_drag_drop_permission_decision_label(CefDragDropPermissionDecision decision) {
  switch (decision) {
    case CefDragDropPermissionDecision::Deny:
      return "deny";
    case CefDragDropPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_drag_drop_operation_label(CefDragDropOperation operation) {
  switch (operation) {
    case CefDragDropOperation::FileDrop:
      return "file_drop";
    case CefDragDropOperation::UrlDrop:
      return "url_drop";
    case CefDragDropOperation::TextDrop:
      return "text_drop";
    case CefDragDropOperation::HtmlDrop:
      return "html_drop";
    case CefDragDropOperation::DragIn:
      return "drag_in";
    case CefDragDropOperation::DragOut:
      return "drag_out";
    case CefDragDropOperation::DragOutDownload:
      return "drag_out_download";
    case CefDragDropOperation::ExternalNavigationDrop:
      return "external_navigation_drop";
    case CefDragDropOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefDragDropPolicySummary build_cef_drag_drop_policy_summary() {
  return apply_cef_drag_drop_scaffold_defaults(CefDragDropPolicyScaffold::locked_defaults());
}

CefDragDropPolicySummary apply_cef_drag_drop_scaffold_defaults(CefDragDropPolicySummary summary) {
  summary.cef_drag_drop_policy_present = true;
  summary.cef_drag_drop_permission_default = "deny";
  summary.cef_drag_drop_permission_enforcement_mode = "locked_scaffold";
  summary.cef_drag_drop_handler_hook_wired = false;
  summary.cef_drag_drop_file_drop_allowed = false;
  summary.cef_drag_drop_url_drop_allowed = false;
  summary.cef_drag_drop_text_drop_allowed = false;
  summary.cef_drag_drop_html_drop_allowed = false;
  summary.cef_drag_drop_drag_in_allowed = false;
  summary.cef_drag_drop_drag_out_allowed = false;
  summary.cef_drag_drop_drag_out_download_allowed = false;
  summary.cef_drag_drop_external_navigation_drop_allowed = false;
  summary.cef_drag_drop_local_file_read_allowed = false;
  summary.cef_drag_drop_native_prompt_allowed = false;
  summary.cef_drag_drop_permission_allows_drag_drop = false;
  return summary;
}

void print_cef_drag_drop_policy_report(std::ostream& output,
                                       const CefDragDropPolicySummary& summary) {
  output << "\n== CEF drag-and-drop policy (locked scaffold) ==\n";
  output << "  cef_drag_drop_policy_present: "
         << (summary.cef_drag_drop_policy_present ? "true" : "false") << '\n';
  output << "  cef_drag_drop_permission_default: " << summary.cef_drag_drop_permission_default
         << '\n';
  output << "  cef_drag_drop_permission_enforcement_mode: "
         << summary.cef_drag_drop_permission_enforcement_mode << '\n';
  output << "  cef_drag_drop_handler_hook_wired: "
         << (summary.cef_drag_drop_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_drag_drop_file_drop_allowed: "
         << (summary.cef_drag_drop_file_drop_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_url_drop_allowed: "
         << (summary.cef_drag_drop_url_drop_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_text_drop_allowed: "
         << (summary.cef_drag_drop_text_drop_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_html_drop_allowed: "
         << (summary.cef_drag_drop_html_drop_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_drag_in_allowed: "
         << (summary.cef_drag_drop_drag_in_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_drag_out_allowed: "
         << (summary.cef_drag_drop_drag_out_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_drag_out_download_allowed: "
         << (summary.cef_drag_drop_drag_out_download_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_external_navigation_drop_allowed: "
         << (summary.cef_drag_drop_external_navigation_drop_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_local_file_read_allowed: "
         << (summary.cef_drag_drop_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_native_prompt_allowed: "
         << (summary.cef_drag_drop_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_drag_drop_permission_allows_drag_drop: "
         << (summary.cef_drag_drop_permission_allows_drag_drop ? "true" : "false") << '\n';
  output << "  Note: drag-and-drop policy is scaffolded only; drag/drop callbacks are not wired.\n";
  output << "  Note: file, URL, text, and HTML drops are denied/suppressed by default.\n";
  output << "  Note: drag-out and drag-out-download paths are denied by default.\n";
  output << "  Note: local file paths are not read from drag/drop in private alpha.\n";
  output << "  Note: dropped URLs cannot trigger external browsing/navigation.\n";
  output << "  Note: no native drag/drop permission prompts in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefDragDropPolicySummary CefDragDropPolicyScaffold::locked_defaults() {
  CefDragDropPolicySummary summary;
  summary.cef_drag_drop_policy_present = true;
  return apply_cef_drag_drop_scaffold_defaults(std::move(summary));
}

bool CefDragDropPolicyScaffold::denies_drag_drop_by_default(
    const CefDragDropPolicySummary& summary) {
  return summary.cef_drag_drop_policy_present
         && summary.cef_drag_drop_permission_default == "deny"
         && summary.cef_drag_drop_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_drag_drop_handler_hook_wired
         && !summary.cef_drag_drop_file_drop_allowed
         && !summary.cef_drag_drop_url_drop_allowed
         && !summary.cef_drag_drop_text_drop_allowed
         && !summary.cef_drag_drop_html_drop_allowed
         && !summary.cef_drag_drop_drag_in_allowed
         && !summary.cef_drag_drop_drag_out_allowed
         && !summary.cef_drag_drop_drag_out_download_allowed
         && !summary.cef_drag_drop_external_navigation_drop_allowed
         && !summary.cef_drag_drop_local_file_read_allowed
         && !summary.cef_drag_drop_native_prompt_allowed
         && !summary.cef_drag_drop_permission_allows_drag_drop;
}

namespace {

CefDragDropPlaceholderResult make_deny_result(CefDragDropOperation operation,
                                              const std::string& reason_code,
                                              const std::string& user_safe_message) {
  return CefDragDropPlaceholderResult{
      CefDragDropPermissionDecision::Deny,
      operation,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
      false,
      false,
      false,
  };
}

const char* drag_drop_deny_message(CefDragDropOperation operation) {
  switch (operation) {
    case CefDragDropOperation::FileDrop:
      return "File drops are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::UrlDrop:
      return "URL drops are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::TextDrop:
      return "Text drops are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::HtmlDrop:
      return "HTML drops are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::DragIn:
      return "Drag-in operations are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::DragOut:
      return "Drag-out operations are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::DragOutDownload:
      return "Drag-out downloads are blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::ExternalNavigationDrop:
      return "Navigation from dropped URLs is blocked by default in the private alpha scaffold.";
    case CefDragDropOperation::Unknown:
      return "Drag-and-drop is blocked by default in the private alpha scaffold.";
  }
  return "Drag-and-drop is blocked by default in the private alpha scaffold.";
}

std::string drag_drop_reason_code(CefDragDropOperation operation) {
  return std::string("drag_drop_") + cef_drag_drop_operation_label(operation) + "_denied_default";
}

}  // namespace

CefDragDropPlaceholderResult CefDragDropPolicyScaffold::evaluate_drag_enter_placeholder(
    CefDragDropOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      operation,
      drag_drop_reason_code(operation),
      drag_drop_deny_message(operation));
}

CefDragDropPlaceholderResult CefDragDropPolicyScaffold::evaluate_drag_over_placeholder(
    CefDragDropOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      operation,
      drag_drop_reason_code(operation),
      drag_drop_deny_message(operation));
}

CefDragDropPlaceholderResult CefDragDropPolicyScaffold::evaluate_drop_placeholder(
    CefDragDropOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      operation,
      drag_drop_reason_code(operation),
      drag_drop_deny_message(operation));
}

CefDragDropPlaceholderResult CefDragDropPolicyScaffold::evaluate_drag_out_placeholder(
    CefDragDropOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      operation,
      drag_drop_reason_code(operation),
      drag_drop_deny_message(operation));
}

}  // namespace ltor_cef
