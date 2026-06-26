#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// SSL/certificate permission decision for CEF scaffolding (not live enforcement).
enum class CefSslCertificatePermissionDecision {
  Deny,
  FailClosed,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Certificate/TLS error or operation kind for placeholder evaluation.
enum class CefSslCertificateOperation {
  CertificateError,
  InvalidCertificate,
  ExpiredCertificate,
  HostnameMismatch,
  UntrustedAuthority,
  RevokedCertificate,
  InsecureTlsVersion,
  MixedContent,
  HstsBypass,
  ClientCertificatePrompt,
  CertificateException,
  CertificateViewer,
  Unknown,
};

const char* cef_ssl_certificate_permission_decision_label(
    CefSslCertificatePermissionDecision decision);

const char* cef_ssl_certificate_operation_label(CefSslCertificateOperation operation);

/// Locked SSL/certificate policy diagnostics (not wired to live CEF callbacks).
struct CefSslCertificatePolicySummary {
  bool cef_ssl_certificate_policy_present = true;
  std::string cef_ssl_certificate_permission_default = "fail_closed";
  std::string cef_ssl_certificate_permission_enforcement_mode = "locked_scaffold";
  bool cef_ssl_certificate_handler_hook_wired = false;
  bool cef_ssl_certificate_error_bypass_allowed = false;
  bool cef_ssl_certificate_exception_allowed = false;
  bool cef_ssl_insecure_tls_fallback_allowed = false;
  bool cef_ssl_mixed_content_bypass_allowed = false;
  bool cef_ssl_hsts_bypass_allowed = false;
  bool cef_ssl_client_certificate_prompt_allowed = false;
  bool cef_ssl_certificate_viewer_allowed = false;
  bool cef_ssl_certificate_export_allowed = false;
  bool cef_ssl_keychain_access_allowed = false;
  bool cef_ssl_trust_store_automation_allowed = false;
  bool cef_ssl_certificate_fetch_allowed = false;
  bool cef_ssl_native_prompt_allowed = false;
  bool cef_ssl_certificate_permission_allows_bypass = false;
};

/// Result from placeholder SSL/certificate evaluation.
struct CefSslCertificatePlaceholderResult {
  CefSslCertificatePermissionDecision decision =
      CefSslCertificatePermissionDecision::FailClosed;
  CefSslCertificateOperation operation = CefSslCertificateOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool fail_closed = true;
  bool bypass_allowed = false;
  bool native_prompt_shown = false;
  bool keychain_accessed = false;
  bool trust_store_queried = false;
  bool certificate_fetched = false;
};

CefSslCertificatePolicySummary build_cef_ssl_certificate_policy_summary();

CefSslCertificatePolicySummary apply_cef_ssl_certificate_scaffold_defaults(
    CefSslCertificatePolicySummary summary);

void print_cef_ssl_certificate_policy_report(std::ostream& output,
                                             const CefSslCertificatePolicySummary& summary);

/// Documents future SSL/certificate error wiring without bypass, Keychain, or trust-store access.
class CefSslCertificatePolicyScaffold {
 public:
  static CefSslCertificatePolicySummary locked_defaults();

  /// Returns true when default policy fails closed on certificate/TLS bypass for private alpha.
  static bool fails_closed_on_ssl_by_default(const CefSslCertificatePolicySummary& summary);

  /// Placeholder certificate error check (always fail-closed under locked defaults).
  static CefSslCertificatePlaceholderResult evaluate_certificate_error_placeholder(
      CefSslCertificateOperation operation = CefSslCertificateOperation::CertificateError,
      const std::string& origin_label = "");

  /// Placeholder SSL/TLS error check (always fail-closed under locked defaults).
  static CefSslCertificatePlaceholderResult evaluate_ssl_error_placeholder(
      CefSslCertificateOperation operation = CefSslCertificateOperation::InvalidCertificate,
      const std::string& origin_label = "");

  /// Placeholder mixed-content check (always fail-closed under locked defaults).
  static CefSslCertificatePlaceholderResult evaluate_mixed_content_placeholder(
      const std::string& origin_label = "");

  /// Placeholder HSTS bypass check (always fail-closed under locked defaults).
  static CefSslCertificatePlaceholderResult evaluate_hsts_bypass_placeholder(
      const std::string& origin_label = "");

  /// Placeholder client certificate prompt check (always fail-closed under locked defaults).
  static CefSslCertificatePlaceholderResult evaluate_client_certificate_prompt_placeholder(
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
