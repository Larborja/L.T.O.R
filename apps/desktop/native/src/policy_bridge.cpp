#include "ltor_desktop/policy_bridge.hpp"

#include <cctype>
#include <fstream>
#include <optional>
#include <sstream>

namespace ltor_desktop {

namespace {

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

std::optional<std::string> read_file(const std::string& path) {
  std::ifstream input(path);
  if (!input.is_open()) {
    return std::nullopt;
  }

  std::ostringstream buffer;
  buffer << input.rdbuf();
  return buffer.str();
}

std::optional<std::string> extract_json_string(const std::string& json,
                                               const std::string& key) {
  const std::string marker = "\"" + key + "\"";
  const auto key_pos = json.find(marker);
  if (key_pos == std::string::npos) {
    return std::nullopt;
  }

  const auto colon_pos = json.find(':', key_pos + marker.size());
  if (colon_pos == std::string::npos) {
    return std::nullopt;
  }

  const auto quote_start = json.find('"', colon_pos + 1);
  if (quote_start == std::string::npos) {
    return std::nullopt;
  }

  const auto quote_end = json.find('"', quote_start + 1);
  if (quote_end == std::string::npos) {
    return std::nullopt;
  }

  return json.substr(quote_start + 1, quote_end - quote_start - 1);
}

std::optional<bool> extract_json_bool(const std::string& json, const std::string& key) {
  const std::string marker = "\"" + key + "\"";
  const auto key_pos = json.find(marker);
  if (key_pos == std::string::npos) {
    return std::nullopt;
  }

  const auto colon_pos = json.find(':', key_pos + marker.size());
  if (colon_pos == std::string::npos) {
    return std::nullopt;
  }

  const std::string tail = trim(json.substr(colon_pos + 1));
  if (tail.rfind("true", 0) == 0) {
    return true;
  }
  if (tail.rfind("false", 0) == 0) {
    return false;
  }

  return std::nullopt;
}

std::optional<std::uint16_t> extract_json_u16(const std::string& json,
                                              const std::string& key) {
  const std::string marker = "\"" + key + "\"";
  const auto key_pos = json.find(marker);
  if (key_pos == std::string::npos) {
    return std::nullopt;
  }

  const auto colon_pos = json.find(':', key_pos + marker.size());
  if (colon_pos == std::string::npos) {
    return std::nullopt;
  }

  const std::string digits = trim(json.substr(colon_pos + 1));
  try {
    const int value = std::stoi(digits);
    if (value < 0 || value > 65535) {
      return std::nullopt;
    }
    return static_cast<std::uint16_t>(value);
  } catch (...) {
    return std::nullopt;
  }
}

PolicySummary parse_policy_summary_json(const std::string& json) {
  PolicySummary summary = default_policy_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_string(json, "app_name")) {
    summary.app_name = *value;
  }
  if (auto value = extract_json_string(json, "security_level")) {
    summary.security_level = *value;
  }
  if (auto value = extract_json_bool(json, "tor_required")) {
    summary.tor_required = *value;
  }
  if (auto value = extract_json_bool(json, "clearnet_fallback_allowed")) {
    summary.clearnet_fallback_allowed = *value;
  }
  if (auto value = extract_json_bool(json, "wipe_on_close")) {
    summary.wipe_on_close = *value;
  }
  if (auto value = extract_json_bool(json, "telemetry_enabled")) {
    summary.telemetry_enabled = *value;
  }
  if (auto value = extract_json_bool(json, "extensions_enabled")) {
    summary.extensions_enabled = *value;
  }
  if (auto value = extract_json_bool(json, "webrtc_enabled")) {
    summary.webrtc_enabled = *value;
  }
  if (auto value = extract_json_bool(json, "tracker_blocking_enabled")) {
    summary.tracker_blocking_enabled = *value;
  }
  if (auto value = extract_json_bool(json, "site_isolation_enabled")) {
    summary.site_isolation_enabled = *value;
  }
  if (auto value = extract_json_string(json, "fingerprint_protection_level")) {
    summary.fingerprint_protection_level = *value;
  }
  if (auto value = extract_json_string(json, "tor_socks_host")) {
    summary.tor_socks_host = *value;
  }
  if (auto value = extract_json_u16(json, "tor_socks_port")) {
    summary.tor_socks_port = *value;
  }
  if (auto value = extract_json_string(json, "privacy_disclaimer")) {
    summary.privacy_disclaimer = *value;
  }
  if (auto value = extract_json_string(json, "bridge_mode")) {
    summary.bridge_mode = *value;
  }

  return summary;
}

}  // namespace

PolicySummary default_policy_summary() {
  return PolicySummary{
      "L.T.O.R",
      "standard",
      true,
      false,
      true,
      false,
      false,
      false,
      true,
      true,
      "standard",
      "127.0.0.1",
      9050,
      "L.T.O.R reduces common privacy and tracking risks but does not guarantee anonymity against all adversaries.",
      "cpp_fallback_defaults",
      false,
  };
}

PolicyBridgeLoadResult load_policy_summary(const std::string& json_path) {
  PolicyBridgeLoadResult result{
      default_policy_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_policy_summary_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "policy_summary.json";
  return result;
}

bool is_safe_policy_summary(const PolicySummary& summary) {
  return summary.tor_required && !summary.clearnet_fallback_allowed && summary.wipe_on_close &&
         !summary.webrtc_enabled && !summary.telemetry_enabled && !summary.extensions_enabled &&
         summary.tracker_blocking_enabled && summary.site_isolation_enabled &&
         summary.security_level == "standard";
}

}  // namespace ltor_desktop
