#include "ltor_desktop/cef_hook_interfaces.hpp"

#include <cctype>
#include <iostream>

namespace ltor_desktop {

namespace {

bool starts_with_case_insensitive(const std::string& value, const std::string& prefix) {
  if (value.size() < prefix.size()) {
    return false;
  }

  for (std::size_t index = 0; index < prefix.size(); ++index) {
    if (std::tolower(static_cast<unsigned char>(value[index])) !=
        std::tolower(static_cast<unsigned char>(prefix[index]))) {
      return false;
    }
  }

  return true;
}

bool is_file_url(const std::string& url) {
  return starts_with_case_insensitive(url, "file:");
}

bool is_external_app_scheme(const std::string& url) {
  return starts_with_case_insensitive(url, "mailto:") ||
         starts_with_case_insensitive(url, "magnet:");
}

std::string extract_scheme(const std::string& url) {
  const auto colon = url.find(':');
  if (colon == std::string::npos) {
    return "";
  }

  return url.substr(0, colon);
}

CefHookDecision parse_hook_decision(const std::string& decision) {
  if (decision == "allow") {
    return CefHookDecision::Allow;
  }
  if (decision == "block") {
    return CefHookDecision::Block;
  }
  if (decision == "require_user_confirmation") {
    return CefHookDecision::RequireUserConfirmation;
  }

  return CefHookDecision::Defer;
}

std::string user_safe_message_for_reason(const std::string& reason) {
  if (reason == "tor_not_ready") {
    return "Tor is not ready. This action is temporarily unavailable.";
  }
  if (reason == "session_wipe_in_progress") {
    return "This action is unavailable while session wipe planning is in progress.";
  }
  if (reason == "new_identity_already_in_progress") {
    return "New Identity is already in progress.";
  }
  if (reason == "file_url_blocked") {
    return "Local file URLs are blocked by default.";
  }
  if (reason == "external_app_launch") {
    return "External application launches are blocked by default.";
  }
  if (reason == "cef_enforcement_placeholder") {
    return "Navigation is permitted by policy but deferred until CEF enforcement is implemented.";
  }
  if (reason == "download_enforcement_placeholder") {
    return "Download is permitted by policy but deferred until CEF download enforcement is implemented.";
  }
  if (reason == "shutdown_eligible") {
    return "Browser shutdown can proceed.";
  }
  if (reason == "policy_reload_placeholder") {
    return "Policy reload is planned for a future native bridge release.";
  }
  if (reason == "resource_request_placeholder") {
    return "Subresource requests are gated by the same policy model as navigation.";
  }
  if (reason == "permission_request_placeholder") {
    return "Site permission requests require explicit user confirmation by default.";
  }
  if (reason == "popup_request_placeholder") {
    return "Popup and new-window requests are gated like navigation.";
  }

  return "This action is gated by Lethe Browser policy placeholders.";
}

PlannedCefHookInterface make_planned_hook(CefHookKind kind,
                                          const char* hook_name,
                                          const char* future_cef_callback,
                                          const char* action_gate_source,
                                          bool wired) {
  return PlannedCefHookInterface{
      kind,
      hook_name,
      future_cef_callback,
      action_gate_source,
      wired,
  };
}

}  // namespace

const char* cef_hook_decision_label(CefHookDecision decision) {
  switch (decision) {
    case CefHookDecision::Allow:
      return "allow";
    case CefHookDecision::Block:
      return "block";
    case CefHookDecision::Defer:
      return "defer";
    case CefHookDecision::RequireUserConfirmation:
      return "require_user_confirmation";
  }

  return "unknown";
}

const char* cef_hook_kind_label(CefHookKind kind) {
  switch (kind) {
    case CefHookKind::BeforeNavigation:
      return "before_navigation";
    case CefHookKind::BeforeResourceRequest:
      return "before_resource_request";
    case CefHookKind::BeforeDownload:
      return "before_download";
    case CefHookKind::BeforePopup:
      return "before_popup";
    case CefHookKind::BeforePermissionRequest:
      return "before_permission_request";
    case CefHookKind::BeforeExternalProtocol:
      return "before_external_protocol";
    case CefHookKind::OnBrowserShutdown:
      return "on_browser_shutdown";
    case CefHookKind::OnNewIdentityRequest:
      return "on_new_identity_request";
  }

  return "unknown";
}

std::vector<PlannedCefHookInterface> planned_cef_hook_interfaces() {
  return {
      make_planned_hook(CefHookKind::BeforeNavigation, "before_navigation",
                        "CefRequestHandler::OnBeforeBrowse",
                        "navigation_gate.on_before_browse_navigation_placeholder", true),
      make_planned_hook(CefHookKind::BeforeResourceRequest, "before_resource_request",
                        "CefRequestHandler::OnBeforeResourceLoad",
                        "action_gate_summary.navigation_* (placeholder mapping)", false),
      make_planned_hook(CefHookKind::BeforeDownload, "before_download",
                        "CefDownloadHandler::CanDownload / OnBeforeDownload",
                        "download_gate.on_before_download_placeholder", true),
      make_planned_hook(CefHookKind::BeforePopup, "before_popup",
                        "CefLifeSpanHandler::OnBeforePopup",
                        "permission_gate.on_before_popup_placeholder", true),
      make_planned_hook(CefHookKind::BeforePermissionRequest, "before_permission_request",
                        "CefPermissionHandler::OnRequestMediaAccessPermission",
                        "permission_gate.on_before_permission_placeholder", true),
      make_planned_hook(CefHookKind::BeforeExternalProtocol, "before_external_protocol",
                        "CefRequestHandler::OnProtocolExecution",
                        "protocol_gate.on_before_external_protocol_placeholder", true),
      make_planned_hook(CefHookKind::OnBrowserShutdown, "on_browser_shutdown",
                        "CefApp / browser process shutdown hooks",
                        "action_gate_summary.sample_shutdown_decision", false),
      make_planned_hook(CefHookKind::OnNewIdentityRequest, "on_new_identity_request",
                        "Native shell New Identity action",
                        "action_gate_summary.sample_new_identity_decision", false),
  };
}

CefHookRequestContext make_hook_request_context(const ActionGateSummary& gate_summary) {
  return CefHookRequestContext{
      gate_summary.enforcement_state,
      gate_summary.policy_loaded,
      gate_summary.policy_failed,
      gate_summary.tor_status,
      gate_summary.tor_can_browse,
      gate_summary.session_wipe_in_progress,
  };
}

CefActionGateHookAdapter::CefActionGateHookAdapter(ActionGateSummary gate_summary)
    : gate_summary_(std::move(gate_summary)) {}

const ActionGateSummary& CefActionGateHookAdapter::gate_summary() const {
  return gate_summary_;
}

CefHookDecisionResult CefActionGateHookAdapter::from_gate_strings(
    const std::string& decision,
    const std::string& reason) const {
  CefHookDecisionResult result{
      parse_hook_decision(decision),
      reason,
      user_safe_message_for_reason(reason),
      decision == "defer",
      reason == "tor_not_ready" || reason == "defer_until_tor_ready",
      reason == "session_wipe_in_progress" ||
          reason == "new_identity_already_in_progress",
      decision == "require_user_confirmation",
      true,
  };

  return result;
}

CefHookDecisionResult CefActionGateHookAdapter::navigation_style_result(
    const std::string& url) const {
  if (is_external_app_scheme(url)) {
    return from_gate_strings("block", "external_app_launch");
  }

  if (is_file_url(url)) {
    return from_gate_strings(gate_summary_.sample_navigation_file_decision,
                               gate_summary_.sample_navigation_file_reason);
  }

  return from_gate_strings(gate_summary_.sample_navigation_https_decision,
                           gate_summary_.sample_navigation_https_reason);
}

CefHookDecisionResult CefActionGateHookAdapter::before_navigation(
    const CefBeforeNavigationRequest& request) const {
  (void)request.user_initiated;
  return navigation_style_result(request.requested_url);
}

CefHookDecisionResult CefActionGateHookAdapter::before_resource_request(
    const CefBeforeResourceRequest& request) const {
  (void)request.resource_type;
  (void)request.is_main_frame;

  if (is_external_app_scheme(request.requested_url)) {
    return from_gate_strings("block", "external_app_launch");
  }

  const auto navigation = navigation_style_result(request.requested_url);
  if (navigation.decision == CefHookDecision::Allow) {
    return from_gate_strings("defer", "resource_request_placeholder");
  }

  return navigation;
}

CefHookDecisionResult CefActionGateHookAdapter::before_download(
    const CefBeforeDownloadRequest& request) const {
  (void)request.user_initiated;
  (void)request.requested_url;
  return from_gate_strings(gate_summary_.sample_download_decision,
                           gate_summary_.sample_download_reason);
}

CefHookDecisionResult CefActionGateHookAdapter::before_popup(
    const CefBeforePopupRequest& request) const {
  (void)request.opener_url;
  const auto navigation = navigation_style_result(request.target_url);
  if (navigation.decision == CefHookDecision::Allow) {
    return from_gate_strings("defer", "popup_request_placeholder");
  }

  return navigation;
}

CefHookDecisionResult CefActionGateHookAdapter::before_permission_request(
    const CefBeforePermissionRequest& request) const {
  (void)request.origin_url;
  (void)request.permission_name;

  if (gate_summary_.policy_failed) {
    return from_gate_strings("block", "enforcement_failed");
  }

  if (!gate_summary_.policy_loaded || !gate_summary_.tor_can_browse) {
    return navigation_style_result("https://example.com");
  }

  return from_gate_strings("require_user_confirmation", "permission_request_placeholder");
}

CefHookDecisionResult CefActionGateHookAdapter::before_external_protocol(
    const CefBeforeExternalProtocolRequest& request) const {
  const std::string scheme =
      request.protocol_scheme.empty() ? extract_scheme(request.requested_url)
                                      : request.protocol_scheme;
  (void)scheme;

  if (is_external_app_scheme(request.requested_url)) {
    return from_gate_strings("block", "external_app_launch");
  }

  return navigation_style_result(request.requested_url);
}

CefHookDecisionResult CefActionGateHookAdapter::on_browser_shutdown(
    const CefOnBrowserShutdownRequest& request) const {
  (void)request.wipe_on_close_requested;
  return from_gate_strings(gate_summary_.sample_shutdown_decision, "shutdown_eligible");
}

CefHookDecisionResult CefActionGateHookAdapter::on_new_identity_request(
    const CefOnNewIdentityRequest& request) const {
  (void)request.user_confirmed;

  const std::string& decision = gate_summary_.sample_new_identity_decision;
  const std::string reason =
      decision == "allow" ? "new_identity_eligible" : "new_identity_already_in_progress";

  return from_gate_strings(decision, reason);
}

CefPlaceholderHookHandler::CefPlaceholderHookHandler(ActionGateSummary gate_summary)
    : adapter_(std::move(gate_summary)) {}

const CefActionGateHookAdapter& CefPlaceholderHookHandler::adapter() const {
  return adapter_;
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefBeforeNavigationRequest& request) const {
  if (kind != CefHookKind::BeforeNavigation) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.before_navigation(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefBeforeResourceRequest& request) const {
  if (kind != CefHookKind::BeforeResourceRequest) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.before_resource_request(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefBeforeDownloadRequest& request) const {
  if (kind != CefHookKind::BeforeDownload) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.before_download(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefBeforePopupRequest& request) const {
  if (kind != CefHookKind::BeforePopup) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.before_popup(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefBeforePermissionRequest& request) const {
  if (kind != CefHookKind::BeforePermissionRequest) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.before_permission_request(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefBeforeExternalProtocolRequest& request) const {
  if (kind != CefHookKind::BeforeExternalProtocol) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.before_external_protocol(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefOnBrowserShutdownRequest& request) const {
  if (kind != CefHookKind::OnBrowserShutdown) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.on_browser_shutdown(request);
}

CefHookDecisionResult CefPlaceholderHookHandler::handle(
    CefHookKind kind,
    const CefOnNewIdentityRequest& request) const {
  if (kind != CefHookKind::OnNewIdentityRequest) {
    return CefHookDecisionResult{
        CefHookDecision::Block,
        "unsupported_hook_request",
        "Hook kind does not match request type.",
        false,
        false,
        false,
        false,
        true,
    };
  }

  return adapter_.on_new_identity_request(request);
}

void print_cef_hook_interface_summary(std::ostream& output,
                                      const ActionGateSummary& gate_summary) {
  const CefActionGateHookAdapter adapter(gate_summary);
  const CefHookRequestContext context = make_hook_request_context(gate_summary);

  output << "CEF hook interfaces: placeholder scaffold (OnBeforeBrowse wired to navigation gate)\n";
  output << "Hook adapter source: "
         << (gate_summary.loaded_from_bridge ? "action_gate_summary.json"
                                             : "cpp_fallback_defaults")
         << '\n';
  output << "Enforcement state: " << context.enforcement_state << '\n';
  output << "Policy loaded: " << (context.policy_loaded ? "true" : "false") << '\n';
  output << "Tor can browse: " << (context.tor_can_browse ? "true" : "false") << '\n';

  output << "Planned CEF hook boundaries:\n";
  for (const auto& hook : planned_cef_hook_interfaces()) {
    output << "  - " << cef_hook_kind_label(hook.kind) << " (" << hook.hook_name
           << ") -> " << hook.future_cef_callback << " ["
           << (hook.wired ? "wired" : "placeholder") << "]\n";
  }

  const CefBeforeNavigationRequest navigation_request{
      "https://example.com",
      true,
      context,
  };
  const CefBeforeNavigationRequest file_request{
      "file:///etc/passwd",
      true,
      context,
  };
  const CefBeforeDownloadRequest download_request{
      "https://example.com/file.zip",
      true,
      "file.zip",
      "application/octet-stream",
      -1,
      true,
      "not_configured",
      false,
      false,
      "user_chosen_destination",
      context,
  };

  const auto navigation = adapter.before_navigation(navigation_request);
  const auto file_navigation = adapter.before_navigation(file_request);
  const auto download = adapter.before_download(download_request);
  const auto shutdown = adapter.on_browser_shutdown({true, context});
  const auto new_identity = adapter.on_new_identity_request({true, context});

  output << "Sample hook decisions (placeholder adapter):\n";
  output << "  before_navigation(https): " << cef_hook_decision_label(navigation.decision)
         << " (" << navigation.internal_reason << ")\n";
  output << "  before_navigation(file): "
         << cef_hook_decision_label(file_navigation.decision) << " ("
         << file_navigation.internal_reason << ")\n";
  output << "  before_download: " << cef_hook_decision_label(download.decision) << " ("
         << download.internal_reason << ")\n";
  output << "  on_browser_shutdown: " << cef_hook_decision_label(shutdown.decision) << '\n';
  output << "  on_new_identity_request: " << cef_hook_decision_label(new_identity.decision)
         << '\n';
  output << "Privacy note: hook placeholders reduce common risks but do not guarantee "
            "anonymity.\n";
}

}  // namespace ltor_desktop
