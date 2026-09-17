#include "ltor_desktop/protocol_gate.hpp"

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

ProtocolGateRequest make_request(const std::string& url, const std::string& scheme) {
  return ProtocolGateRequest{
      url,
      ProtocolGate::normalize_url(url),
      scheme,
      "",
      true,
      "not_configured",
      false,
      false,
  };
}

void print_decision_line(std::ostream& output,
                         const std::string& label,
                         const ProtocolGateDecision& decision) {
  output << "  " << label << ": " << cef_hook_decision_label(decision.decision) << " ("
         << decision.reason_code << ") — " << decision.user_safe_message << '\n';
}

}  // namespace

ProtocolGate::ProtocolGate(ActionGateSummary gate_summary)
    : gate_summary_(std::move(gate_summary)), hook_handler_(gate_summary_) {}

const ActionGateSummary& ProtocolGate::gate_summary() const {
  return gate_summary_;
}

std::string ProtocolGate::normalize_url(const std::string& url) {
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

std::string ProtocolGate::extract_scheme(const std::string& url) {
  const std::string lower = to_lower(url);
  const auto scheme_end = lower.find("://");
  if (scheme_end != std::string::npos) {
    return lower.substr(0, scheme_end);
  }

  const auto colon = lower.find(':');
  if (colon != std::string::npos) {
    return lower.substr(0, colon);
  }

  return "";
}

bool ProtocolGate::is_external_app_scheme(const std::string& scheme, const std::string& url) {
  const std::string resolved = scheme.empty() ? extract_scheme(url) : to_lower(scheme);
  const std::string lower_url = to_lower(url);

  return resolved == "mailto" || resolved == "magnet" || resolved == "tel" ||
         resolved == "sms" || resolved == "intent" || starts_with_case_insensitive(lower_url, "mailto:") ||
         starts_with_case_insensitive(lower_url, "magnet:") ||
         starts_with_case_insensitive(lower_url, "tel:") ||
         starts_with_case_insensitive(lower_url, "sms:") ||
         starts_with_case_insensitive(lower_url, "intent:");
}

bool ProtocolGate::is_unsafe_scheme(const std::string& scheme, const std::string& url) {
  const std::string resolved = scheme.empty() ? extract_scheme(url) : to_lower(scheme);
  const std::string lower_url = to_lower(url);
  return resolved == "javascript" || resolved == "data" ||
         starts_with_case_insensitive(lower_url, "javascript:") ||
         starts_with_case_insensitive(lower_url, "data:");
}

bool ProtocolGate::is_ltor_local_start_page_url(const std::string& normalized_url) {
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

ProtocolGateDecision ProtocolGate::make_decision(const ProtocolGateRequest& request,
                                                 CefHookDecision decision,
                                                 const std::string& reason_code,
                                                 const std::string& user_safe_message,
                                                 bool tor_readiness_required) const {
  ProtocolGateDecision result{
      decision,
      reason_code,
      user_safe_message,
      request.protocol_scheme.empty() ? extract_scheme(request.normalized_target)
                                      : request.protocol_scheme,
      request.normalized_target,
      tor_readiness_required,
      reason_code == "session_wipe_in_progress",
      true,
  };

  if (!wording_is_safe(result.user_safe_message)) {
    result.user_safe_message =
        "This external protocol launch is gated by Lethe Browser policy placeholders.";
  }

  return result;
}

ProtocolGateDecision ProtocolGate::evaluate_protocol_request_placeholder(
    const ProtocolGateRequest& request) const {
  const std::string scheme =
      request.protocol_scheme.empty() ? extract_scheme(request.normalized_target)
                                      : to_lower(request.protocol_scheme);

  if (gate_summary_.session_wipe_in_progress) {
    return make_decision(
        request,
        CefHookDecision::Block,
        "session_wipe_in_progress",
        "External protocol launches are blocked while New Identity wipe planning is in progress.",
        false);
  }

  if (request.is_internal_source && is_ltor_local_start_page_url(request.normalized_target) &&
      (scheme == "file" || scheme == "lethe")) {
    return make_decision(
        request,
        CefHookDecision::Allow,
        "internal_local_asset",
        "Internal local generated assets may be referenced without launching external handlers.",
        false);
  }

  if (starts_with_case_insensitive(request.normalized_target, "file://") &&
      !is_ltor_local_start_page_url(request.normalized_target)) {
    return make_decision(request,
                         CefHookDecision::Block,
                         "unsafe_file_url",
                         "Local file protocol launches are blocked by default.",
                         false);
  }

  if (is_external_app_scheme(scheme, request.normalized_target)) {
    return make_decision(
        request,
        CefHookDecision::Block,
        "external_protocol_blocked",
        "External application protocol launches are blocked by default.",
        false);
  }

  if (is_unsafe_scheme(scheme, request.normalized_target)) {
    return make_decision(request,
                         CefHookDecision::Block,
                         "unsafe_scheme",
                         "This protocol scheme is blocked by default.",
                         false);
  }

  if (!gate_summary_.tor_can_browse) {
    return make_decision(
        request,
        CefHookDecision::Block,
        "external_protocol_blocked",
        "External protocol launches remain blocked until Tor is ready.",
        true);
  }

  return make_decision(request,
                       CefHookDecision::Block,
                       "external_protocol_blocked",
                       "External protocol launches are blocked by default.",
                       false);
}

ProtocolGateDecision ProtocolGate::on_before_external_protocol_placeholder(
    const ProtocolGateRequest& request) const {
  return evaluate_protocol_request_placeholder(request);
}

std::vector<std::pair<std::string, ProtocolGateRequest>> sample_protocol_gate_requests() {
  return {
      {"mailto:test@example.com", make_request("mailto:test@example.com", "mailto")},
      {"magnet:?xt=urn:btih:example", make_request("magnet:?xt=urn:btih:example", "magnet")},
      {"tel:+15551212", make_request("tel:+15551212", "tel")},
      {"javascript:alert(1)", make_request("javascript:alert(1)", "javascript")},
      {"file:///etc/passwd", make_request("file:///etc/passwd", "file")},
      {"custom://handler", make_request("custom://handler", "custom")},
  };
}

void print_sample_protocol_gate_decisions(std::ostream& output,
                                          const ActionGateSummary& gate_summary) {
  const ProtocolGate gate(gate_summary);

  output << "Protocol gating (placeholder path: CEF external protocol -> protocol gate)\n";
  output << "CEF runtime enforcement is not active. Real protocol callbacks are not wired.\n";
  output << "Tor can browse: " << (gate_summary.tor_can_browse ? "true" : "false") << '\n';

  output << "Current placeholder state:\n";
  for (const auto& [label, request] : sample_protocol_gate_requests()) {
    print_decision_line(output, label, gate.evaluate_protocol_request_placeholder(request));
  }

  output << "Privacy note: protocol blocking reduces handler exposure but does not guarantee "
            "anonymity.\n";
}

}  // namespace ltor_desktop
