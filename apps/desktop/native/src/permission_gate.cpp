#include "ltor_desktop/permission_gate.hpp"

#include <algorithm>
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

std::string to_lower(std::string value) {
  std::transform(value.begin(), value.end(), value.begin(), [](unsigned char ch) {
    return static_cast<char>(std::tolower(ch));
  });
  return value;
}

bool wording_is_safe(const std::string& message) {
  const std::string lower = to_lower(message);
  return lower.find("untraceable") == std::string::npos &&
         lower.find("guaranteed anonymous") == std::string::npos;
}

PermissionGateRequest make_permission_request(const std::string& origin,
                                              const std::string& kind) {
  return PermissionGateRequest{
      origin,
      PermissionGate::normalize_url(origin),
      kind,
      true,
      true,
      "not_configured",
      false,
      false,
  };
}

PopupGateRequest make_popup_request(const std::string& target, const std::string& opener) {
  return PopupGateRequest{
      target,
      PermissionGate::normalize_url(target),
      opener,
      true,
      "not_configured",
      false,
      false,
  };
}

void print_permission_line(std::ostream& output,
                           const std::string& label,
                           const PermissionGateDecision& decision) {
  output << "  " << label << ": " << cef_hook_decision_label(decision.decision) << " ("
         << decision.reason_code << ") — " << decision.user_safe_message << '\n';
}

}  // namespace

PermissionGate::PermissionGate(ActionGateSummary gate_summary)
    : gate_summary_(std::move(gate_summary)), hook_handler_(gate_summary_) {}

const ActionGateSummary& PermissionGate::gate_summary() const {
  return gate_summary_;
}

std::string PermissionGate::normalize_url(const std::string& url) {
  std::size_t start = 0;
  while (start < url.size() && std::isspace(static_cast<unsigned char>(url[start])) != 0) {
    ++start;
  }

  std::size_t end = url.size();
  while (end > start && std::isspace(static_cast<unsigned char>(url[end - 1])) != 0) {
    --end;
  }

  return url.substr(start, end - start);
}

std::string PermissionGate::normalize_permission_kind(const std::string& kind) {
  std::string lower = to_lower(kind);
  std::replace(lower.begin(), lower.end(), '_', '-');

  if (lower == "geo") {
    return "geolocation";
  }
  if (lower == "video-capture" || lower == "videocapture") {
    return "camera";
  }
  if (lower == "audio-capture" || lower == "audiocapture") {
    return "microphone";
  }
  if (lower == "notification") {
    return "notifications";
  }
  if (lower == "clipboardread") {
    return "clipboard-read";
  }
  if (lower == "clipboardwrite") {
    return "clipboard-write";
  }
  if (lower == "persistent-storage" || lower == "persistentstorage") {
    return "filesystem";
  }
  if (lower == "window-open" || lower == "new-window" || lower == "newwindow") {
    return "popup";
  }
  if (lower.empty()) {
    return "unknown";
  }
  if (lower == "geolocation" || lower == "camera" || lower == "microphone" ||
      lower == "notifications" || lower == "midi" || lower == "hid" || lower == "serial" ||
      lower == "usb" || lower == "clipboard-read" || lower == "clipboard-write" ||
      lower == "filesystem" || lower == "popup") {
    return lower;
  }
  return "unknown";
}

bool PermissionGate::is_sensitive_permission(const std::string& kind) {
  const std::string normalized = normalize_permission_kind(kind);
  return normalized == "geolocation" || normalized == "camera" || normalized == "microphone" ||
         normalized == "notifications" || normalized == "midi" || normalized == "hid" ||
         normalized == "serial" || normalized == "usb" || normalized == "clipboard-read" ||
         normalized == "clipboard-write" || normalized == "filesystem";
}

bool PermissionGate::is_popup_permission_kind(const std::string& kind) {
  return normalize_permission_kind(kind) == "popup";
}

bool PermissionGate::is_limited_dev_permission(const std::string& kind) {
  const std::string normalized = normalize_permission_kind(kind);
  return normalized == "clipboard-read" || normalized == "clipboard-write";
}

bool PermissionGate::is_internal_browser_url(const std::string& normalized_url) {
  return starts_with_case_insensitive(normalized_url, "about:blank") ||
         starts_with_case_insensitive(normalized_url, "about:srcdoc");
}

bool PermissionGate::is_ltor_local_start_page_url(const std::string& normalized_url) {
  const std::string lower = to_lower(normalized_url);

  if (starts_with_case_insensitive(lower, "lethe://")) {
    std::string rest = lower.substr(8);
    if (rest.find('@') != std::string::npos) {
      return false;
    }
    const auto hash = rest.find('#');
    if (hash != std::string::npos) {
      rest = rest.substr(0, hash);
    }
    const auto query = rest.find('?');
    if (query != std::string::npos) {
      rest = rest.substr(0, query);
    }
    return rest == "home" || rest == "home/";
  }

  if (!starts_with_case_insensitive(lower, "file://")) {
    return false;
  }

  return lower.find("ltor-start-page") != std::string::npos ||
         lower.find("/generated/ltor-start-page") != std::string::npos ||
         lower.find("/generated/start_page") != std::string::npos;
}

bool PermissionGate::is_local_ui_dev_server_url(const std::string& normalized_url) {
  const std::string lower = to_lower(normalized_url);
  if (lower.find("example.com") != std::string::npos) {
    return false;
  }

  return starts_with_case_insensitive(lower, "http://127.0.0.1") ||
         starts_with_case_insensitive(lower, "http://localhost") ||
         starts_with_case_insensitive(lower, "http://[::1]");
}

PermissionGateDecision PermissionGate::make_decision(const std::string& permission_kind,
                                                     CefHookDecision decision,
                                                     const std::string& reason_code,
                                                     const std::string& user_safe_message,
                                                     bool tor_readiness_required) const {
  PermissionGateDecision result{
      decision,
      reason_code,
      user_safe_message,
      permission_kind,
      tor_readiness_required,
      reason_code == "session_wipe_in_progress",
      true,
  };

  if (!wording_is_safe(result.user_safe_message)) {
    result.user_safe_message = "This permission is gated by Lethe Browser policy placeholders.";
  }

  return result;
}

PermissionGateDecision PermissionGate::evaluate_permission_request_placeholder(
    const PermissionGateRequest& request) const {
  const std::string kind = normalize_permission_kind(request.permission_kind);

  if (gate_summary_.session_wipe_in_progress) {
    return make_decision(
        kind,
        CefHookDecision::Block,
        "session_wipe_in_progress",
        "Permissions are blocked while New Identity wipe planning is in progress.",
        false);
  }

  if (is_popup_permission_kind(kind)) {
    return make_decision(kind,
                         CefHookDecision::Block,
                         "popup_blocked",
                         "Popup and new-window requests are blocked by default.",
                         false);
  }

  if (request.is_internal_origin &&
      (is_internal_browser_url(request.normalized_origin) ||
       is_ltor_local_start_page_url(request.normalized_origin))) {
    return make_decision(
        kind,
        CefHookDecision::Defer,
        "cef_enforcement_placeholder",
        "Internal browser origins defer permission enforcement until CEF hooks are wired.",
        false);
  }

  if (is_local_ui_dev_server_url(request.normalized_origin)) {
    if (request.local_dev_mode_enabled && is_limited_dev_permission(kind)) {
      return make_decision(
          kind,
          CefHookDecision::Defer,
          "local_dev_permission_placeholder",
          "Limited developer-mode permission placeholder; real CEF enforcement is not wired yet.",
          false);
    }
    return make_decision(
        kind,
        CefHookDecision::Block,
        "permission_denied_by_default",
        "Local UI dev-server permissions require explicit developer mode and remain limited.",
        false);
  }

  if (is_sensitive_permission(kind)) {
    return make_decision(kind,
                         CefHookDecision::Block,
                         "sensitive_permission_blocked",
                         "Sensitive permissions are blocked by default.",
                         false);
  }

  if (kind == "unknown") {
    return make_decision(kind,
                         CefHookDecision::Block,
                         "permission_denied_by_default",
                         "Unknown permission kinds are denied by default.",
                         false);
  }

  if (!gate_summary_.tor_can_browse) {
    return make_decision(kind,
                         CefHookDecision::Defer,
                         "tor_not_ready",
                         "Permissions are deferred until Tor is ready.",
                         true);
  }

  return make_decision(
      kind,
      CefHookDecision::Defer,
      "cef_enforcement_placeholder",
      "Permission is not granted automatically; CEF enforcement is still a placeholder.",
      false);
}

PermissionGateDecision PermissionGate::evaluate_popup_request_placeholder(
    const PopupGateRequest& request) const {
  if (gate_summary_.session_wipe_in_progress) {
    return make_decision(
        "popup",
        CefHookDecision::Block,
        "session_wipe_in_progress",
        "Popups are blocked while New Identity wipe planning is in progress.",
        false);
  }

  if (request.is_internal_target &&
      (is_internal_browser_url(request.normalized_target) ||
       is_ltor_local_start_page_url(request.normalized_target))) {
    return make_decision(
        "popup",
        CefHookDecision::Allow,
        "internal_start_page",
        "Internal browser pages may open in placeholder popup flows.",
        false);
  }

  if (is_local_ui_dev_server_url(request.normalized_target)) {
    if (request.local_dev_mode_enabled) {
      return make_decision(
          "popup",
          CefHookDecision::Defer,
          "local_dev_permission_placeholder",
          "Local UI dev-server popups require explicit developer mode and remain limited.",
          false);
    }
    return make_decision("popup",
                         CefHookDecision::Block,
                         "popup_blocked",
                         "Local UI dev-server popups require explicit developer mode.",
                         false);
  }

  if (starts_with_case_insensitive(request.normalized_target, "file://") &&
      !is_ltor_local_start_page_url(request.normalized_target)) {
    return make_decision("popup",
                         CefHookDecision::Block,
                         "unsafe_file_url",
                         "Local file popups are blocked by default.",
                         false);
  }

  if (!gate_summary_.tor_can_browse) {
    return make_decision("popup",
                         CefHookDecision::Block,
                         "popup_blocked",
                         "External popups are blocked until Tor is ready.",
                         true);
  }

  return make_decision("popup",
                       CefHookDecision::Block,
                       "popup_blocked",
                       "External popups and new windows are blocked by default.",
                       false);
}

PermissionGateDecision PermissionGate::on_before_permission_placeholder(
    const PermissionGateRequest& request) const {
  return evaluate_permission_request_placeholder(request);
}

PermissionGateDecision PermissionGate::on_before_popup_placeholder(
    const PopupGateRequest& request) const {
  return evaluate_popup_request_placeholder(request);
}

std::vector<std::pair<std::string, PermissionGateRequest>> sample_permission_gate_requests() {
  return {
      {"geolocation [https://example.com]",
       make_permission_request("https://example.com", "geolocation")},
      {"camera [https://example.com]", make_permission_request("https://example.com", "camera")},
      {"notifications [https://example.com]",
       make_permission_request("https://example.com", "notifications")},
      {"clipboard-read [local dev]",
       []() {
         auto request = make_permission_request("http://127.0.0.1:5173", "clipboard-read");
         request.local_dev_mode_enabled = true;
         return request;
       }()},
  };
}

std::vector<std::pair<std::string, PopupGateRequest>> sample_popup_gate_requests() {
  return {
      {"https://example.com/popup [external]",
       make_popup_request("https://example.com/popup", "https://example.com")},
      {"about:blank [internal]", []() {
         auto request = make_popup_request("about:blank", "about:blank");
         request.is_internal_target = true;
         return request;
       }()},
  };
}

void print_sample_permission_gate_decisions(std::ostream& output,
                                            const ActionGateSummary& gate_summary) {
  const PermissionGate gate(gate_summary);

  output << "Permission gating (placeholder path: CEF permission/popup -> permission gate)\n";
  output << "CEF runtime enforcement is not active. Real permission callbacks are not wired.\n";
  output << "Tor can browse: " << (gate_summary.tor_can_browse ? "true" : "false") << '\n';

  output << "Current placeholder state:\n";
  for (const auto& [label, request] : sample_permission_gate_requests()) {
    print_permission_line(output, label, gate.evaluate_permission_request_placeholder(request));
  }

  output << "Popup samples:\n";
  for (const auto& [label, request] : sample_popup_gate_requests()) {
    print_permission_line(output, label, gate.evaluate_popup_request_placeholder(request));
  }

  output << "Privacy note: permission placeholders reduce exposure but do not guarantee "
            "anonymity.\n";
}

}  // namespace ltor_desktop
