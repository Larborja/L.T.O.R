#include "ltor_cef/cef_ssl_certificate_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_ssl_certificate_permission_decision_label(
    CefSslCertificatePermissionDecision decision) {
  switch (decision) {
    case CefSslCertificatePermissionDecision::Deny:
      return "deny";
    case CefSslCertificatePermissionDecision::FailClosed:
      return "fail_closed";
    case CefSslCertificatePermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_ssl_certificate_operation_label(CefSslCertificateOperation operation) {
  switch (operation) {
    case CefSslCertificateOperation::CertificateError:
      return "certificate_error";
    case CefSslCertificateOperation::InvalidCertificate:
      return "invalid_certificate";
    case CefSslCertificateOperation::ExpiredCertificate:
      return "expired_certificate";
    case CefSslCertificateOperation::HostnameMismatch:
      return "hostname_mismatch";
    case CefSslCertificateOperation::UntrustedAuthority:
      return "untrusted_authority";
    case CefSslCertificateOperation::RevokedCertificate:
      return "revoked_certificate";
    case CefSslCertificateOperation::InsecureTlsVersion:
      return "insecure_tls_version";
    case CefSslCertificateOperation::MixedContent:
      return "mixed_content";
    case CefSslCertificateOperation::HstsBypass:
      return "hsts_bypass";
    case CefSslCertificateOperation::ClientCertificatePrompt:
      return "client_certificate_prompt";
    case CefSslCertificateOperation::CertificateException:
      return "certificate_exception";
    case CefSslCertificateOperation::CertificateViewer:
      return "certificate_viewer";
    case CefSslCertificateOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefSslCertificatePolicySummary build_cef_ssl_certificate_policy_summary() {
  return apply_cef_ssl_certificate_scaffold_defaults(
      CefSslCertificatePolicyScaffold::locked_defaults());
}

CefSslCertificatePolicySummary apply_cef_ssl_certificate_scaffold_defaults(
    CefSslCertificatePolicySummary summary) {
  summary.cef_ssl_certificate_policy_present = true;
  summary.cef_ssl_certificate_permission_default = "fail_closed";
  summary.cef_ssl_certificate_permission_enforcement_mode = "locked_scaffold";
  summary.cef_ssl_certificate_handler_hook_wired = false;
  summary.cef_ssl_certificate_error_bypass_allowed = false;
  summary.cef_ssl_certificate_exception_allowed = false;
  summary.cef_ssl_insecure_tls_fallback_allowed = false;
  summary.cef_ssl_mixed_content_bypass_allowed = false;
  summary.cef_ssl_hsts_bypass_allowed = false;
  summary.cef_ssl_client_certificate_prompt_allowed = false;
  summary.cef_ssl_certificate_viewer_allowed = false;
  summary.cef_ssl_certificate_export_allowed = false;
  summary.cef_ssl_keychain_access_allowed = false;
  summary.cef_ssl_trust_store_automation_allowed = false;
  summary.cef_ssl_certificate_fetch_allowed = false;
  summary.cef_ssl_native_prompt_allowed = false;
  summary.cef_ssl_certificate_permission_allows_bypass = false;
  return summary;
}

void print_cef_ssl_certificate_policy_report(std::ostream& output,
                                             const CefSslCertificatePolicySummary& summary) {
  output << "\n== CEF SSL/certificate policy (locked scaffold) ==\n";
  output << "  cef_ssl_certificate_policy_present: "
         << (summary.cef_ssl_certificate_policy_present ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_permission_default: "
         << summary.cef_ssl_certificate_permission_default << '\n';
  output << "  cef_ssl_certificate_permission_enforcement_mode: "
         << summary.cef_ssl_certificate_permission_enforcement_mode << '\n';
  output << "  cef_ssl_certificate_handler_hook_wired: "
         << (summary.cef_ssl_certificate_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_error_bypass_allowed: "
         << (summary.cef_ssl_certificate_error_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_exception_allowed: "
         << (summary.cef_ssl_certificate_exception_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_insecure_tls_fallback_allowed: "
         << (summary.cef_ssl_insecure_tls_fallback_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_mixed_content_bypass_allowed: "
         << (summary.cef_ssl_mixed_content_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_hsts_bypass_allowed: "
         << (summary.cef_ssl_hsts_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_client_certificate_prompt_allowed: "
         << (summary.cef_ssl_client_certificate_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_viewer_allowed: "
         << (summary.cef_ssl_certificate_viewer_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_export_allowed: "
         << (summary.cef_ssl_certificate_export_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_keychain_access_allowed: "
         << (summary.cef_ssl_keychain_access_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_trust_store_automation_allowed: "
         << (summary.cef_ssl_trust_store_automation_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_fetch_allowed: "
         << (summary.cef_ssl_certificate_fetch_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_native_prompt_allowed: "
         << (summary.cef_ssl_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_ssl_certificate_permission_allows_bypass: "
         << (summary.cef_ssl_certificate_permission_allows_bypass ? "true" : "false") << '\n';
  output << "  Note: SSL/certificate policy is scaffolded only; certificate callbacks are not "
            "wired.\n";
  output << "  Note: certificate error bypass, exceptions, and insecure TLS fallback are "
            "fail-closed by default.\n";
  output << "  Note: mixed-content and HSTS bypass are denied by default.\n";
  output << "  Note: no client certificate prompts or certificate viewer/export UI.\n";
  output << "  Note: no Keychain access, trust-store automation, or certificate fetching.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefSslCertificatePolicySummary CefSslCertificatePolicyScaffold::locked_defaults() {
  CefSslCertificatePolicySummary summary;
  summary.cef_ssl_certificate_policy_present = true;
  return apply_cef_ssl_certificate_scaffold_defaults(std::move(summary));
}

bool CefSslCertificatePolicyScaffold::fails_closed_on_ssl_by_default(
    const CefSslCertificatePolicySummary& summary) {
  return summary.cef_ssl_certificate_policy_present
         && summary.cef_ssl_certificate_permission_default == "fail_closed"
         && summary.cef_ssl_certificate_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_ssl_certificate_handler_hook_wired
         && !summary.cef_ssl_certificate_error_bypass_allowed
         && !summary.cef_ssl_certificate_exception_allowed
         && !summary.cef_ssl_insecure_tls_fallback_allowed
         && !summary.cef_ssl_mixed_content_bypass_allowed
         && !summary.cef_ssl_hsts_bypass_allowed
         && !summary.cef_ssl_client_certificate_prompt_allowed
         && !summary.cef_ssl_certificate_viewer_allowed
         && !summary.cef_ssl_certificate_export_allowed
         && !summary.cef_ssl_keychain_access_allowed
         && !summary.cef_ssl_trust_store_automation_allowed
         && !summary.cef_ssl_certificate_fetch_allowed
         && !summary.cef_ssl_native_prompt_allowed
         && !summary.cef_ssl_certificate_permission_allows_bypass;
}

namespace {

CefSslCertificatePlaceholderResult make_fail_closed_result(
    CefSslCertificateOperation operation,
    const std::string& reason_code,
    const std::string& user_safe_message) {
  return CefSslCertificatePlaceholderResult{
      CefSslCertificatePermissionDecision::FailClosed,
      operation,
      reason_code,
      user_safe_message,
      true,
      true,
      false,
      false,
      false,
      false,
      false,
  };
}

const char* ssl_certificate_deny_message(CefSslCertificateOperation operation) {
  switch (operation) {
    case CefSslCertificateOperation::CertificateError:
      return "Certificate errors fail closed by default in the private alpha scaffold.";
    case CefSslCertificateOperation::InvalidCertificate:
      return "Invalid certificates fail closed by default in the private alpha scaffold.";
    case CefSslCertificateOperation::ExpiredCertificate:
      return "Expired certificates fail closed by default in the private alpha scaffold.";
    case CefSslCertificateOperation::HostnameMismatch:
      return "Hostname mismatches fail closed by default in the private alpha scaffold.";
    case CefSslCertificateOperation::UntrustedAuthority:
      return "Untrusted certificate authorities fail closed by default in the private alpha "
             "scaffold.";
    case CefSslCertificateOperation::RevokedCertificate:
      return "Revoked certificates fail closed by default in the private alpha scaffold.";
    case CefSslCertificateOperation::InsecureTlsVersion:
      return "Insecure TLS versions fail closed by default in the private alpha scaffold.";
    case CefSslCertificateOperation::MixedContent:
      return "Mixed-content bypass is blocked by default in the private alpha scaffold.";
    case CefSslCertificateOperation::HstsBypass:
      return "HSTS bypass is blocked by default in the private alpha scaffold.";
    case CefSslCertificateOperation::ClientCertificatePrompt:
      return "Client certificate prompts are blocked by default in the private alpha scaffold.";
    case CefSslCertificateOperation::CertificateException:
      return "Certificate exceptions are blocked by default in the private alpha scaffold.";
    case CefSslCertificateOperation::CertificateViewer:
      return "Certificate viewer/export is blocked by default in the private alpha scaffold.";
    case CefSslCertificateOperation::Unknown:
      return "SSL/certificate decisions fail closed by default in the private alpha scaffold.";
  }
  return "SSL/certificate decisions fail closed by default in the private alpha scaffold.";
}

std::string ssl_certificate_reason_code(CefSslCertificateOperation operation) {
  return std::string("ssl_certificate_") + cef_ssl_certificate_operation_label(operation)
         + "_fail_closed_default";
}

}  // namespace

CefSslCertificatePlaceholderResult
CefSslCertificatePolicyScaffold::evaluate_certificate_error_placeholder(
    CefSslCertificateOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_fail_closed_result(
      operation,
      ssl_certificate_reason_code(operation),
      ssl_certificate_deny_message(operation));
}

CefSslCertificatePlaceholderResult CefSslCertificatePolicyScaffold::evaluate_ssl_error_placeholder(
    CefSslCertificateOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_fail_closed_result(
      operation,
      ssl_certificate_reason_code(operation),
      ssl_certificate_deny_message(operation));
}

CefSslCertificatePlaceholderResult
CefSslCertificatePolicyScaffold::evaluate_mixed_content_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_fail_closed_result(
      CefSslCertificateOperation::MixedContent,
      "ssl_certificate_mixed_content_fail_closed_default",
      "Mixed-content bypass is blocked by default in the private alpha scaffold.");
}

CefSslCertificatePlaceholderResult CefSslCertificatePolicyScaffold::evaluate_hsts_bypass_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_fail_closed_result(
      CefSslCertificateOperation::HstsBypass,
      "ssl_certificate_hsts_bypass_fail_closed_default",
      "HSTS bypass is blocked by default in the private alpha scaffold.");
}

CefSslCertificatePlaceholderResult
CefSslCertificatePolicyScaffold::evaluate_client_certificate_prompt_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_fail_closed_result(
      CefSslCertificateOperation::ClientCertificatePrompt,
      "ssl_certificate_client_certificate_prompt_fail_closed_default",
      "Client certificate prompts are blocked by default in the private alpha scaffold.");
}

}  // namespace ltor_cef
