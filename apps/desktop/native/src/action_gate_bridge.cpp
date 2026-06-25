#include "ltor_desktop/action_gate_bridge.hpp"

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

ActionGateSummary parse_action_gate_json(const std::string& json) {
  ActionGateSummary summary = default_action_gate_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_string(json, "enforcement_state")) {
    summary.enforcement_state = *value;
  }
  if (auto value = extract_json_bool(json, "policy_loaded")) {
    summary.policy_loaded = *value;
  }
  if (auto value = extract_json_bool(json, "policy_failed")) {
    summary.policy_failed = *value;
  }
  if (auto value = extract_json_string(json, "tor_status")) {
    summary.tor_status = *value;
  }
  if (auto value = extract_json_bool(json, "tor_can_browse")) {
    summary.tor_can_browse = *value;
  }
  if (auto value = extract_json_bool(json, "session_wipe_in_progress")) {
    summary.session_wipe_in_progress = *value;
  }
  if (auto value = extract_json_string(json, "sample_navigation_https_decision")) {
    summary.sample_navigation_https_decision = *value;
  }
  if (auto value = extract_json_string(json, "sample_navigation_https_reason")) {
    summary.sample_navigation_https_reason = *value;
  }
  if (auto value = extract_json_string(json, "sample_navigation_file_decision")) {
    summary.sample_navigation_file_decision = *value;
  }
  if (auto value = extract_json_string(json, "sample_navigation_file_reason")) {
    summary.sample_navigation_file_reason = *value;
  }
  if (auto value = extract_json_string(json, "sample_download_decision")) {
    summary.sample_download_decision = *value;
  }
  if (auto value = extract_json_string(json, "sample_download_reason")) {
    summary.sample_download_reason = *value;
  }
  if (auto value = extract_json_string(json, "sample_new_identity_decision")) {
    summary.sample_new_identity_decision = *value;
  }
  if (auto value = extract_json_string(json, "sample_shutdown_decision")) {
    summary.sample_shutdown_decision = *value;
  }
  if (auto value = extract_json_string(json, "sample_policy_reload_decision")) {
    summary.sample_policy_reload_decision = *value;
  }
  if (auto value = extract_json_bool(json, "placeholder_only")) {
    summary.placeholder_only = *value;
  }
  if (auto value = extract_json_string(json, "bridge_mode")) {
    summary.bridge_mode = *value;
  }

  return summary;
}

}  // namespace

ActionGateSummary default_action_gate_summary() {
  return ActionGateSummary{
      "starting",
      false,
      false,
      "not_configured",
      false,
      false,
      "defer",
      "startup_not_complete",
      "defer",
      "startup_not_complete",
      "defer",
      "startup_not_complete",
      "defer",
      "allow",
      "defer",
      true,
      "cpp_fallback_defaults",
      false,
  };
}

ActionGateBridgeLoadResult load_action_gate_summary(const std::string& json_path) {
  ActionGateBridgeLoadResult result{
      default_action_gate_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_action_gate_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "action_gate_summary.json";
  return result;
}

}  // namespace ltor_desktop
