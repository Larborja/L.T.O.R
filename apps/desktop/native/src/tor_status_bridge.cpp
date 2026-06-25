#include "ltor_desktop/tor_status_bridge.hpp"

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

std::optional<std::uint8_t> extract_json_u8(const std::string& json, const std::string& key) {
  const auto value = extract_json_u16(json, key);
  if (!value.has_value() || *value > 100) {
    return std::nullopt;
  }
  return static_cast<std::uint8_t>(*value);
}

TorStatusSummary parse_tor_status_json(const std::string& json) {
  TorStatusSummary summary = default_tor_status_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_bool(json, "tor_required")) {
    summary.tor_required = *value;
  }
  if (auto value = extract_json_string(json, "tor_status")) {
    summary.tor_status = *value;
  }
  if (auto value = extract_json_u8(json, "bootstrap_percent")) {
    summary.bootstrap_percent = *value;
  }
  if (auto value = extract_json_string(json, "bootstrap_phase")) {
    summary.bootstrap_phase = *value;
  }
  if (auto value = extract_json_string(json, "socks_host")) {
    summary.socks_host = *value;
  }
  if (auto value = extract_json_u16(json, "socks_port")) {
    summary.socks_port = *value;
  }
  if (auto value = extract_json_string(json, "error_message")) {
    summary.error_message = *value;
  }
  if (auto value = extract_json_string(json, "user_safe_message")) {
    summary.user_safe_message = *value;
  }
  if (auto value = extract_json_bool(json, "can_browse")) {
    summary.can_browse = *value;
  }
  if (auto value = extract_json_string(json, "bridge_mode")) {
    summary.bridge_mode = *value;
  }

  return summary;
}

}  // namespace

TorStatusSummary default_tor_status_summary() {
  return TorStatusSummary{
      true,
      "not_configured",
      0,
      "idle",
      "127.0.0.1",
      9050,
      "",
      "Tor is not configured yet. Browsing remains locked until Tor is ready.",
      false,
      "cpp_fallback_defaults",
      false,
  };
}

TorStatusBridgeLoadResult load_tor_status_summary(const std::string& json_path) {
  TorStatusBridgeLoadResult result{
      default_tor_status_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_tor_status_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "tor_status.json";
  return result;
}

std::string tor_status_display_label(const TorStatusSummary& summary) {
  if (summary.tor_status == "not_configured") {
    return "Not configured";
  }
  if (summary.tor_status == "stopped") {
    return "Stopped";
  }
  if (summary.tor_status == "starting") {
    return "Starting";
  }
  if (summary.tor_status == "bootstrapping") {
    return "Bootstrapping";
  }
  if (summary.tor_status == "ready") {
    return "Ready";
  }
  if (summary.tor_status == "failed") {
    return "Failed";
  }
  if (summary.tor_status == "stopping") {
    return "Stopping";
  }

  return summary.tor_status;
}

}  // namespace ltor_desktop
