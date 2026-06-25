#include "ltor_desktop/tor_runtime_bridge.hpp"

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

TorRuntimeSummary parse_tor_runtime_json(const std::string& json) {
  TorRuntimeSummary summary = default_tor_runtime_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_bool(json, "runtime_enabled_by_env")) {
    summary.runtime_enabled_by_env = *value;
  }
  if (auto value = extract_json_bool(json, "tor_binary_configured")) {
    summary.tor_binary_configured = *value;
  }
  if (auto value = extract_json_string(json, "socks_host")) {
    summary.socks_host = *value;
  }
  if (auto value = extract_json_u16(json, "socks_port")) {
    summary.socks_port = *value;
  }
  if (auto value = extract_json_string(json, "launch_phase")) {
    summary.launch_phase = *value;
  }
  if (auto value = extract_json_string(json, "bootstrap_status")) {
    summary.bootstrap_status = *value;
  }
  if (auto value = extract_json_bool(json, "process_id_present")) {
    summary.process_id_present = *value;
  }
  if (auto value = extract_json_string(json, "user_safe_message")) {
    summary.user_safe_message = *value;
  }
  if (auto value = extract_json_string(json, "internal_reason_code")) {
    summary.internal_reason_code = *value;
  }
  if (auto value = extract_json_bool(json, "no_guaranteed_anonymity_claim")) {
    summary.no_guaranteed_anonymity_claim = *value;
  }
  if (auto value = extract_json_string(json, "bridge_mode")) {
    summary.bridge_mode = *value;
  }

  return summary;
}

}  // namespace

TorRuntimeSummary default_tor_runtime_summary() {
  return TorRuntimeSummary{
      false,
      false,
      "127.0.0.1",
      9050,
      "disabled",
      "not_started",
      false,
      "Tor runtime available placeholder — explicit opt-in is required before launch.",
      "runtime_disabled",
      true,
      "cpp_fallback_defaults",
      false,
  };
}

TorRuntimeBridgeLoadResult load_tor_runtime_summary(const std::string& json_path) {
  TorRuntimeBridgeLoadResult result{
      default_tor_runtime_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_tor_runtime_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "tor_runtime_summary.json";
  return result;
}

std::string tor_runtime_display_label(const TorRuntimeSummary& summary) {
  if (summary.launch_phase == "disabled") {
    return "Disabled";
  }
  if (summary.launch_phase == "available") {
    return "Available";
  }
  if (summary.launch_phase == "starting") {
    return "Starting";
  }
  if (summary.launch_phase == "ready_placeholder") {
    return "Ready placeholder";
  }

  return summary.launch_phase;
}

}  // namespace ltor_desktop
