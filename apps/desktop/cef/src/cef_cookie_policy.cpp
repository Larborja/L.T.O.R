#include "ltor_cef/cef_cookie_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_cookie_permission_decision_label(CefCookiePermissionDecision decision) {
  switch (decision) {
    case CefCookiePermissionDecision::Deny:
      return "deny";
    case CefCookiePermissionDecision::Block:
      return "block";
    case CefCookiePermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_cookie_operation_label(CefCookieOperation operation) {
  switch (operation) {
    case CefCookieOperation::CookieRead:
      return "cookie_read";
    case CefCookieOperation::CookieWrite:
      return "cookie_write";
    case CefCookieOperation::SessionCookie:
      return "session_cookie";
    case CefCookieOperation::PersistentCookie:
      return "persistent_cookie";
    case CefCookieOperation::ThirdPartyCookie:
      return "third_party_cookie";
    case CefCookieOperation::CrossSiteCookie:
      return "cross_site_cookie";
    case CefCookieOperation::SameSiteBypass:
      return "same_site_bypass";
    case CefCookieOperation::SecureCookieDowngrade:
      return "secure_cookie_downgrade";
    case CefCookieOperation::CookieDelete:
      return "cookie_delete";
    case CefCookieOperation::CookieClear:
      return "cookie_clear";
    case CefCookieOperation::CookiePersistence:
      return "cookie_persistence";
    case CefCookieOperation::CookieManagerAccess:
      return "cookie_manager_access";
    case CefCookieOperation::CookieEnumeration:
      return "cookie_enumeration";
    case CefCookieOperation::CookieImport:
      return "cookie_import";
    case CefCookieOperation::CookieExport:
      return "cookie_export";
    case CefCookieOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefCookiePolicySummary build_cef_cookie_policy_summary() {
  return apply_cef_cookie_scaffold_defaults(CefCookiePolicyScaffold::locked_defaults());
}

CefCookiePolicySummary apply_cef_cookie_scaffold_defaults(CefCookiePolicySummary summary) {
  summary.cef_cookie_policy_present = true;
  summary.cef_cookie_permission_default = "deny";
  summary.cef_cookie_permission_enforcement_mode = "locked_scaffold";
  summary.cef_cookie_handler_hook_wired = false;
  summary.cef_cookie_read_allowed = false;
  summary.cef_cookie_write_allowed = false;
  summary.cef_cookie_session_allowed = false;
  summary.cef_cookie_persistent_allowed = false;
  summary.cef_cookie_third_party_allowed = false;
  summary.cef_cookie_cross_site_allowed = false;
  summary.cef_cookie_same_site_bypass_allowed = false;
  summary.cef_cookie_secure_downgrade_allowed = false;
  summary.cef_cookie_delete_allowed = false;
  summary.cef_cookie_clear_allowed = false;
  summary.cef_cookie_persistence_allowed = false;
  summary.cef_cookie_manager_access_allowed = false;
  summary.cef_cookie_enumeration_allowed = false;
  summary.cef_cookie_import_allowed = false;
  summary.cef_cookie_export_allowed = false;
  summary.cef_cookie_local_file_read_allowed = false;
  summary.cef_cookie_local_file_write_allowed = false;
  summary.cef_cookie_permission_allows_cookies = false;
  return summary;
}

void print_cef_cookie_policy_report(std::ostream& output, const CefCookiePolicySummary& summary) {
  output << "\n== CEF cookie policy (locked scaffold) ==\n";
  output << "  cef_cookie_policy_present: "
         << (summary.cef_cookie_policy_present ? "true" : "false") << '\n';
  output << "  cef_cookie_permission_default: " << summary.cef_cookie_permission_default << '\n';
  output << "  cef_cookie_permission_enforcement_mode: "
         << summary.cef_cookie_permission_enforcement_mode << '\n';
  output << "  cef_cookie_handler_hook_wired: "
         << (summary.cef_cookie_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_cookie_read_allowed: "
         << (summary.cef_cookie_read_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_write_allowed: "
         << (summary.cef_cookie_write_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_session_allowed: "
         << (summary.cef_cookie_session_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_persistent_allowed: "
         << (summary.cef_cookie_persistent_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_third_party_allowed: "
         << (summary.cef_cookie_third_party_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_cross_site_allowed: "
         << (summary.cef_cookie_cross_site_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_same_site_bypass_allowed: "
         << (summary.cef_cookie_same_site_bypass_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_secure_downgrade_allowed: "
         << (summary.cef_cookie_secure_downgrade_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_delete_allowed: "
         << (summary.cef_cookie_delete_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_clear_allowed: "
         << (summary.cef_cookie_clear_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_persistence_allowed: "
         << (summary.cef_cookie_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_manager_access_allowed: "
         << (summary.cef_cookie_manager_access_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_enumeration_allowed: "
         << (summary.cef_cookie_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_import_allowed: "
         << (summary.cef_cookie_import_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_export_allowed: "
         << (summary.cef_cookie_export_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_local_file_read_allowed: "
         << (summary.cef_cookie_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_local_file_write_allowed: "
         << (summary.cef_cookie_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_cookie_permission_allows_cookies: "
         << (summary.cef_cookie_permission_allows_cookies ? "true" : "false") << '\n';
  output << "  Note: cookie policy is scaffolded only; cookie manager callbacks are not wired.\n";
  output << "  Note: cookie reads, writes, persistence, and third-party cookies are blocked by "
            "default.\n";
  output << "  Note: cookie manager access, enumeration, import, and export remain blocked.\n";
  output << "  Note: no cookie allowlists or cookie persistence paths in private alpha.\n";
  output << "  Note: no local file reads/writes from cookie paths.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefCookiePolicySummary CefCookiePolicyScaffold::locked_defaults() {
  CefCookiePolicySummary summary;
  summary.cef_cookie_policy_present = true;
  return apply_cef_cookie_scaffold_defaults(std::move(summary));
}

bool CefCookiePolicyScaffold::blocks_cookies_by_default(const CefCookiePolicySummary& summary) {
  return summary.cef_cookie_policy_present
         && summary.cef_cookie_permission_default == "deny"
         && summary.cef_cookie_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_cookie_handler_hook_wired
         && !summary.cef_cookie_read_allowed
         && !summary.cef_cookie_write_allowed
         && !summary.cef_cookie_session_allowed
         && !summary.cef_cookie_persistent_allowed
         && !summary.cef_cookie_third_party_allowed
         && !summary.cef_cookie_cross_site_allowed
         && !summary.cef_cookie_same_site_bypass_allowed
         && !summary.cef_cookie_secure_downgrade_allowed
         && !summary.cef_cookie_delete_allowed
         && !summary.cef_cookie_clear_allowed
         && !summary.cef_cookie_persistence_allowed
         && !summary.cef_cookie_manager_access_allowed
         && !summary.cef_cookie_enumeration_allowed
         && !summary.cef_cookie_import_allowed
         && !summary.cef_cookie_export_allowed
         && !summary.cef_cookie_local_file_read_allowed
         && !summary.cef_cookie_local_file_write_allowed
         && !summary.cef_cookie_permission_allows_cookies;
}

namespace {

CefCookiePlaceholderResult make_block_result(CefCookieOperation operation,
                                             const std::string& reason_code,
                                             const std::string& user_safe_message) {
  return CefCookiePlaceholderResult{
      CefCookiePermissionDecision::Block,
      operation,
      reason_code,
      user_safe_message,
      true,
      true,
      false,
      false,
      false,
      false,
  };
}

const char* cookie_block_message(CefCookieOperation operation) {
  switch (operation) {
    case CefCookieOperation::CookieRead:
      return "Cookie reads are blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CookieWrite:
      return "Cookie writes are blocked by default in the private alpha scaffold.";
    case CefCookieOperation::SessionCookie:
      return "Session cookies are blocked by default in the private alpha scaffold.";
    case CefCookieOperation::PersistentCookie:
      return "Persistent cookies are blocked by default in the private alpha scaffold.";
    case CefCookieOperation::ThirdPartyCookie:
      return "Third-party cookies are blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CrossSiteCookie:
      return "Cross-site cookies are blocked by default in the private alpha scaffold.";
    case CefCookieOperation::SameSiteBypass:
      return "SameSite bypass is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::SecureCookieDowngrade:
      return "Secure-cookie downgrade is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CookieDelete:
      return "Cookie deletion via live cookie manager is blocked by default in the private alpha "
             "scaffold.";
    case CefCookieOperation::CookieClear:
      return "Cookie clearing via live cookie manager is blocked by default in the private alpha "
             "scaffold.";
    case CefCookieOperation::CookiePersistence:
      return "Cookie persistence is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CookieManagerAccess:
      return "Cookie manager access is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CookieEnumeration:
      return "Cookie enumeration is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CookieImport:
      return "Cookie import is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::CookieExport:
      return "Cookie export is blocked by default in the private alpha scaffold.";
    case CefCookieOperation::Unknown:
      return "Cookie access is blocked by default in the private alpha scaffold.";
  }
  return "Cookie access is blocked by default in the private alpha scaffold.";
}

std::string cookie_reason_code(CefCookieOperation operation) {
  return std::string("cookie_") + cef_cookie_operation_label(operation) + "_blocked_default";
}

}  // namespace

CefCookiePlaceholderResult CefCookiePolicyScaffold::evaluate_cookie_read_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCookieOperation::CookieRead,
      "cookie_read_blocked_default",
      "Cookie reads are blocked by default in the private alpha scaffold.");
}

CefCookiePlaceholderResult CefCookiePolicyScaffold::evaluate_cookie_write_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCookieOperation::CookieWrite,
      "cookie_write_blocked_default",
      "Cookie writes are blocked by default in the private alpha scaffold.");
}

CefCookiePlaceholderResult CefCookiePolicyScaffold::evaluate_third_party_cookie_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCookieOperation::ThirdPartyCookie,
      "cookie_third_party_cookie_blocked_default",
      "Third-party cookies are blocked by default in the private alpha scaffold.");
}

CefCookiePlaceholderResult CefCookiePolicyScaffold::evaluate_cookie_persistence_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCookieOperation::CookiePersistence,
      "cookie_persistence_blocked_default",
      "Cookie persistence is blocked by default in the private alpha scaffold.");
}

CefCookiePlaceholderResult CefCookiePolicyScaffold::evaluate_cookie_manager_access_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCookieOperation::CookieManagerAccess,
      "cookie_manager_access_blocked_default",
      "Cookie manager access is blocked by default in the private alpha scaffold.");
}

CefCookiePlaceholderResult CefCookiePolicyScaffold::evaluate_cookie_operation_placeholder(
    CefCookieOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      operation,
      cookie_reason_code(operation),
      cookie_block_message(operation));
}

}  // namespace ltor_cef
