#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Printing permission decision for CEF scaffolding (not live enforcement).
enum class CefPrintingPermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Print operation kind for placeholder evaluation.
enum class CefPrintOperation {
  PrintDialog,
  SilentPrint,
  PrintToPdf,
  SystemPrinter,
  PageSetup,
  PrintPreview,
  FileOutputPath,
  PdfOutputPath,
  Unknown,
};

const char* cef_printing_permission_decision_label(CefPrintingPermissionDecision decision);

const char* cef_print_operation_label(CefPrintOperation operation);

/// Locked printing policy diagnostics (not wired to live CEF callbacks).
struct CefPrintingPolicySummary {
  bool cef_printing_policy_present = true;
  std::string cef_printing_permission_default = "deny";
  std::string cef_printing_permission_enforcement_mode = "locked_scaffold";
  bool cef_printing_handler_hook_wired = false;
  bool cef_printing_dialog_allowed = false;
  bool cef_printing_silent_print_allowed = false;
  bool cef_printing_print_to_pdf_allowed = false;
  bool cef_printing_system_printer_allowed = false;
  bool cef_printing_page_setup_allowed = false;
  bool cef_printing_print_preview_allowed = false;
  bool cef_printing_file_output_path_allowed = false;
  bool cef_printing_pdf_output_path_allowed = false;
  bool cef_printing_native_prompt_allowed = false;
  bool cef_printing_local_file_output_allowed = false;
  bool cef_printing_permission_allows_printing = false;
};

/// Result from placeholder print evaluation.
struct CefPrintingPlaceholderResult {
  CefPrintingPermissionDecision decision = CefPrintingPermissionDecision::Deny;
  CefPrintOperation operation = CefPrintOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool print_allowed = false;
  bool native_dialog_shown = false;
  bool local_file_output_created = false;
  bool system_printer_accessed = false;
};

CefPrintingPolicySummary build_cef_printing_policy_summary();

CefPrintingPolicySummary apply_cef_printing_scaffold_defaults(CefPrintingPolicySummary summary);

void print_cef_printing_policy_report(std::ostream& output, const CefPrintingPolicySummary& summary);

/// Documents future print dialog / print-to-PDF wiring without native prompts or file output.
class CefPrintingPolicyScaffold {
 public:
  static CefPrintingPolicySummary locked_defaults();

  /// Returns true when default policy denies/suppresses printing for private alpha.
  static bool denies_printing_by_default(const CefPrintingPolicySummary& summary);

  /// Placeholder generic print operation check (always deny under locked defaults).
  static CefPrintingPlaceholderResult evaluate_print_operation_placeholder(
      CefPrintOperation operation,
      const std::string& origin_label = "");

  /// Placeholder print dialog check (always deny under locked defaults).
  static CefPrintingPlaceholderResult evaluate_print_dialog_placeholder(
      const std::string& origin_label = "");

  /// Placeholder print-to-PDF check (always deny under locked defaults).
  static CefPrintingPlaceholderResult evaluate_print_to_pdf_placeholder(
      const std::string& origin_label = "",
      const std::string& output_path_label = "");

  /// Placeholder system printer check (always deny under locked defaults).
  static CefPrintingPlaceholderResult evaluate_system_printer_placeholder(
      const std::string& origin_label = "",
      bool silent = false);
};

}  // namespace ltor_cef
