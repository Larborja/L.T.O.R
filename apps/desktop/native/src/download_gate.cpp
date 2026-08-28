#include "ltor_desktop/download_gate.hpp"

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

bool wording_is_safe(const std::string& message) {
  const std::string lower = [&message]() {
    std::string copy = message;
    std::transform(copy.begin(), copy.end(), copy.begin(), [](unsigned char ch) {
      return static_cast<char>(std::tolower(ch));
    });
    return copy;
  }();

  return lower.find("untraceable") == std::string::npos &&
         lower.find("guaranteed anonymous") == std::string::npos;
}

bool is_external_download_url(const std::string& normalized_url) {
  return starts_with_case_insensitive(normalized_url, "http://") ||
         starts_with_case_insensitive(normalized_url, "https://");
}

bool is_unsafe_scheme(const std::string& url) {
  return starts_with_case_insensitive(url, "mailto:") ||
         starts_with_case_insensitive(url, "magnet:") ||
         starts_with_case_insensitive(url, "javascript:") ||
         starts_with_case_insensitive(url, "data:");
}

bool is_unsafe_file_url(const std::string& normalized_url) {
  return starts_with_case_insensitive(normalized_url, "file://") &&
         !DownloadGate::is_internal_local_asset_url(normalized_url);
}

DownloadGateRequest make_request(const std::string& url) {
  return DownloadGateRequest{
      url,
      DownloadGate::normalize_url(url),
      "",
      "",
      -1,
      true,
      true,
      "not_configured",
      false,
      false,
      "user_chosen_destination",
  };
}

void print_decision_line(std::ostream& output,
                         const std::string& label,
                         const DownloadGateDecision& decision) {
  output << "  " << label << ": " << cef_hook_decision_label(decision.decision) << " ("
         << decision.reason_code << ") — " << decision.user_safe_message << '\n';
}

}  // namespace

DownloadGate::DownloadGate(ActionGateSummary gate_summary)
    : gate_summary_(std::move(gate_summary)), hook_handler_(gate_summary_) {}

const ActionGateSummary& DownloadGate::gate_summary() const {
  return gate_summary_;
}

std::string DownloadGate::normalize_url(const std::string& url) {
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

bool DownloadGate::is_internal_local_asset_url(const std::string& normalized_url) {
  const std::string lower = [&normalized_url]() {
    std::string copy = normalized_url;
    std::transform(copy.begin(), copy.end(), copy.begin(), [](unsigned char ch) {
      return static_cast<char>(std::tolower(ch));
    });
    return copy;
  }();

  if (!starts_with_case_insensitive(lower, "file://")) {
    return false;
  }

  return lower.find("ltor-start-page") != std::string::npos ||
         lower.find("/generated/ltor-start-page") != std::string::npos ||
         lower.find("/generated/start_page") != std::string::npos;
}

DownloadGateDecision DownloadGate::from_hook_result(
    const CefHookDecisionResult& hook_result,
    const DownloadGateRequest& request,
    bool auto_open_allowed,
    bool metadata_persistence_allowed,
    const std::string& resume_mode) const {
  DownloadGateDecision decision{
      hook_result.decision,
      hook_result.internal_reason,
      hook_result.user_safe_message,
      request.normalized_url,
      hook_result.tor_readiness_required,
      hook_result.session_wipe_blocks_action,
      hook_result.placeholder_only,
      auto_open_allowed,
      metadata_persistence_allowed,
      resume_mode,
  };

  if (!wording_is_safe(decision.user_safe_message)) {
    decision.user_safe_message = "This download is gated by Lethe Browser policy placeholders.";
  }

  return decision;
}

DownloadGateDecision DownloadGate::make_decision(const DownloadGateRequest& request,
                                               CefHookDecision decision,
                                               const std::string& reason_code,
                                               const std::string& user_safe_message,
                                               bool tor_readiness_required) const {
  return DownloadGateDecision{
      decision,
      reason_code,
      user_safe_message,
      request.normalized_url,
      tor_readiness_required,
      reason_code == "session_wipe_in_progress",
      true,
      false,
      false,
      "same_session_only",
  };
}

DownloadGateDecision DownloadGate::evaluate_download_request_placeholder(
    const DownloadGateRequest& request) const {
  if (gate_summary_.session_wipe_in_progress) {
    return make_decision(
        request,
        CefHookDecision::Block,
        "session_wipe_in_progress",
        "Downloads are blocked while New Identity wipe planning is in progress.",
        false);
  }

  if (request.is_internal_local_asset &&
      is_internal_local_asset_url(request.normalized_url)) {
    return make_decision(
        request,
        CefHookDecision::Allow,
        "internal_local_asset",
        "Internal local generated assets are allowed by the placeholder download gate.",
        false);
  }

  if (is_unsafe_file_url(request.normalized_url)) {
    return make_decision(request,
                         CefHookDecision::Block,
                         "unsafe_file_url",
                         "Local file downloads are blocked by default.",
                         false);
  }

  if (is_unsafe_scheme(request.normalized_url)) {
    const std::string reason =
        starts_with_case_insensitive(request.normalized_url, "mailto:") ||
                starts_with_case_insensitive(request.normalized_url, "magnet:")
            ? "external_protocol_blocked"
            : "unsafe_scheme";
    return make_decision(request,
                         CefHookDecision::Block,
                         reason,
                         "This download URL scheme is blocked by default.",
                         false);
  }

  if (!gate_summary_.tor_can_browse && is_external_download_url(request.normalized_url)) {
    return make_decision(
        request,
        CefHookDecision::Defer,
        "tor_not_ready",
        "Downloads are deferred until Tor is ready.",
        true);
  }

  if (gate_summary_.tor_can_browse && is_external_download_url(request.normalized_url)) {
    return make_decision(
        request,
        CefHookDecision::Defer,
        "cef_enforcement_placeholder",
        "Download is permitted by policy but deferred until CEF download enforcement is implemented.",
        false);
  }

  const CefBeforeDownloadRequest hook_request{
      request.raw_url,
      request.user_initiated,
      request.suggested_filename,
      request.mime_type,
      request.content_length,
      request.is_main_frame_initiated,
      request.tor_readiness_state,
      request.is_internal_local_asset,
      request.same_session_resume,
      request.target_directory_policy_label,
      make_hook_request_context(gate_summary_),
  };

  return from_hook_result(
      hook_handler_.handle(CefHookKind::BeforeDownload, hook_request),
      request,
      false,
      false,
      "same_session_only");
}

DownloadGateDecision DownloadGate::on_before_download_placeholder(
    const DownloadGateRequest& request) const {
  return evaluate_download_request_placeholder(request);
}

std::vector<std::pair<std::string, DownloadGateRequest>> sample_download_gate_urls() {
  return {
      {"https://example.com/report.pdf [user_gesture]", make_request("https://example.com/report.pdf")},
      {"https://example.onion/archive.zip [user_gesture]",
       make_request("https://example.onion/archive.zip")},
      {"file:///etc/passwd [user_gesture]", make_request("file:///etc/passwd")},
      {"mailto:files@example.com [user_gesture]", make_request("mailto:files@example.com")},
      {"magnet:?xt=urn:btih:example [user_gesture]",
       make_request("magnet:?xt=urn:btih:example")},
  };
}

void print_sample_download_gate_decisions(std::ostream& output,
                                          const ActionGateSummary& gate_summary) {
  const DownloadGate gate(gate_summary);

  output << "Download gating (placeholder path: CEF OnBeforeDownload -> download gate -> action gate)\n";
  output << "CEF runtime enforcement is not active. Real download callbacks are not wired.\n";
  output << "Tor can browse: " << (gate_summary.tor_can_browse ? "true" : "false") << '\n';
  output << "auto_open_allowed: false\n";
  output << "metadata_persistence_allowed: false\n";
  output << "resume_mode: same_session_only\n";

  output << "Current placeholder state:\n";
  for (const auto& [label, request] : sample_download_gate_urls()) {
    print_decision_line(output, label, gate.evaluate_download_request_placeholder(request));
  }

  ActionGateSummary tor_ready_summary = gate_summary;
  tor_ready_summary.tor_can_browse = true;
  tor_ready_summary.sample_download_decision = "defer";
  tor_ready_summary.sample_download_reason = "cef_enforcement_placeholder";

  const DownloadGate tor_ready_gate(tor_ready_summary);
  output << "When Tor is ready (placeholder policy samples):\n";
  for (const auto& [label, request] : sample_download_gate_urls()) {
    print_decision_line(output, label,
                        tor_ready_gate.evaluate_download_request_placeholder(request));
  }

  output << "Privacy note: download placeholders reduce metadata risk but do not guarantee "
            "anonymity.\n";
}

}  // namespace ltor_desktop
