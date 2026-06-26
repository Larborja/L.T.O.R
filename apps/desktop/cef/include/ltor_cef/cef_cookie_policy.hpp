#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Cookie permission decision for CEF scaffolding (not live enforcement).
enum class CefCookiePermissionDecision {
  Deny,
  Block,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Cookie operation kind for placeholder evaluation.
enum class CefCookieOperation {
  CookieRead,
  CookieWrite,
  SessionCookie,
  PersistentCookie,
  ThirdPartyCookie,
  CrossSiteCookie,
  SameSiteBypass,
  SecureCookieDowngrade,
  CookieDelete,
  CookieClear,
  CookiePersistence,
  CookieManagerAccess,
  CookieEnumeration,
  CookieImport,
  CookieExport,
  Unknown,
};

const char* cef_cookie_permission_decision_label(CefCookiePermissionDecision decision);

const char* cef_cookie_operation_label(CefCookieOperation operation);

/// Locked cookie policy diagnostics (not wired to live CEF callbacks).
struct CefCookiePolicySummary {
  bool cef_cookie_policy_present = true;
  std::string cef_cookie_permission_default = "deny";
  std::string cef_cookie_permission_enforcement_mode = "locked_scaffold";
  bool cef_cookie_handler_hook_wired = false;
  bool cef_cookie_read_allowed = false;
  bool cef_cookie_write_allowed = false;
  bool cef_cookie_session_allowed = false;
  bool cef_cookie_persistent_allowed = false;
  bool cef_cookie_third_party_allowed = false;
  bool cef_cookie_cross_site_allowed = false;
  bool cef_cookie_same_site_bypass_allowed = false;
  bool cef_cookie_secure_downgrade_allowed = false;
  bool cef_cookie_delete_allowed = false;
  bool cef_cookie_clear_allowed = false;
  bool cef_cookie_persistence_allowed = false;
  bool cef_cookie_manager_access_allowed = false;
  bool cef_cookie_enumeration_allowed = false;
  bool cef_cookie_import_allowed = false;
  bool cef_cookie_export_allowed = false;
  bool cef_cookie_local_file_read_allowed = false;
  bool cef_cookie_local_file_write_allowed = false;
  bool cef_cookie_permission_allows_cookies = false;
};

/// Result from placeholder cookie evaluation.
struct CefCookiePlaceholderResult {
  CefCookiePermissionDecision decision = CefCookiePermissionDecision::Block;
  CefCookieOperation operation = CefCookieOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool blocked = true;
  bool cookie_allowed = false;
  bool persistence_enabled = false;
  bool local_file_read = false;
  bool local_file_write = false;
};

CefCookiePolicySummary build_cef_cookie_policy_summary();

CefCookiePolicySummary apply_cef_cookie_scaffold_defaults(CefCookiePolicySummary summary);

void print_cef_cookie_policy_report(std::ostream& output, const CefCookiePolicySummary& summary);

/// Documents future cookie manager wiring without persistence or import/export.
class CefCookiePolicyScaffold {
 public:
  static CefCookiePolicySummary locked_defaults();

  /// Returns true when default policy blocks cookie access and persistence for private alpha.
  static bool blocks_cookies_by_default(const CefCookiePolicySummary& summary);

  /// Placeholder cookie read check (always block under locked defaults).
  static CefCookiePlaceholderResult evaluate_cookie_read_placeholder(
      const std::string& origin_label = "");

  /// Placeholder cookie write check (always block under locked defaults).
  static CefCookiePlaceholderResult evaluate_cookie_write_placeholder(
      const std::string& origin_label = "");

  /// Placeholder third-party cookie check (always block under locked defaults).
  static CefCookiePlaceholderResult evaluate_third_party_cookie_placeholder(
      const std::string& origin_label = "");

  /// Placeholder cookie persistence check (always block under locked defaults).
  static CefCookiePlaceholderResult evaluate_cookie_persistence_placeholder(
      const std::string& origin_label = "");

  /// Placeholder cookie manager access check (always block under locked defaults).
  static CefCookiePlaceholderResult evaluate_cookie_manager_access_placeholder(
      const std::string& origin_label = "");

  /// Placeholder generic cookie operation check (always block under locked defaults).
  static CefCookiePlaceholderResult evaluate_cookie_operation_placeholder(
      CefCookieOperation operation,
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
