#include "ltor_desktop/enforcement_state_bridge.hpp"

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

EnforcementStateSummary parse_enforcement_state_json(const std::string& json) {
  EnforcementStateSummary summary = default_enforcement_state_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_string(json, "enforcement_state")) {
    summary.enforcement_state = *value;
  }
  if (auto value = extract_json_bool(json, "policy_loaded")) {
    summary.policy_loaded = *value;
  }
  if (auto value = extract_json_bool(json, "tor_required")) {
    summary.tor_required = *value;
  }
  if (auto value = extract_json_string(json, "tor_status")) {
    summary.tor_status = *value;
  }
  if (auto value = extract_json_bool(json, "can_browse")) {
    summary.can_browse = *value;
  }
  if (auto value = extract_json_bool(json, "can_navigate")) {
    summary.can_navigate = *value;
  }
  if (auto value = extract_json_bool(json, "can_download")) {
    summary.can_download = *value;
  }
  if (auto value = extract_json_bool(json, "new_identity_allowed")) {
    summary.new_identity_allowed = *value;
  }
  if (auto value = extract_json_bool(json, "shutdown_allowed")) {
    summary.shutdown_allowed = *value;
  }
  if (auto value = extract_json_bool(json, "policy_reload_allowed")) {
    summary.policy_reload_allowed = *value;
  }
  if (auto value = extract_json_string(json, "new_identity_state")) {
    summary.new_identity_state = *value;
  }
  if (auto value = extract_json_string(json, "failure_message")) {
    summary.failure_message = *value;
  }
  if (auto value = extract_json_string(json, "user_safe_message")) {
    summary.user_safe_message = *value;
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

EnforcementStateSummary default_enforcement_state_summary() {
  return EnforcementStateSummary{
      "starting",
      false,
      true,
      "not_configured",
      false,
      false,
      false,
      false,
      true,
      false,
      "idle",
      "",
      "Native enforcement is not ready yet. Browsing remains locked.",
      true,
      "cpp_fallback_defaults",
      false,
  };
}

EnforcementStateBridgeLoadResult load_enforcement_state_summary(const std::string& json_path) {
  EnforcementStateBridgeLoadResult result{
      default_enforcement_state_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_enforcement_state_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "enforcement_state.json";
  return result;
}

std::string enforcement_state_display_label(const EnforcementStateSummary& summary) {
  if (summary.enforcement_state == "starting") {
    return "Starting";
  }
  if (summary.enforcement_state == "loading_policy") {
    return "Loading policy";
  }
  if (summary.enforcement_state == "waiting_for_tor") {
    return "Waiting for Tor";
  }
  if (summary.enforcement_state == "ready") {
    return "Ready";
  }
  if (summary.enforcement_state == "wiping_session") {
    return "Wiping session";
  }
  if (summary.enforcement_state == "shutting_down") {
    return "Shutting down";
  }
  if (summary.enforcement_state == "failed") {
    return "Failed";
  }

  return summary.enforcement_state;
}

}  // namespace ltor_desktop
