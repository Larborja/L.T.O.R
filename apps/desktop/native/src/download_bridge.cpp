#include "ltor_desktop/download_bridge.hpp"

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
    return "https";
  }
  return to_lower(url.substr(0, scheme_end));
}

bool ends_with_onion(const std::string& url) {
  return to_lower(url).find(".onion") != std::string::npos;
}

bool is_external_scheme(const std::string& scheme) {
  return scheme == "mailto" || scheme == "tel" || scheme == "sms" || scheme == "magnet";
}

bool is_executable_extension(const std::string& url) {
  const std::string lower = to_lower(url);
  return lower.rfind(".exe") != std::string::npos || lower.rfind(".msi") != std::string::npos ||
         lower.rfind(".dmg") != std::string::npos || lower.rfind(".apk") != std::string::npos;
}

DownloadDecisionSummary base_decision(const std::string& url) {
  return DownloadDecisionSummary{
      url,
      "block",
      "unknown",
      "same_session_only",
      false,
      "",
      false,
      true,
      "cpp_download_placeholder",
  };
}

}  // namespace

bool is_likely_download_url(const std::string& url) {
  const std::string lower = to_lower(url);
  return lower.rfind(".zip") != std::string::npos || lower.rfind(".pdf") != std::string::npos ||
         lower.rfind(".exe") != std::string::npos || lower.rfind(".tar") != std::string::npos ||
         lower.rfind(".dmg") != std::string::npos || lower.rfind(".apk") != std::string::npos;
}

DownloadDecisionSummary evaluate_download_policy(const std::string& url,
                                                 const DownloadEvaluationInput& input) {
  auto decision = base_decision(url);
  const std::string trimmed = trim(url);

  if (trimmed.empty()) {
    decision.decision = "block";
    decision.user_safe_message = "Download blocked because the URL is empty.";
    return decision;
  }

  if (input.new_identity_wipe_in_progress) {
    decision.decision = "block";
    decision.user_safe_message =
        "Downloads are blocked while New Identity wipe is in progress.";
    return decision;
  }

  if (!input.tor_can_browse) {
    decision.decision = "defer_until_tor_ready";
    decision.user_safe_message = "Downloads are deferred until Tor is ready.";
    return decision;
  }

  const std::string scheme = extract_scheme(trimmed);

  if (is_external_scheme(scheme)) {
    decision.decision = "block";
    decision.requires_user_confirmation = true;
    decision.user_safe_message = "External app download schemes are blocked by default.";
    return decision;
  }

  if (scheme == "file") {
    decision.decision = "block";
    decision.user_safe_message = "Local file downloads are blocked by default.";
    return decision;
  }

  if (is_executable_extension(trimmed)) {
    decision.decision = "require_user_confirmation";
    decision.risk_level = "high";
    decision.requires_user_confirmation = true;
    decision.user_safe_message =
        "This download type may be dangerous. Future policy may require explicit user confirmation.";
    return decision;
  }

  if (scheme == "http") {
    decision.decision = "warn_then_allow";
    decision.risk_level = "medium";
    decision.user_safe_message =
        "HTTP downloads may reduce transport security. Future policy may restrict them further.";
    return decision;
  }

  if (scheme == "https" || ends_with_onion(trimmed)) {
    decision.decision = "allow";
    decision.risk_level = ends_with_onion(trimmed) ? "medium" : "low";
    decision.user_safe_message = ends_with_onion(trimmed)
                                     ? "Onion service downloads are allowed when Tor is ready."
                                     : "HTTPS downloads are allowed when Tor is ready.";
    return decision;
  }

  decision.user_safe_message = "This download request is not allowed by the current policy.";
  return decision;
}

bool download_is_permitted(const DownloadDecisionSummary& decision) {
  return decision.decision == "allow" || decision.decision == "warn_then_allow";
}

}  // namespace ltor_desktop
