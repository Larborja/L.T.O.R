#include "ltor_desktop/start_page_bridge.hpp"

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

std::optional<std::string> extract_nested_json_string(const std::string& json,
                                                      const std::string& object_key,
                                                      const std::string& field_key) {
  const std::string object_marker = "\"" + object_key + "\"";
  const auto object_pos = json.find(object_marker);
  if (object_pos == std::string::npos) {
    return std::nullopt;
  }

  const auto brace_start = json.find('{', object_pos + object_marker.size());
  if (brace_start == std::string::npos) {
    return std::nullopt;
  }

  std::size_t depth = 0;
  std::size_t brace_end = std::string::npos;
  for (std::size_t index = brace_start; index < json.size(); ++index) {
    if (json[index] == '{') {
      ++depth;
    } else if (json[index] == '}') {
      --depth;
      if (depth == 0) {
        brace_end = index;
        break;
      }
    }
  }

  if (brace_end == std::string::npos) {
    return std::nullopt;
  }

  const std::string nested = json.substr(brace_start, brace_end - brace_start + 1);
  return extract_json_string(nested, field_key);
}

StartPageSummary parse_start_page_json(const std::string& json) {
  StartPageSummary summary = default_start_page_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_string(json, "page_state")) {
    summary.page_state = *value;
  }
  if (auto value = extract_json_bool(json, "browsing_locked")) {
    summary.browsing_locked = *value;
  }
  if (auto value = extract_nested_json_string(json, "tor_status", "tor_status")) {
    summary.tor_status = *value;
  }
  if (auto value = extract_nested_json_string(json, "tor_runtime", "internal_reason_code")) {
    summary.tor_runtime_reason = *value;
  }
  if (auto value = extract_nested_json_string(json, "enforcement_state", "enforcement_state")) {
    summary.enforcement_state = *value;
  }
  if (auto value = extract_nested_json_string(json, "navigation_sample", "decision")) {
    summary.navigation_decision = *value;
  }
  if (auto value = extract_nested_json_string(json, "navigation_sample", "internal_reason")) {
    summary.navigation_reason = *value;
  }
  if (auto value = extract_json_string(json, "security_level")) {
    summary.security_level = *value;
  }
  if (auto value = extract_json_string(json, "new_identity_state")) {
    summary.new_identity_state = *value;
  }
  if (auto value = extract_json_string(json, "user_facing_title")) {
    summary.user_facing_title = *value;
  }
  if (auto value = extract_json_string(json, "user_facing_message")) {
    summary.user_facing_message = *value;
  }
  if (auto value = extract_json_string(json, "primary_action_label")) {
    summary.primary_action_label = *value;
  }
  if (auto value = extract_json_string(json, "secondary_action_label")) {
    summary.secondary_action_label = *value;
  }
  if (auto value = extract_json_string(json, "warning_disclaimer")) {
    summary.warning_disclaimer = *value;
  }

  const auto navigation_marker = json.find("\"navigation_sample\"");
  if (navigation_marker != std::string::npos) {
    const std::string tail = json.substr(navigation_marker);
    if (auto value = extract_json_string(tail, "internal_reason_code")) {
      summary.internal_reason_code = *value;
    }
  } else if (auto value = extract_json_string(json, "internal_reason_code")) {
    summary.internal_reason_code = *value;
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

StartPageSummary default_start_page_summary() {
  return StartPageSummary{
      "locked_waiting_for_tor",
      true,
      "stopped",
      "runtime_disabled",
      "waiting_for_tor",
      "defer",
      "tor_not_ready",
      "standard",
      "idle",
      "Browsing locked — Tor-first routing pending",
      "L.T.O.R reduces traceability by routing through Tor, but Tor is not ready in this "
      "placeholder build. Browsing stays locked until bootstrap completes in a future runtime "
      "integration.",
      "Wait for Tor",
      "Plan New Identity",
      "L.T.O.R reduces common privacy and tracking risks but does not guarantee anonymity "
      "against all adversaries.",
      "start_page_locked_waiting_for_tor",
      true,
      "cpp_fallback_defaults",
      false,
  };
}

StartPageBridgeLoadResult load_start_page_summary(const std::string& json_path) {
  StartPageBridgeLoadResult result{
      default_start_page_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_start_page_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "start_page_summary.json";
  return result;
}

std::string start_page_display_label(const StartPageSummary& summary) {
  if (summary.page_state == "locked_waiting_for_tor") {
    return "Locked waiting for Tor";
  }
  if (summary.page_state == "ready_placeholder") {
    return "Ready placeholder";
  }
  if (summary.page_state == "failed") {
    return "Failed";
  }
  if (summary.page_state == "wiping_session") {
    return "Wiping session";
  }
  if (summary.page_state == "shutdown") {
    return "Shutdown";
  }

  return summary.page_state;
}

}  // namespace ltor_desktop
