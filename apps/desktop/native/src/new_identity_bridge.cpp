#include "ltor_desktop/new_identity_bridge.hpp"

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

std::vector<std::string> extract_json_string_array(const std::string& json,
                                                   const std::string& key) {
  std::vector<std::string> values;
  const std::string marker = "\"" + key + "\"";
  const auto key_pos = json.find(marker);
  if (key_pos == std::string::npos) {
    return values;
  }

  const auto array_start = json.find('[', key_pos + marker.size());
  if (array_start == std::string::npos) {
    return values;
  }

  const auto array_end = json.find(']', array_start + 1);
  if (array_end == std::string::npos) {
    return values;
  }

  std::size_t cursor = array_start + 1;
  while (cursor < array_end) {
    const auto quote_start = json.find('"', cursor);
    if (quote_start == std::string::npos || quote_start >= array_end) {
      break;
    }

    const auto quote_end = json.find('"', quote_start + 1);
    if (quote_end == std::string::npos || quote_end > array_end) {
      break;
    }

    values.push_back(json.substr(quote_start + 1, quote_end - quote_start - 1));
    cursor = quote_end + 1;
  }

  return values;
}

NewIdentitySummary parse_new_identity_json(const std::string& json) {
  NewIdentitySummary summary = default_new_identity_summary();
  summary.loaded_from_bridge = true;
  summary.bridge_mode = "json_file_placeholder";

  if (auto value = extract_json_bool(json, "request_allowed")) {
    summary.request_allowed = *value;
  }
  if (auto value = extract_json_string(json, "current_session_state")) {
    summary.current_session_state = *value;
  }
  if (auto value = extract_json_string(json, "new_identity_state")) {
    summary.new_identity_state = *value;
  }
  if (auto value = extract_json_bool(json, "requires_tor_circuit_reset")) {
    summary.requires_tor_circuit_reset = *value;
  }
  if (auto value = extract_json_bool(json, "requires_storage_wipe")) {
    summary.requires_storage_wipe = *value;
  }
  if (auto value = extract_json_bool(json, "requires_site_context_wipe")) {
    summary.requires_site_context_wipe = *value;
  }
  if (auto value = extract_json_string(json, "user_safe_warning")) {
    summary.user_safe_warning = *value;
  }
  if (auto value = extract_json_bool(json, "placeholder_only")) {
    summary.placeholder_only = *value;
  }
  if (auto value = extract_json_string(json, "bridge_mode")) {
    summary.bridge_mode = *value;
  }

  const auto steps = extract_json_string_array(json, "planned_steps");
  if (!steps.empty()) {
    summary.planned_steps = steps;
  }

  return summary;
}

}  // namespace

NewIdentitySummary default_new_identity_summary() {
  return NewIdentitySummary{
      true,
      "ready",
      "idle",
      {
          "stop_or_pause_navigation",
          "close_active_tabs_placeholder",
          "clear_session_cookies_placeholder",
          "clear_http_cache_placeholder",
          "clear_local_storage_placeholder",
          "clear_indexed_db_placeholder",
          "clear_service_workers_placeholder",
          "clear_site_permissions_placeholder",
          "clear_download_metadata_placeholder",
          "clear_partial_download_tracking_placeholder",
          "clear_site_isolation_contexts_placeholder",
          "reset_in_memory_permissions_placeholder",
          "request_new_tor_circuit_placeholder",
          "reopen_clean_start_page_placeholder",
      },
      true,
      true,
      true,
      "New Identity will clear local session state and prepare a fresh browsing context. It does not guarantee anonymity.",
      true,
      "cpp_fallback_defaults",
      false,
  };
}

NewIdentityBridgeLoadResult load_new_identity_summary(const std::string& json_path) {
  NewIdentityBridgeLoadResult result{
      default_new_identity_summary(),
      true,
      "cpp_fallback_defaults",
  };

  const auto contents = read_file(json_path);
  if (!contents.has_value()) {
    return result;
  }

  result.summary = parse_new_identity_json(*contents);
  result.used_fallback_defaults = false;
  result.source_label = "new_identity_summary.json";
  return result;
}

}  // namespace ltor_desktop
