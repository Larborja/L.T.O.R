#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Request/resource permission decision for CEF scaffolding (not live enforcement).
enum class CefRequestResourcePermissionDecision {
  Deny,
  Block,
  AllowPackagedLocalStartPageOnly,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Request/resource operation kind for placeholder evaluation.
enum class CefRequestResourceOperation {
  MainFrameNavigation,
  Subresource,
  Script,
  Stylesheet,
  Image,
  Font,
  Media,
  XhrFetch,
  Websocket,
  Webrtc,
  Redirect,
  ThirdPartyRequest,
  MixedContentResource,
  NonLocalScheme,
  FileScheme,
  DataScheme,
  BlobScheme,
  AboutScheme,
  CustomScheme,
  DirectClearnetRequest,
  Unknown,
};

const char* cef_request_resource_permission_decision_label(
    CefRequestResourcePermissionDecision decision);

const char* cef_request_resource_operation_label(CefRequestResourceOperation operation);

/// Locked request/resource policy diagnostics (not wired to live CEF callbacks).
struct CefRequestResourcePolicySummary {
  bool cef_request_resource_policy_present = true;
  std::string cef_request_resource_permission_default = "deny";
  std::string cef_request_resource_permission_enforcement_mode = "locked_scaffold";
  bool cef_request_resource_handler_hook_wired = false;
  bool cef_request_resource_external_requests_allowed = false;
  bool cef_request_resource_direct_clearnet_allowed = false;
  bool cef_request_resource_websocket_allowed = false;
  bool cef_request_resource_webrtc_allowed = false;
  bool cef_request_resource_redirect_external_allowed = false;
  bool cef_request_resource_third_party_allowed = false;
  bool cef_request_resource_mixed_content_allowed = false;
  bool cef_request_resource_non_local_scheme_allowed = false;
  bool cef_request_resource_file_scheme_allowed = false;
  bool cef_request_resource_data_scheme_allowed = false;
  bool cef_request_resource_blob_scheme_allowed = false;
  bool cef_request_resource_about_scheme_allowed = false;
  bool cef_request_resource_custom_scheme_allowed = false;
  bool cef_request_resource_subresource_allowed = false;
  bool cef_request_resource_script_allowed = false;
  bool cef_request_resource_xhr_fetch_allowed = false;
  bool cef_request_resource_packaged_local_start_page_only = true;
  bool cef_request_resource_local_file_read_allowed = false;
  bool cef_request_resource_local_file_write_allowed = false;
  bool cef_request_resource_fetch_performed = false;
  bool cef_request_resource_permission_allows_external_resources = false;
};

/// Result from placeholder request/resource evaluation.
struct CefRequestResourcePlaceholderResult {
  CefRequestResourcePermissionDecision decision = CefRequestResourcePermissionDecision::Block;
  CefRequestResourceOperation operation = CefRequestResourceOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool blocked = true;
  bool request_allowed = false;
  bool external_browsing_triggered = false;
  bool local_file_read = false;
  bool local_file_write = false;
  bool resource_fetch_performed = false;
};

CefRequestResourcePolicySummary build_cef_request_resource_policy_summary();

CefRequestResourcePolicySummary apply_cef_request_resource_scaffold_defaults(
    CefRequestResourcePolicySummary summary);

void print_cef_request_resource_policy_report(std::ostream& output,
                                              const CefRequestResourcePolicySummary& summary);

/// Documents future request/resource handler wiring without network fetching.
class CefRequestResourcePolicyScaffold {
 public:
  static CefRequestResourcePolicySummary locked_defaults();

  /// Returns true when default policy blocks external/unknown resources for private alpha.
  static bool blocks_external_resources_by_default(
      const CefRequestResourcePolicySummary& summary);

  /// Placeholder main-frame request check (packaged local start page only under locked defaults).
  static CefRequestResourcePlaceholderResult evaluate_main_frame_request_placeholder(
      const std::string& url_label = "",
      const std::string& origin_label = "");

  /// Placeholder subresource request check (always block under locked defaults).
  static CefRequestResourcePlaceholderResult evaluate_subresource_request_placeholder(
      CefRequestResourceOperation operation = CefRequestResourceOperation::Subresource,
      const std::string& url_label = "",
      const std::string& origin_label = "");

  /// Placeholder script request check (always block under locked defaults).
  static CefRequestResourcePlaceholderResult evaluate_script_request_placeholder(
      const std::string& url_label = "",
      const std::string& origin_label = "");

  /// Placeholder XHR/fetch request check (always block under locked defaults).
  static CefRequestResourcePlaceholderResult evaluate_xhr_fetch_placeholder(
      const std::string& url_label = "",
      const std::string& origin_label = "");

  /// Placeholder redirect check (always block external redirects under locked defaults).
  static CefRequestResourcePlaceholderResult evaluate_redirect_placeholder(
      const std::string& url_label = "",
      const std::string& origin_label = "");

  /// Placeholder scheme request check (always block under locked defaults).
  static CefRequestResourcePlaceholderResult evaluate_scheme_request_placeholder(
      CefRequestResourceOperation scheme_operation,
      const std::string& url_label = "",
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
