#include "ltor_desktop/navigation_bridge.hpp"

#include <algorithm>
#include <cctype>

namespace ltor_desktop {

namespace {

std::string to_lower(std::string value) {
  std::transform(value.begin(), value.end(), value.begin(), [](unsigned char character) {
    return static_cast<char>(std::tolower(character));
  });
  return value;
}

std::string trim(const std::string& value) {
  std::size_t start = 0;
  while (start < value.size() && std::isspace(static_cast<unsigned char>(value[start])) != 0) {
    ++start;
  }

  std::size_t end = value.size();
  while (end > start && std::isspace(static_cast<unsigned char>(value[end - 1])) != 0) {
    --end;
  }

  return value.substr(start, end - start);
}

std::string extract_scheme(const std::string& url) {
  const auto scheme_end = url.find("://");
  if (scheme_end == std::string::npos) {
    if (url.rfind("about:", 0) == 0) {
      return "about";
    }
    if (url.rfind("ltor:", 0) == 0) {
      return "ltor";
    }
    return "https";
  }

  return to_lower(url.substr(0, scheme_end));
}

bool ends_with_onion(const std::string& url) {
  const std::string lower = to_lower(url);
  return lower.find(".onion") != std::string::npos;
}

bool is_external_scheme(const std::string& scheme) {
  return scheme == "mailto" || scheme == "tel" || scheme == "sms" || scheme == "smsto" ||
         scheme == "geo" || scheme == "intent";
}

bool is_extension_scheme(const std::string& scheme) {
  return scheme == "chrome-extension" || scheme == "moz-extension" ||
         scheme == "extension" || scheme == "ms-browser-extension";
}

bool is_internal_browser_url(const std::string& url) {
  const std::string lower = to_lower(url);
  return lower == "about:blank" || lower == "about:newtab" || lower.rfind("ltor:", 0) == 0;
}

bool is_telemetry_like_url(const std::string& url) {
  const std::string lower = to_lower(url);
  return lower.find("telemetry") != std::string::npos ||
         lower.find("metrics") != std::string::npos ||
         lower.find("crashreport") != std::string::npos ||
         lower.find("safebrowsing") != std::string::npos ||
         lower.find("/debug/") != std::string::npos;
}

NavigationDecisionSummary blocked(const std::string& url,
                                  const std::string& scheme,
                                  const std::string& reason,
                                  const std::string& message,
                                  bool can_retry) {
  return NavigationDecisionSummary{
      url,
      scheme,
      "block",
      reason,
      message,
      can_retry,
      false,
      "cpp_navigation_placeholder",
  };
}

}  // namespace

NavigationDecisionSummary evaluate_navigation_policy(const std::string& url,
                                                     const NavigationEvaluationInput& input) {
  const std::string trimmed = trim(url);
  if (trimmed.empty()) {
    return blocked(trimmed, "", "empty_url", "Navigation blocked because the address is empty.",
                   false);
  }

  if (input.new_identity_wipe_in_progress) {
    return blocked(trimmed, "", "new_identity_wipe_in_progress",
                   "Navigation is blocked while New Identity wipe is in progress.", false);
  }

  if (!input.tor_can_browse) {
    return blocked(trimmed, "", "tor_not_ready", "Browsing is locked until Tor is ready.", true);
  }

  const std::string scheme = extract_scheme(trimmed);

  if (is_extension_scheme(scheme)) {
    return blocked(trimmed, scheme, "extension_url_blocked",
                   "Extension URLs are blocked because browser extensions are disabled.", false);
  }

  if (scheme == "file") {
    return blocked(trimmed, scheme, "file_url_blocked", "Local file URLs are blocked by default.",
                   false);
  }

  if (is_external_scheme(scheme)) {
    return blocked(trimmed, scheme, "external_app_launch",
                   "External app links are blocked by default.", false);
  }

  if (is_telemetry_like_url(trimmed)) {
    return blocked(trimmed, scheme, "telemetry_endpoint_blocked",
                   "Telemetry, update, and debug endpoints are blocked by default.", false);
  }

  if (is_internal_browser_url(trimmed)) {
    return NavigationDecisionSummary{
        trimmed,
        scheme,
        "allow",
        "",
        "Internal browser page navigation is allowed.",
        false,
        false,
        "cpp_navigation_placeholder",
    };
  }

  if (scheme == "http") {
    return NavigationDecisionSummary{
        trimmed,
        scheme,
        "warn_then_allow",
        "",
        "HTTP connections may reduce transport security. Future policy may restrict them further.",
        false,
        false,
        "cpp_navigation_placeholder",
    };
  }

  if (scheme == "https" || ends_with_onion(trimmed)) {
    return NavigationDecisionSummary{
        trimmed,
        scheme,
        "defer",
        "cef_enforcement_placeholder",
        "Navigation is permitted by policy but deferred until CEF enforcement is implemented.",
        false,
        false,
        "cpp_navigation_placeholder",
    };
  }

  return blocked(trimmed, scheme, "unsupported_scheme",
                "This URL scheme is not supported for navigation.", false);
}

bool navigation_is_permitted(const NavigationDecisionSummary& decision) {
  return decision.decision == "allow" || decision.decision == "warn_then_allow";
}

}  // namespace ltor_desktop
