#include "ltor_desktop/navigation_gate.hpp"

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

NavigationGateRequest make_request(const std::string& url, NavigationRequestSource source) {
  return NavigationGateRequest{
      url,
      NavigationGate::normalize_url(url),
      source,
      true,
  };
}

void print_decision_line(std::ostream& output,
                         const std::string& url,
                         NavigationRequestSource source,
                         const NavigationGateDecision& decision) {
  output << "  " << url << " [" << navigation_request_source_label(source) << "]: "
         << cef_hook_decision_label(decision.decision) << " (" << decision.reason_code
         << ") — " << decision.user_safe_message << '\n';
}

bool is_external_app_scheme(const std::string& url) {
  return starts_with_case_insensitive(url, "mailto:") ||
         starts_with_case_insensitive(url, "magnet:") ||
         starts_with_case_insensitive(url, "javascript:") ||
         starts_with_case_insensitive(url, "data:");
}

bool is_unsafe_file_url(const std::string& normalized_url) {
  return starts_with_case_insensitive(normalized_url, "file://") &&
         !NavigationGate::is_ltor_local_start_page_url(normalized_url);
}

}  // namespace

const char* navigation_request_source_label(NavigationRequestSource source) {
  switch (source) {
    case NavigationRequestSource::AddressBar:
      return "address_bar";
    case NavigationRequestSource::StartupPage:
      return "startup_page";
    case NavigationRequestSource::LinkClick:
      return "link_click";
    case NavigationRequestSource::Redirect:
      return "redirect";
    case NavigationRequestSource::Popup:
      return "popup";
  }

  return "unknown";
}

NavigationGate::NavigationGate(ActionGateSummary gate_summary)
    : gate_summary_(std::move(gate_summary)), hook_handler_(gate_summary_) {}

const ActionGateSummary& NavigationGate::gate_summary() const {
  return gate_summary_;
}

std::string NavigationGate::normalize_url(const std::string& url) {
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

bool NavigationGate::is_internal_browser_url(const std::string& normalized_url) {
  return starts_with_case_insensitive(normalized_url, "about:blank") ||
         starts_with_case_insensitive(normalized_url, "about:srcdoc");
}

bool NavigationGate::is_ltor_local_start_page_url(const std::string& normalized_url) {
  const std::string lower = [&normalized_url]() {
    std::string copy = normalized_url;
    std::transform(copy.begin(), copy.end(), copy.begin(), [](unsigned char ch) {
      return static_cast<char>(std::tolower(ch));
    });
    return copy;
  }();

  // lethe://home with optional trailing slash / query / fragment only.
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

bool NavigationGate::is_local_ui_dev_server_url(const std::string& normalized_url) {
  const std::string lower = [&normalized_url]() {
    std::string copy = normalized_url;
    std::transform(copy.begin(), copy.end(), copy.begin(), [](unsigned char ch) {
      return static_cast<char>(std::tolower(ch));
    });
    return copy;
  }();

  if (lower.find("example.com") != std::string::npos) {
    return false;
  }

  return starts_with_case_insensitive(lower, "http://127.0.0.1") ||
         starts_with_case_insensitive(lower, "http://localhost") ||
         starts_with_case_insensitive(lower, "http://[::1]");
}

NavigationGateDecision NavigationGate::from_hook_result(
    const CefHookDecisionResult& hook_result,
    const NavigationGateRequest& request) const {
  NavigationGateDecision decision{
      hook_result.decision,
      hook_result.internal_reason,
      hook_result.user_safe_message,
      request.normalized_url,
      request.source,
      hook_result.tor_readiness_required,
      hook_result.session_wipe_blocks_action,
      hook_result.requires_user_confirmation,
      hook_result.placeholder_only,
  };

  if (!wording_is_safe(decision.user_safe_message)) {
    decision.user_safe_message = "This navigation is gated by Lethe Browser policy placeholders.";
  }

  return decision;
}

NavigationGateDecision NavigationGate::evaluate_navigation_request_placeholder(
    const NavigationGateRequest& request) const {
  if (gate_summary_.session_wipe_in_progress) {
    return NavigationGateDecision{
        CefHookDecision::Block,
        "session_wipe_in_progress",
        "Navigation is blocked while New Identity wipe planning is in progress.",
        request.normalized_url,
        request.source,
        false,
        true,
        false,
        true,
    };
  }

  if (is_internal_browser_url(request.normalized_url)) {
    return NavigationGateDecision{
        CefHookDecision::Allow,
        "internal_start_page",
        "Internal browser pages are allowed by the placeholder navigation gate.",
        request.normalized_url,
        request.source,
        false,
        false,
        false,
        true,
    };
  }

  if (is_ltor_local_start_page_url(request.normalized_url) || request.is_local_start_page) {
    return NavigationGateDecision{
        CefHookDecision::Allow,
        "local_start_page",
        "Local Tor-gated start page is allowed by the placeholder navigation gate.",
        request.normalized_url,
        request.source,
        false,
        false,
        false,
        true,
    };
  }

  if (is_local_ui_dev_server_url(request.normalized_url)) {
    if (request.local_dev_mode_enabled) {
      return NavigationGateDecision{
          CefHookDecision::Allow,
          "local_ui_dev_server",
          "Explicit local UI dev-server start page is allowed in developer mode only.",
          request.normalized_url,
          request.source,
          false,
          false,
          false,
          true,
      };
    }

    return NavigationGateDecision{
        CefHookDecision::Defer,
        "tor_not_ready",
        "Local UI dev-server navigation requires explicit developer mode and Tor readiness.",
        request.normalized_url,
        request.source,
        true,
        false,
        false,
        true,
    };
  }

  if (is_unsafe_file_url(request.normalized_url)) {
    return NavigationGateDecision{
        CefHookDecision::Block,
        "unsafe_file_url",
        "Local file URLs are blocked by default.",
        request.normalized_url,
        request.source,
        false,
        false,
        false,
        true,
    };
  }

  if (is_external_app_scheme(request.normalized_url)) {
    return NavigationGateDecision{
        CefHookDecision::Block,
        "unsafe_scheme",
        "This URL scheme is blocked by default.",
        request.normalized_url,
        request.source,
        false,
        false,
        false,
        true,
    };
  }

  if (!gate_summary_.tor_can_browse) {
    return NavigationGateDecision{
        CefHookDecision::Defer,
        "tor_not_ready",
        "Tor is not ready. Navigation remains locked until Tor bootstrap completes.",
        request.normalized_url,
        request.source,
        true,
        false,
        false,
        true,
    };
  }

  if (!gate_summary_.policy_loaded || gate_summary_.policy_failed) {
    return NavigationGateDecision{
        CefHookDecision::Defer,
        gate_summary_.policy_failed ? "enforcement_failed" : "startup_not_complete",
        "Navigation is deferred until policy enforcement is ready.",
        request.normalized_url,
        request.source,
        false,
        false,
        false,
        true,
    };
  }

  const CefBeforeNavigationRequest hook_request{
      request.raw_url,
      request.user_initiated,
      make_hook_request_context(gate_summary_),
  };

  return from_hook_result(
      hook_handler_.handle(CefHookKind::BeforeNavigation, hook_request), request);
}

NavigationGateDecision NavigationGate::handle_address_bar_navigation_placeholder(
    const std::string& url) const {
  return evaluate_navigation_request_placeholder(
      make_request(url, NavigationRequestSource::AddressBar));
}

NavigationGateDecision NavigationGate::handle_start_page_navigation_placeholder(
    const std::string& url) const {
  return evaluate_navigation_request_placeholder(
      make_request(url, NavigationRequestSource::StartupPage));
}

NavigationGateDecision NavigationGate::on_before_browse_navigation_placeholder(
    const NavigationGateRequest& request) const {
  return evaluate_navigation_request_placeholder(request);
}

std::vector<std::pair<std::string, NavigationRequestSource>> sample_navigation_gate_urls() {
  return {
      {"https://example.com", NavigationRequestSource::AddressBar},
      {"https://example.onion", NavigationRequestSource::LinkClick},
      {"file:///etc/passwd", NavigationRequestSource::AddressBar},
      {"mailto:test@example.com", NavigationRequestSource::LinkClick},
      {"magnet:?xt=urn:btih:example", NavigationRequestSource::LinkClick},
      {"about:blank", NavigationRequestSource::StartupPage},
  };
}

void print_sample_navigation_gate_decisions(std::ostream& output,
                                            const ActionGateSummary& gate_summary) {
  const NavigationGate gate(gate_summary);

  output << "Navigation gating (placeholder path: CEF OnBeforeBrowse -> navigation gate -> action gate)\n";
  output << "CEF runtime enforcement is not active. Real OnBeforeBrowse callbacks are not wired.\n";
  output << "Tor can browse: " << (gate_summary.tor_can_browse ? "true" : "false") << '\n';

  output << "Current placeholder state:\n";
  for (const auto& [url, source] : sample_navigation_gate_urls()) {
    print_decision_line(output, url, source,
                        gate.evaluate_navigation_request_placeholder(make_request(url, source)));
  }

  ActionGateSummary tor_ready_summary = gate_summary;
  tor_ready_summary.tor_can_browse = true;
  tor_ready_summary.sample_navigation_https_decision = "defer";
  tor_ready_summary.sample_navigation_https_reason = "cef_enforcement_placeholder";
  tor_ready_summary.sample_navigation_file_decision = "block";
  tor_ready_summary.sample_navigation_file_reason = "file_url_blocked";

  const NavigationGate tor_ready_gate(tor_ready_summary);
  output << "When Tor is ready (placeholder policy samples):\n";
  for (const auto& [url, source] : sample_navigation_gate_urls()) {
    print_decision_line(output, url, source,
                        tor_ready_gate.evaluate_navigation_request_placeholder(
                            make_request(url, source)));
  }

  output << "Privacy note: navigation placeholders reduce common risks but do not guarantee "
            "anonymity.\n";
}

bool navigation_gate_decision_permits_placeholder_navigation(
    const NavigationGateDecision& decision) {
  return decision.decision == CefHookDecision::Allow;
}

}  // namespace ltor_desktop
