#include "ltor_cef/cef_printing_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_printing_permission_decision_label(CefPrintingPermissionDecision decision) {
  switch (decision) {
    case CefPrintingPermissionDecision::Deny:
      return "deny";
    case CefPrintingPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_print_operation_label(CefPrintOperation operation) {
  switch (operation) {
    case CefPrintOperation::PrintDialog:
      return "print_dialog";
    case CefPrintOperation::SilentPrint:
      return "silent_print";
    case CefPrintOperation::PrintToPdf:
      return "print_to_pdf";
    case CefPrintOperation::SystemPrinter:
      return "system_printer";
    case CefPrintOperation::PageSetup:
      return "page_setup";
    case CefPrintOperation::PrintPreview:
      return "print_preview";
    case CefPrintOperation::FileOutputPath:
      return "file_output_path";
    case CefPrintOperation::PdfOutputPath:
      return "pdf_output_path";
    case CefPrintOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefPrintingPolicySummary build_cef_printing_policy_summary() {
  return apply_cef_printing_scaffold_defaults(CefPrintingPolicyScaffold::locked_defaults());
}

CefPrintingPolicySummary apply_cef_printing_scaffold_defaults(CefPrintingPolicySummary summary) {
  summary.cef_printing_policy_present = true;
  summary.cef_printing_permission_default = "deny";
  summary.cef_printing_permission_enforcement_mode = "locked_scaffold";
  summary.cef_printing_handler_hook_wired = false;
  summary.cef_printing_dialog_allowed = false;
  summary.cef_printing_silent_print_allowed = false;
  summary.cef_printing_print_to_pdf_allowed = false;
  summary.cef_printing_system_printer_allowed = false;
  summary.cef_printing_page_setup_allowed = false;
  summary.cef_printing_print_preview_allowed = false;
  summary.cef_printing_file_output_path_allowed = false;
  summary.cef_printing_pdf_output_path_allowed = false;
  summary.cef_printing_native_prompt_allowed = false;
  summary.cef_printing_local_file_output_allowed = false;
  summary.cef_printing_permission_allows_printing = false;
  return summary;
}

void print_cef_printing_policy_report(std::ostream& output,
                                      const CefPrintingPolicySummary& summary) {
  output << "\n== CEF printing policy (locked scaffold) ==\n";
  output << "  cef_printing_policy_present: "
         << (summary.cef_printing_policy_present ? "true" : "false") << '\n';
  output << "  cef_printing_permission_default: " << summary.cef_printing_permission_default
         << '\n';
  output << "  cef_printing_permission_enforcement_mode: "
         << summary.cef_printing_permission_enforcement_mode << '\n';
  output << "  cef_printing_handler_hook_wired: "
         << (summary.cef_printing_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_printing_dialog_allowed: "
         << (summary.cef_printing_dialog_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_silent_print_allowed: "
         << (summary.cef_printing_silent_print_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_print_to_pdf_allowed: "
         << (summary.cef_printing_print_to_pdf_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_system_printer_allowed: "
         << (summary.cef_printing_system_printer_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_page_setup_allowed: "
         << (summary.cef_printing_page_setup_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_print_preview_allowed: "
         << (summary.cef_printing_print_preview_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_file_output_path_allowed: "
         << (summary.cef_printing_file_output_path_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_pdf_output_path_allowed: "
         << (summary.cef_printing_pdf_output_path_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_native_prompt_allowed: "
         << (summary.cef_printing_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_local_file_output_allowed: "
         << (summary.cef_printing_local_file_output_allowed ? "true" : "false") << '\n';
  output << "  cef_printing_permission_allows_printing: "
         << (summary.cef_printing_permission_allows_printing ? "true" : "false") << '\n';
  output << "  Note: printing policy is scaffolded only; print callbacks are not wired.\n";
  output << "  Note: print dialog, preview, silent print, and print-to-PDF are denied by default.\n";
  output << "  Note: system printer access and page setup are denied by default.\n";
  output << "  Note: no print file/PDF output paths are created in private alpha.\n";
  output << "  Note: no native print dialogs in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefPrintingPolicySummary CefPrintingPolicyScaffold::locked_defaults() {
  CefPrintingPolicySummary summary;
  summary.cef_printing_policy_present = true;
  return apply_cef_printing_scaffold_defaults(std::move(summary));
}

bool CefPrintingPolicyScaffold::denies_printing_by_default(
    const CefPrintingPolicySummary& summary) {
  return summary.cef_printing_policy_present
         && summary.cef_printing_permission_default == "deny"
         && summary.cef_printing_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_printing_handler_hook_wired
         && !summary.cef_printing_dialog_allowed
         && !summary.cef_printing_silent_print_allowed
         && !summary.cef_printing_print_to_pdf_allowed
         && !summary.cef_printing_system_printer_allowed
         && !summary.cef_printing_page_setup_allowed
         && !summary.cef_printing_print_preview_allowed
         && !summary.cef_printing_file_output_path_allowed
         && !summary.cef_printing_pdf_output_path_allowed
         && !summary.cef_printing_native_prompt_allowed
         && !summary.cef_printing_local_file_output_allowed
         && !summary.cef_printing_permission_allows_printing;
}

namespace {

CefPrintingPlaceholderResult make_deny_result(CefPrintOperation operation,
                                              const std::string& reason_code,
                                              const std::string& user_safe_message) {
  return CefPrintingPlaceholderResult{
      CefPrintingPermissionDecision::Deny,
      operation,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
      false,
      false,
  };
}

const char* printing_deny_message(CefPrintOperation operation) {
  switch (operation) {
    case CefPrintOperation::PrintDialog:
      return "Print dialog is blocked by default in the private alpha scaffold.";
    case CefPrintOperation::SilentPrint:
      return "Silent printing is blocked by default in the private alpha scaffold.";
    case CefPrintOperation::PrintToPdf:
      return "Print-to-PDF is blocked by default in the private alpha scaffold.";
    case CefPrintOperation::SystemPrinter:
      return "System printer access is blocked by default in the private alpha scaffold.";
    case CefPrintOperation::PageSetup:
      return "Page setup is blocked by default in the private alpha scaffold.";
    case CefPrintOperation::PrintPreview:
      return "Print preview is blocked by default in the private alpha scaffold.";
    case CefPrintOperation::FileOutputPath:
      return "Print file output paths are blocked by default in the private alpha scaffold.";
    case CefPrintOperation::PdfOutputPath:
      return "Print PDF output paths are blocked by default in the private alpha scaffold.";
    case CefPrintOperation::Unknown:
      return "Printing is blocked by default in the private alpha scaffold.";
  }
  return "Printing is blocked by default in the private alpha scaffold.";
}

std::string printing_reason_code(CefPrintOperation operation) {
  return std::string("printing_") + cef_print_operation_label(operation) + "_denied_default";
}

}  // namespace

CefPrintingPlaceholderResult CefPrintingPolicyScaffold::evaluate_print_operation_placeholder(
    CefPrintOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      operation,
      printing_reason_code(operation),
      printing_deny_message(operation));
}

CefPrintingPlaceholderResult CefPrintingPolicyScaffold::evaluate_print_dialog_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      CefPrintOperation::PrintDialog,
      "printing_print_dialog_denied_default",
      "Print dialog is blocked by default in the private alpha scaffold.");
}

CefPrintingPlaceholderResult CefPrintingPolicyScaffold::evaluate_print_to_pdf_placeholder(
    const std::string& origin_label,
    const std::string& output_path_label) {
  (void)origin_label;
  (void)output_path_label;
  return make_deny_result(
      CefPrintOperation::PrintToPdf,
      "printing_print_to_pdf_denied_default",
      "Print-to-PDF is blocked by default in the private alpha scaffold.");
}

CefPrintingPlaceholderResult CefPrintingPolicyScaffold::evaluate_system_printer_placeholder(
    const std::string& origin_label,
    bool silent) {
  (void)origin_label;
  const auto operation = silent ? CefPrintOperation::SilentPrint : CefPrintOperation::SystemPrinter;
  return make_deny_result(
      operation,
      printing_reason_code(operation),
      printing_deny_message(operation));
}

}  // namespace ltor_cef
