#include "ltor_cef/cef_request_resource_policy.hpp"

#include <ostream>

#include "ltor_cef/cef_start_page.hpp"

namespace ltor_cef {

const char* cef_request_resource_permission_decision_label(
    CefRequestResourcePermissionDecision decision) {
  switch (decision) {
    case CefRequestResourcePermissionDecision::Deny:
      return "deny";
    case CefRequestResourcePermissionDecision::Block:
      return "block";
    case CefRequestResourcePermissionDecision::AllowPackagedLocalStartPageOnly:
      return "allow_packaged_local_start_page_only";
    case CefRequestResourcePermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_request_resource_operation_label(CefRequestResourceOperation operation) {
  switch (operation) {
    case CefRequestResourceOperation::MainFrameNavigation:
      return "main_frame_navigation";
    case CefRequestResourceOperation::Subresource:
      return "subresource";
    case CefRequestResourceOperation::Script:
      return "script";
    case CefRequestResourceOperation::Stylesheet:
      return "stylesheet";
    case CefRequestResourceOperation::Image:
      return "image";
    case CefRequestResourceOperation::Font:
      return "font";
    case CefRequestResourceOperation::Media:
      return "media";
    case CefRequestResourceOperation::XhrFetch:
      return "xhr_fetch";
    case CefRequestResourceOperation::Websocket:
      return "websocket";
    case CefRequestResourceOperation::Webrtc:
      return "webrtc";
    case CefRequestResourceOperation::Redirect:
      return "redirect";
    case CefRequestResourceOperation::ThirdPartyRequest:
      return "third_party_request";
    case CefRequestResourceOperation::MixedContentResource:
      return "mixed_content_resource";
    case CefRequestResourceOperation::NonLocalScheme:
      return "non_local_scheme";
    case CefRequestResourceOperation::FileScheme:
      return "file_scheme";
    case CefRequestResourceOperation::DataScheme:
      return "data_scheme";
    case CefRequestResourceOperation::BlobScheme:
      return "blob_scheme";
    case CefRequestResourceOperation::AboutScheme:
      return "about_scheme";
    case CefRequestResourceOperation::CustomScheme:
      return "custom_scheme";
    case CefRequestResourceOperation::DirectClearnetRequest:
      return "direct_clearnet_request";
    case CefRequestResourceOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefRequestResourcePolicySummary build_cef_request_resource_policy_summary() {
  return apply_cef_request_resource_scaffold_defaults(
      CefRequestResourcePolicyScaffold::locked_defaults());
}

CefRequestResourcePolicySummary apply_cef_request_resource_scaffold_defaults(
    CefRequestResourcePolicySummary summary) {
  summary.cef_request_resource_policy_present = true;
  summary.cef_request_resource_permission_default = "deny";
  summary.cef_request_resource_permission_enforcement_mode = "locked_scaffold";
  summary.cef_request_resource_handler_hook_wired = false;
  summary.cef_request_resource_external_requests_allowed = false;
  summary.cef_request_resource_direct_clearnet_allowed = false;
  summary.cef_request_resource_websocket_allowed = false;
  summary.cef_request_resource_webrtc_allowed = false;
  summary.cef_request_resource_redirect_external_allowed = false;
  summary.cef_request_resource_third_party_allowed = false;
  summary.cef_request_resource_mixed_content_allowed = false;
  summary.cef_request_resource_non_local_scheme_allowed = false;
  summary.cef_request_resource_file_scheme_allowed = false;
  summary.cef_request_resource_data_scheme_allowed = false;
  summary.cef_request_resource_blob_scheme_allowed = false;
  summary.cef_request_resource_about_scheme_allowed = false;
  summary.cef_request_resource_custom_scheme_allowed = false;
  summary.cef_request_resource_subresource_allowed = false;
  summary.cef_request_resource_script_allowed = false;
  summary.cef_request_resource_xhr_fetch_allowed = false;
  summary.cef_request_resource_packaged_local_start_page_only = true;
  summary.cef_request_resource_local_file_read_allowed = false;
  summary.cef_request_resource_local_file_write_allowed = false;
  summary.cef_request_resource_fetch_performed = false;
  summary.cef_request_resource_permission_allows_external_resources = false;
  return summary;
}

void print_cef_request_resource_policy_report(std::ostream& output,
                                              const CefRequestResourcePolicySummary& summary) {
  output << "\n== CEF request/resource policy (locked scaffold) ==\n";
  output << "  cef_request_resource_policy_present: "
         << (summary.cef_request_resource_policy_present ? "true" : "false") << '\n';
  output << "  cef_request_resource_permission_default: "
         << summary.cef_request_resource_permission_default << '\n';
  output << "  cef_request_resource_permission_enforcement_mode: "
         << summary.cef_request_resource_permission_enforcement_mode << '\n';
  output << "  cef_request_resource_handler_hook_wired: "
         << (summary.cef_request_resource_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_request_resource_external_requests_allowed: "
         << (summary.cef_request_resource_external_requests_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_direct_clearnet_allowed: "
         << (summary.cef_request_resource_direct_clearnet_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_websocket_allowed: "
         << (summary.cef_request_resource_websocket_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_webrtc_allowed: "
         << (summary.cef_request_resource_webrtc_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_redirect_external_allowed: "
         << (summary.cef_request_resource_redirect_external_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_third_party_allowed: "
         << (summary.cef_request_resource_third_party_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_mixed_content_allowed: "
         << (summary.cef_request_resource_mixed_content_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_non_local_scheme_allowed: "
         << (summary.cef_request_resource_non_local_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_file_scheme_allowed: "
         << (summary.cef_request_resource_file_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_data_scheme_allowed: "
         << (summary.cef_request_resource_data_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_blob_scheme_allowed: "
         << (summary.cef_request_resource_blob_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_about_scheme_allowed: "
         << (summary.cef_request_resource_about_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_custom_scheme_allowed: "
         << (summary.cef_request_resource_custom_scheme_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_subresource_allowed: "
         << (summary.cef_request_resource_subresource_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_script_allowed: "
         << (summary.cef_request_resource_script_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_xhr_fetch_allowed: "
         << (summary.cef_request_resource_xhr_fetch_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_packaged_local_start_page_only: "
         << (summary.cef_request_resource_packaged_local_start_page_only ? "true" : "false")
         << '\n';
  output << "  cef_request_resource_local_file_read_allowed: "
         << (summary.cef_request_resource_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_local_file_write_allowed: "
         << (summary.cef_request_resource_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_request_resource_fetch_performed: "
         << (summary.cef_request_resource_fetch_performed ? "true" : "false") << '\n';
  output << "  cef_request_resource_permission_allows_external_resources: "
         << (summary.cef_request_resource_permission_allows_external_resources ? "true" : "false")
         << '\n';
  output << "  Note: request/resource policy is scaffolded only; request handlers are not "
            "wired.\n";
  output << "  Note: external, unknown, and clearnet resource paths are blocked by default.\n";
  output << "  Note: only packaged local start-page main-frame targets may be allowed.\n";
  output << "  Note: WebSocket, WebRTC, XHR/fetch, and external redirects remain blocked.\n";
  output << "  Note: no resource fetching, local file reads/writes, or network validation.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefRequestResourcePolicySummary CefRequestResourcePolicyScaffold::locked_defaults() {
  CefRequestResourcePolicySummary summary;
  summary.cef_request_resource_policy_present = true;
  return apply_cef_request_resource_scaffold_defaults(std::move(summary));
}

bool CefRequestResourcePolicyScaffold::blocks_external_resources_by_default(
    const CefRequestResourcePolicySummary& summary) {
  return summary.cef_request_resource_policy_present
         && summary.cef_request_resource_permission_default == "deny"
         && summary.cef_request_resource_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_request_resource_handler_hook_wired
         && !summary.cef_request_resource_external_requests_allowed
         && !summary.cef_request_resource_direct_clearnet_allowed
         && !summary.cef_request_resource_websocket_allowed
         && !summary.cef_request_resource_webrtc_allowed
         && !summary.cef_request_resource_redirect_external_allowed
         && !summary.cef_request_resource_third_party_allowed
         && !summary.cef_request_resource_mixed_content_allowed
         && !summary.cef_request_resource_non_local_scheme_allowed
         && !summary.cef_request_resource_file_scheme_allowed
         && !summary.cef_request_resource_data_scheme_allowed
         && !summary.cef_request_resource_blob_scheme_allowed
         && !summary.cef_request_resource_about_scheme_allowed
         && !summary.cef_request_resource_custom_scheme_allowed
         && !summary.cef_request_resource_subresource_allowed
         && !summary.cef_request_resource_script_allowed
         && !summary.cef_request_resource_xhr_fetch_allowed
         && summary.cef_request_resource_packaged_local_start_page_only
         && !summary.cef_request_resource_local_file_read_allowed
         && !summary.cef_request_resource_local_file_write_allowed
         && !summary.cef_request_resource_fetch_performed
         && !summary.cef_request_resource_permission_allows_external_resources;
}

namespace {

CefRequestResourcePlaceholderResult make_block_result(
    CefRequestResourceOperation operation,
    const std::string& reason_code,
    const std::string& user_safe_message) {
  return CefRequestResourcePlaceholderResult{
      CefRequestResourcePermissionDecision::Block,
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

CefRequestResourcePlaceholderResult make_start_page_allow_result(
    const std::string& reason_code,
    const std::string& user_safe_message) {
  return CefRequestResourcePlaceholderResult{
      CefRequestResourcePermissionDecision::AllowPackagedLocalStartPageOnly,
      CefRequestResourceOperation::MainFrameNavigation,
      reason_code,
      user_safe_message,
      true,
      false,
      true,
      false,
      false,
      false,
      false,
  };
}

const char* request_resource_block_message(CefRequestResourceOperation operation) {
  switch (operation) {
    case CefRequestResourceOperation::MainFrameNavigation:
      return "External main-frame navigation is blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Subresource:
      return "Subresource requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Script:
      return "Script requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Stylesheet:
      return "Stylesheet requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Image:
      return "Image requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Font:
      return "Font requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Media:
      return "Media requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::XhrFetch:
      return "XHR/fetch requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Websocket:
      return "WebSocket requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Webrtc:
      return "WebRTC/network-like requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Redirect:
      return "External redirects are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::ThirdPartyRequest:
      return "Third-party requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::MixedContentResource:
      return "Mixed-content resources are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::NonLocalScheme:
      return "Non-local scheme requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::FileScheme:
      return "File scheme requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::DataScheme:
      return "Data scheme requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::BlobScheme:
      return "Blob scheme requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::AboutScheme:
      return "About scheme requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::CustomScheme:
      return "Custom scheme requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::DirectClearnetRequest:
      return "Direct clearnet requests are blocked by default in the private alpha scaffold.";
    case CefRequestResourceOperation::Unknown:
      return "Unknown resource requests are blocked by default in the private alpha scaffold.";
  }
  return "Resource requests are blocked by default in the private alpha scaffold.";
}

std::string request_resource_reason_code(CefRequestResourceOperation operation) {
  return std::string("request_resource_") + cef_request_resource_operation_label(operation)
         + "_blocked_default";
}

}  // namespace

CefRequestResourcePlaceholderResult
CefRequestResourcePolicyScaffold::evaluate_main_frame_request_placeholder(
    const std::string& url_label,
    const std::string& origin_label) {
  (void)origin_label;
  if (!url_label.empty() && is_safe_local_cef_start_page_target(url_label)) {
    return make_start_page_allow_result(
        "request_resource_main_frame_allow_packaged_local_start_page_only",
        "Packaged local start page main-frame navigation is the only allowed request path in "
        "the private alpha scaffold.");
  }
  return make_block_result(
      CefRequestResourceOperation::MainFrameNavigation,
      "request_resource_main_frame_blocked_default",
      "External main-frame navigation is blocked by default in the private alpha scaffold.");
}

CefRequestResourcePlaceholderResult
CefRequestResourcePolicyScaffold::evaluate_subresource_request_placeholder(
    CefRequestResourceOperation operation,
    const std::string& url_label,
    const std::string& origin_label) {
  (void)url_label;
  (void)origin_label;
  return make_block_result(
      operation,
      request_resource_reason_code(operation),
      request_resource_block_message(operation));
}

CefRequestResourcePlaceholderResult
CefRequestResourcePolicyScaffold::evaluate_script_request_placeholder(
    const std::string& url_label,
    const std::string& origin_label) {
  (void)url_label;
  (void)origin_label;
  return make_block_result(
      CefRequestResourceOperation::Script,
      "request_resource_script_blocked_default",
      "Script requests are blocked by default in the private alpha scaffold.");
}

CefRequestResourcePlaceholderResult CefRequestResourcePolicyScaffold::evaluate_xhr_fetch_placeholder(
    const std::string& url_label,
    const std::string& origin_label) {
  (void)url_label;
  (void)origin_label;
  return make_block_result(
      CefRequestResourceOperation::XhrFetch,
      "request_resource_xhr_fetch_blocked_default",
      "XHR/fetch requests are blocked by default in the private alpha scaffold.");
}

CefRequestResourcePlaceholderResult CefRequestResourcePolicyScaffold::evaluate_redirect_placeholder(
    const std::string& url_label,
    const std::string& origin_label) {
  (void)origin_label;
  if (!url_label.empty() && is_safe_local_cef_start_page_target(url_label)) {
    return make_start_page_allow_result(
        "request_resource_redirect_allow_packaged_local_start_page_only",
        "Only packaged local start-page redirect targets may be considered in the private alpha "
        "scaffold.");
  }
  return make_block_result(
      CefRequestResourceOperation::Redirect,
      "request_resource_redirect_external_blocked_default",
      "External redirects are blocked by default in the private alpha scaffold.");
}

CefRequestResourcePlaceholderResult
CefRequestResourcePolicyScaffold::evaluate_scheme_request_placeholder(
    CefRequestResourceOperation scheme_operation,
    const std::string& url_label,
    const std::string& origin_label) {
  (void)url_label;
  (void)origin_label;
  return make_block_result(
      scheme_operation,
      request_resource_reason_code(scheme_operation),
      request_resource_block_message(scheme_operation));
}

}  // namespace ltor_cef
