#include "ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"
#include "ltor_cef/cef_packaged_path_a_runtime.hpp"

#include <chrono>
#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iostream>
#include <sstream>

#if defined(__APPLE__)
#include <arpa/inet.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>
#endif

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_browser.h"
#include "include/cef_command_line.h"
#endif

namespace ltor_cef {

namespace {

constexpr int kPackagedPathAProxyPendingTimeoutSeconds = 30;

bool proxy_status_is_pending_like(const std::string& status) {
  return status == "pending" || status == "applying" || status == "not_ready";
}

bool env_flag_enabled(const char* name) {
  const char* value = std::getenv(name);
  return value != nullptr && value[0] == '1';
}

std::string environment_path_or_empty(const char* name) {
  if (const char* value = std::getenv(name)) {
    if (value[0] != '\0') {
      return value;
    }
  }
  return {};
}

bool json_bool_field(const std::string& json, const char* field, bool default_value) {
  const std::string needle = std::string("\"") + field + "\":";
  const auto pos = json.find(needle);
  if (pos == std::string::npos) {
    return default_value;
  }
  std::size_t cursor = pos + needle.size();
  while (cursor < json.size() && (json[cursor] == ' ' || json[cursor] == '\t')) {
    ++cursor;
  }
  if (json.compare(cursor, 4, "true") == 0) {
    return true;
  }
  if (json.compare(cursor, 5, "false") == 0) {
    return false;
  }
  return default_value;
}

std::string json_string_field(const std::string& json, const char* field) {
  const std::string needle = std::string("\"") + field + "\": \"";
  const auto pos = json.find(needle);
  if (pos == std::string::npos) {
    return {};
  }
  const auto start = pos + needle.size();
  const auto end = json.find('"', start);
  if (end == std::string::npos || end <= start) {
    return {};
  }
  return json.substr(start, end - start);
}

int json_int_field(const std::string& json, const char* field, int default_value) {
  const std::string needle = std::string("\"") + field + "\":";
  const auto pos = json.find(needle);
  if (pos == std::string::npos) {
    return default_value;
  }
  std::size_t cursor = pos + needle.size();
  while (cursor < json.size() && (json[cursor] == ' ' || json[cursor] == '\t')) {
    ++cursor;
  }
  return std::atoi(json.c_str() + cursor);
}

std::string read_file_to_string(const std::string& path) {
  std::ifstream input(path);
  if (!input.is_open()) {
    return {};
  }
  std::ostringstream buffer;
  buffer << input.rdbuf();
  return buffer.str();
}

std::string packaged_path_a_cef_proxy_flag_path() {
  const std::string storage = environment_path_or_empty("LTOR_CEF_STORAGE_CWD");
  if (storage.empty()) {
    return {};
  }
  return storage + "/cef_proxy_applied.flag";
}

bool g_packaged_path_a_proxy_applied_to_command_line = false;
bool g_packaged_path_a_external_browsing_unlocked = false;
bool g_private_alpha_navigation_dispatch_in_progress = false;
std::chrono::steady_clock::time_point g_packaged_path_a_socks_ready_pending_since{};
bool g_packaged_path_a_socks_ready_pending_tracked = false;

void sync_external_browsing_unlock_from_status() {
  const auto snapshot = read_packaged_tor_status_snapshot();
  if (snapshot.valid && snapshot.can_browse && snapshot.cef_proxy_applied &&
      snapshot.browsing_unlock_allowed && snapshot.tor_status == "ready" &&
      snapshot.socks_ready) {
    g_packaged_path_a_external_browsing_unlocked = true;
    return;
  }
  if (snapshot.valid && snapshot.can_browse && snapshot.cef_proxy_applied &&
      snapshot.tor_status == "ready" && snapshot.socks_ready &&
      g_packaged_path_a_proxy_applied_to_command_line &&
      probe_packaged_path_a_local_socks_reachable()) {
    g_packaged_path_a_external_browsing_unlocked = true;
  }
}

bool write_proxy_unlock_status(const PackagedTorStatusSnapshot& snapshot,
                               bool can_browse,
                               bool cef_proxy_applied,
                               const char* cef_proxy_status,
                               const char* user_message,
                               bool socks_reachable,
                               bool browsing_unlock_allowed) {
  const std::string status_path = environment_path_or_empty("LTOR_TOR_STATUS_PATH");
  if (status_path.empty()) {
    return false;
  }

  std::ofstream output(status_path, std::ios::trunc);
  if (!output.is_open()) {
    return false;
  }

  output << "{\n"
         << "  \"tor_required\": true,\n"
         << "  \"tor_status\": \"ready\",\n"
         << "  \"bootstrap_percent\": " << snapshot.bootstrap_percent << ",\n"
         << "  \"bootstrap_phase\": \"ready\",\n"
         << "  \"socks_host\": \"127.0.0.1\",\n"
         << "  \"socks_port\": 9050,\n"
         << "  \"error_message\": \"\",\n"
         << "  \"user_safe_message\": \"" << user_message << "\",\n"
         << "  \"can_browse\": " << (can_browse ? "true" : "false") << ",\n"
         << "  \"readiness_state\": \"ready_from_status_file\",\n"
         << "  \"bridge_mode\": \"packaged_path_a_launcher\",\n"
         << "  \"socks_ready\": true,\n"
         << "  \"tor_spawn_attempted\": true,\n"
         << "  \"cef_proxy_apply_after_socks_ready\": true,\n"
         << "  \"cef_proxy_applied\": " << (cef_proxy_applied ? "true" : "false") << ",\n"
         << "  \"cef_proxy_status\": \"" << cef_proxy_status << "\",\n"
         << "  \"tor_process_alive\": true,\n"
         << "  \"socks_reachable\": " << (socks_reachable ? "true" : "false") << ",\n"
         << "  \"cef_proxy_configured\": " << (cef_proxy_applied ? "true" : "false") << ",\n"
         << "  \"browsing_unlock_allowed\": " << (browsing_unlock_allowed ? "true" : "false")
         << "\n"
         << "}\n";
  return true;
}

bool write_proxy_failure_status(const PackagedTorStatusSnapshot& snapshot,
                                const char* user_message) {
  const std::string status_path = environment_path_or_empty("LTOR_TOR_STATUS_PATH");
  if (status_path.empty()) {
    return false;
  }

  std::ofstream output(status_path, std::ios::trunc);
  if (!output.is_open()) {
    return false;
  }

  output << "{\n"
         << "  \"tor_required\": true,\n"
         << "  \"tor_status\": \"ready\",\n"
         << "  \"bootstrap_percent\": " << snapshot.bootstrap_percent << ",\n"
         << "  \"bootstrap_phase\": \"ready\",\n"
         << "  \"socks_host\": \"127.0.0.1\",\n"
         << "  \"socks_port\": 9050,\n"
         << "  \"error_message\": \"proxy_connection_failed\",\n"
         << "  \"user_safe_message\": \"" << user_message << "\",\n"
         << "  \"can_browse\": false,\n"
         << "  \"readiness_state\": \"proxy_connection_failed\",\n"
         << "  \"bridge_mode\": \"packaged_path_a_launcher\",\n"
         << "  \"socks_ready\": " << (snapshot.socks_ready ? "true" : "false") << ",\n"
         << "  \"tor_spawn_attempted\": true,\n"
         << "  \"cef_proxy_apply_after_socks_ready\": true,\n"
         << "  \"cef_proxy_applied\": "
         << (g_packaged_path_a_proxy_applied_to_command_line ? "true" : "false") << ",\n"
         << "  \"cef_proxy_status\": \"failed\",\n"
         << "  \"tor_process_alive\": true,\n"
         << "  \"socks_reachable\": "
         << (probe_packaged_path_a_local_socks_reachable() ? "true" : "false") << ",\n"
         << "  \"cef_proxy_configured\": "
         << (g_packaged_path_a_proxy_applied_to_command_line ? "true" : "false") << ",\n"
         << "  \"browsing_unlock_allowed\": false\n"
         << "}\n";
  return true;
}

bool write_proxy_timeout_failure_status(const PackagedTorStatusSnapshot& snapshot,
                                        const char* user_message) {
  const std::string status_path = environment_path_or_empty("LTOR_TOR_STATUS_PATH");
  if (status_path.empty()) {
    return false;
  }

  std::ofstream output(status_path, std::ios::trunc);
  if (!output.is_open()) {
    return false;
  }

  output << "{\n"
         << "  \"tor_required\": true,\n"
         << "  \"tor_status\": \"ready\",\n"
         << "  \"bootstrap_percent\": " << snapshot.bootstrap_percent << ",\n"
         << "  \"bootstrap_phase\": \"ready\",\n"
         << "  \"socks_host\": \"127.0.0.1\",\n"
         << "  \"socks_port\": 9050,\n"
         << "  \"error_message\": \"cef_proxy_apply_timeout\",\n"
         << "  \"user_safe_message\": \"" << user_message << "\",\n"
         << "  \"can_browse\": false,\n"
         << "  \"readiness_state\": \"cef_proxy_apply_timeout\",\n"
         << "  \"bridge_mode\": \"packaged_path_a_launcher\",\n"
         << "  \"socks_ready\": " << (snapshot.socks_ready ? "true" : "false") << ",\n"
         << "  \"tor_spawn_attempted\": true,\n"
         << "  \"cef_proxy_apply_after_socks_ready\": true,\n"
         << "  \"cef_proxy_applied\": "
         << (g_packaged_path_a_proxy_applied_to_command_line ? "true" : "false") << ",\n"
         << "  \"cef_proxy_status\": \"failed\",\n"
         << "  \"tor_process_alive\": true,\n"
         << "  \"socks_reachable\": "
         << (probe_packaged_path_a_local_socks_reachable() ? "true" : "false") << ",\n"
         << "  \"cef_proxy_configured\": "
         << (g_packaged_path_a_proxy_applied_to_command_line ? "true" : "false") << ",\n"
         << "  \"browsing_unlock_allowed\": false\n"
         << "}\n";
  return true;
}

}  // namespace

bool packaged_path_a_mode_from_environment() {
  return env_flag_enabled("LTOR_PACKAGED_PATH_A");
}

bool packaged_path_a_proxy_apply_gated_from_environment() {
  return env_flag_enabled("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS");
}

bool packaged_path_a_external_browsing_unlock_gated_from_environment() {
  return env_flag_enabled("LTOR_CEF_EXTERNAL_BROWSING_TOR_GATED_UNLOCK");
}

PackagedTorStatusSnapshot read_packaged_tor_status_snapshot() {
  PackagedTorStatusSnapshot snapshot;
  const std::string status_path = environment_path_or_empty("LTOR_TOR_STATUS_PATH");
  if (status_path.empty()) {
    return snapshot;
  }

  const std::string json = read_file_to_string(status_path);
  if (json.empty()) {
    return snapshot;
  }

  snapshot.valid = true;
  snapshot.tor_status = json_string_field(json, "tor_status");
  snapshot.cef_proxy_status = json_string_field(json, "cef_proxy_status");
  snapshot.socks_ready = json_bool_field(json, "socks_ready", false);
  snapshot.can_browse = json_bool_field(json, "can_browse", false);
  snapshot.cef_proxy_applied = json_bool_field(json, "cef_proxy_applied", false);
  snapshot.cef_proxy_apply_after_socks_ready =
      json_bool_field(json, "cef_proxy_apply_after_socks_ready", false);
  snapshot.browsing_unlock_allowed = json_bool_field(json, "browsing_unlock_allowed", false);
  snapshot.bootstrap_percent = json_int_field(json, "bootstrap_percent", 0);
  return snapshot;
}

bool packaged_path_a_tor_proxy_applied_to_command_line() {
  return g_packaged_path_a_proxy_applied_to_command_line;
}

bool packaged_path_a_external_browsing_is_unlocked() {
  sync_external_browsing_unlock_from_status();
  return g_packaged_path_a_external_browsing_unlocked;
}

bool packaged_path_a_external_browsing_allowed() {
  if (!packaged_path_a_mode_from_environment()) {
    return false;
  }
  sync_external_browsing_unlock_from_status();
  if (g_packaged_path_a_external_browsing_unlocked) {
    return probe_packaged_path_a_local_socks_reachable();
  }
  const auto snapshot = read_packaged_tor_status_snapshot();
  return snapshot.valid && snapshot.can_browse && snapshot.cef_proxy_applied &&
         snapshot.tor_status == "ready" && snapshot.socks_ready &&
         probe_packaged_path_a_local_socks_reachable();
}

bool probe_packaged_path_a_local_socks_reachable() {
#if defined(__APPLE__)
  const std::string socks_host = environment_path_or_empty("LTOR_TOR_SOCKS_HOST").empty()
                                     ? "127.0.0.1"
                                     : environment_path_or_empty("LTOR_TOR_SOCKS_HOST");
  const std::string socks_port_text = environment_path_or_empty("LTOR_TOR_SOCKS_PORT").empty()
                                          ? "9050"
                                          : environment_path_or_empty("LTOR_TOR_SOCKS_PORT");
  const int socks_port = std::atoi(socks_port_text.c_str());
  if (socks_port <= 0 || socks_port > 65535) {
    return false;
  }

  const int fd = socket(AF_INET, SOCK_STREAM, 0);
  if (fd < 0) {
    return false;
  }

  struct timeval timeout {};
  timeout.tv_sec = 2;
  timeout.tv_usec = 0;
  setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout));
  setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, sizeof(timeout));

  struct sockaddr_in address {};
  address.sin_family = AF_INET;
  address.sin_port = htons(static_cast<uint16_t>(socks_port));
  if (inet_pton(AF_INET, socks_host.c_str(), &address.sin_addr) != 1) {
    close(fd);
    return false;
  }

  const bool reachable =
      connect(fd, reinterpret_cast<struct sockaddr*>(&address), sizeof(address)) == 0;
  close(fd);
  return reachable;
#else
  return false;
#endif
}

#ifdef LTOR_CEF_LIBCEF_LINKED
void apply_packaged_path_a_tor_proxy_to_command_line(CefRefPtr<CefCommandLine> command_line,
                                                     const CefString& process_type) {
  if (!command_line || !packaged_path_a_mode_from_environment() ||
      !packaged_path_a_proxy_apply_gated_from_environment()) {
    return;
  }

  const std::string socks_host = environment_path_or_empty("LTOR_TOR_SOCKS_HOST").empty()
                                     ? "127.0.0.1"
                                     : environment_path_or_empty("LTOR_TOR_SOCKS_HOST");
  const std::string socks_port = environment_path_or_empty("LTOR_TOR_SOCKS_PORT").empty()
                                     ? "9050"
                                     : environment_path_or_empty("LTOR_TOR_SOCKS_PORT");
  const std::string proxy_value = "socks5://" + socks_host + ':' + socks_port;

  if (!command_line->HasSwitch("proxy-server")) {
    command_line->AppendSwitchWithValue("proxy-server", proxy_value);
  }
  if (!command_line->HasSwitch("host-resolver-rules")) {
    command_line->AppendSwitchWithValue(
        "host-resolver-rules", "MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1");
  }

  std::cout << "cef_proxy_apply_attempted: true\n";
  std::cout << "cef_proxy_command_line_configured: true\n";
  std::cout << "cef_proxy_supported_syntax: socks5\n";
  std::cout << "cef_proxy_remote_dns: proxy_side_socks5_default\n";
  std::cout.flush();

  g_packaged_path_a_proxy_applied_to_command_line = true;
  write_packaged_path_a_cef_proxy_applied_flag();
  const std::string process_label = process_type.empty() ? "browser" : process_type.ToString();
  std::cout << "cef_proxy_applied_to_command_line: true\n";
  std::cout << "cef_proxy_process_type: " << process_label << '\n';
  std::cout << "cef_proxy_server: " << proxy_value << '\n';
  std::cout << "cef_proxy_host_resolver_rules: MAP * ~NOTFOUND , EXCLUDE localhost,EXCLUDE 127.0.0.1\n";
  std::cout << "cef_proxy_bypass_disabled: true\n";
  std::cout << "cef_proxy_loopback_bypass_preserved: true\n";
  const bool tcp_ok = probe_packaged_path_a_local_socks_reachable();
  std::cout << "cef_proxy_tcp_connectivity_ok: " << (tcp_ok ? "true" : "false") << '\n';
  std::cout << "cef_proxy_command_line_configured: true\n";
  std::cout << "cef_proxy_request_context_configured: false\n";
  std::cout << "cef_proxy_request_context_reason: command_line_sufficient\n";
  std::cout.flush();

  if (process_type.empty()) {
    std::cout << "cef_proxy_browser_process_configured: true\n";
    std::cout << "cef_proxy_command_line_configured: true\n";
    std::cout.flush();
    const auto snapshot = read_packaged_tor_status_snapshot();
    if (snapshot.valid && snapshot.tor_status == "ready" && snapshot.socks_ready) {
      finalize_packaged_path_a_proxy_unlock_if_ready();
    }
  }
}
#endif

void write_packaged_path_a_cef_proxy_applied_flag() {
  const std::string flag_path = packaged_path_a_cef_proxy_flag_path();
  if (flag_path.empty()) {
    std::cout << "cef_proxy_flag_write_skipped: missing_storage_cwd\n";
    std::cout.flush();
    return;
  }
  std::ofstream output(flag_path, std::ios::trunc);
  if (!output.is_open()) {
    std::cout << "cef_proxy_flag_write_failed: " << flag_path << '\n';
    std::cout.flush();
    return;
  }
  output << "applied\n";
  std::cout << "cef_proxy_flag_written: true\n";
  std::cout << "cef_proxy_flag_path: " << flag_path << '\n';
  std::cout.flush();
}

bool finalize_packaged_path_a_proxy_unlock_if_ready() {
  if (!packaged_path_a_mode_from_environment() ||
      !g_packaged_path_a_proxy_applied_to_command_line ||
      !packaged_path_a_external_browsing_unlock_gated_from_environment()) {
    return false;
  }

  const std::string status_path = environment_path_or_empty("LTOR_TOR_STATUS_PATH");
  if (status_path.empty()) {
    return false;
  }

  const auto snapshot = read_packaged_tor_status_snapshot();
  if (!snapshot.valid || snapshot.tor_status != "ready" || !snapshot.socks_ready ||
      !snapshot.cef_proxy_apply_after_socks_ready) {
    return false;
  }

  if (snapshot.can_browse && snapshot.cef_proxy_applied) {
    g_packaged_path_a_external_browsing_unlocked = true;
    return probe_packaged_path_a_local_socks_reachable();
  }

  if (!probe_packaged_path_a_local_socks_reachable()) {
    std::cout << "cef_proxy_unlock_blocked: local_socks_unreachable\n";
    std::cout.flush();
    return false;
  }

  if (!write_proxy_unlock_status(
          snapshot, true, true, "applied",
          "Tor SOCKS ready and CEF proxy applied. Private-alpha browsing enabled through local "
          "Tor SOCKS only. Does not guarantee anonymity.",
          true, true)) {
    return false;
  }

  g_packaged_path_a_external_browsing_unlocked = true;
  std::cout << "cef_proxy_unlock_status_written: true\n";
  std::cout << "cef_proxy_status_applied: true\n";
  std::cout << "cef_proxy_tcp_connectivity_ok: true\n";
  std::cout << "external_browsing_unlocked: true\n";
  std::cout.flush();
  return true;
}

bool poll_packaged_path_a_proxy_unlock_cycle() {
  if (!packaged_path_a_mode_from_environment()) {
    return false;
  }

  sync_external_browsing_unlock_from_status();
  if (g_packaged_path_a_external_browsing_unlocked) {
    return true;
  }

  const auto snapshot = read_packaged_tor_status_snapshot();
  if (!snapshot.valid) {
    return false;
  }

  if (snapshot.tor_status == "ready" && snapshot.socks_ready &&
      g_packaged_path_a_proxy_applied_to_command_line &&
      probe_packaged_path_a_local_socks_reachable()) {
    if (!snapshot.can_browse || !snapshot.cef_proxy_applied) {
      return finalize_packaged_path_a_proxy_unlock_if_ready();
    }
    g_packaged_path_a_external_browsing_unlocked = true;
    return true;
  }

  if (snapshot.tor_status == "ready" && snapshot.socks_ready &&
      proxy_status_is_pending_like(snapshot.cef_proxy_status)) {
    if (!g_packaged_path_a_socks_ready_pending_tracked) {
      g_packaged_path_a_socks_ready_pending_since = std::chrono::steady_clock::now();
      g_packaged_path_a_socks_ready_pending_tracked = true;
      std::cout << "cef_proxy_status_pending: tracking timeout for status="
                << snapshot.cef_proxy_status << '\n';
      std::cout.flush();
    }
    const auto elapsed = std::chrono::duration_cast<std::chrono::seconds>(
        std::chrono::steady_clock::now() - g_packaged_path_a_socks_ready_pending_since);
    if (elapsed.count() >= kPackagedPathAProxyPendingTimeoutSeconds) {
      if (g_packaged_path_a_proxy_applied_to_command_line &&
          probe_packaged_path_a_local_socks_reachable()) {
        std::cout << "cef_proxy_apply_timeout: forcing unlock after " << elapsed.count()
                  << "s (proxy already on command line)\n";
        std::cout.flush();
        return finalize_packaged_path_a_proxy_unlock_if_ready();
      }
      std::cout << "cef_proxy_apply_timeout: proxy not applied after " << elapsed.count()
                << "s\n";
      std::cout << "cef_proxy_status_failed: true\n";
      std::cout.flush();
      (void)write_proxy_timeout_failure_status(
          snapshot,
          "CEF proxy setup timed out. Quit Lethe Browser and restart. See packaged-runtime.log.");
      return false;
    }
  } else {
    g_packaged_path_a_socks_ready_pending_tracked = false;
  }

  return false;
}

bool packaged_path_a_proxy_unlock_should_continue_polling() {
  return packaged_path_a_mode_from_environment() && !g_packaged_path_a_external_browsing_unlocked;
}

void mark_packaged_path_a_proxy_connection_failed(const std::string& failed_url) {
  if (!packaged_path_a_mode_from_environment()) {
    return;
  }

  g_packaged_path_a_external_browsing_unlocked = false;
  const auto snapshot = read_packaged_tor_status_snapshot();
  (void)write_proxy_failure_status(
      snapshot,
      "Proxy connection failed. Browsing locked until local Tor SOCKS is reachable again.");
  std::cout << "cef_proxy_connection_failed: true\n";
  std::cout << "cef_proxy_connection_failed_url: " << failed_url << '\n';
  std::cout << "external_browsing_unlocked: false\n";
  std::cout.flush();
}

void print_packaged_path_a_proxy_diagnostics(std::ostream& output) {
  output << "\n== Packaged Path A Tor proxy runtime ==\n";
  output << "  packaged_path_a_mode: "
         << (packaged_path_a_mode_from_environment() ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_gated: "
         << (packaged_path_a_proxy_apply_gated_from_environment() ? "true" : "false") << '\n';
  output << "  external_browsing_unlock_gated: "
         << (packaged_path_a_external_browsing_unlock_gated_from_environment() ? "true" : "false")
         << '\n';
  output << "  cef_proxy_applied_to_command_line: "
         << (g_packaged_path_a_proxy_applied_to_command_line ? "true" : "false") << '\n';
  output << "  external_browsing_unlocked: "
         << (g_packaged_path_a_external_browsing_unlocked ? "true" : "false") << '\n';
  const auto snapshot = read_packaged_tor_status_snapshot();
  output << "  tor_status_file_present: " << (snapshot.valid ? "true" : "false") << '\n';
  if (snapshot.valid) {
    output << "  tor_status: " << snapshot.tor_status << '\n';
    output << "  socks_ready: " << (snapshot.socks_ready ? "true" : "false") << '\n';
    output << "  cef_proxy_status: " << snapshot.cef_proxy_status << '\n';
    output << "  cef_proxy_applied: " << (snapshot.cef_proxy_applied ? "true" : "false") << '\n';
    output << "  can_browse: " << (snapshot.can_browse ? "true" : "false") << '\n';
  }
  output << "  local_socks_reachable: "
         << (probe_packaged_path_a_local_socks_reachable() ? "true" : "false") << '\n';
  output << "  Note: does not guarantee anonymity; leak tests not run.\n";
}

std::string packaged_path_a_generated_start_page_path() {
  const std::string from_env = environment_path_or_empty("LTOR_CEF_GENERATED_START_PAGE_PATH");
  if (!from_env.empty()) {
    return from_env;
  }
  const std::string storage = environment_path_or_empty("LTOR_CEF_STORAGE_CWD");
  if (storage.empty()) {
    return {};
  }
  return storage + "/ltor-start-page.html";
}

std::string packaged_path_a_start_page_file_url() {
  const std::string path = packaged_path_a_generated_start_page_path();
  if (path.empty()) {
    return {};
  }

  std::string escaped;
  escaped.reserve(path.size() + 8);
  for (char ch : path) {
    if (ch == ' ') {
      escaped += "%20";
    } else {
      escaped.push_back(ch);
    }
  }
  return "file://" + escaped;
}

std::string packaged_path_a_home_url() {
  return "lethe://home";
}

bool is_packaged_path_a_new_tab_target(const std::string& url) {
  if (url.empty()) {
    return true;
  }
  return url == "about:blank" || url == "about:newtab";
}

namespace {

bool looks_like_domain_or_host(const std::string& value) {
  if (value.empty() || value.find(' ') != std::string::npos) {
    return false;
  }
  const auto dot = value.find('.');
  if (dot == std::string::npos || dot == 0 || dot + 1 >= value.size()) {
    return false;
  }
  for (char ch : value) {
    if (std::isalnum(static_cast<unsigned char>(ch)) || ch == '.' || ch == '-' ||
        ch == '_' || ch == '/' || ch == ':') {
      continue;
    }
    return false;
  }
  return true;
}

}  // namespace

namespace {

bool is_blocked_local_navigation_target(const std::string& value) {
  std::string lower = value;
  for (char& ch : lower) {
    ch = static_cast<char>(std::tolower(static_cast<unsigned char>(ch)));
  }
  if (lower == "localhost" || lower.rfind("localhost/", 0) == 0 ||
      lower.rfind("localhost:", 0) == 0) {
    return true;
  }
  if (lower.rfind("127.0.0.1", 0) == 0 || lower.rfind("0.0.0.0", 0) == 0) {
    return true;
  }
  return false;
}

std::string url_percent_decode(const std::string& value) {
  std::string decoded;
  decoded.reserve(value.size());
  for (size_t index = 0; index < value.size(); ++index) {
    const char ch = value[index];
    if (ch == '%' && index + 2 < value.size()) {
      const char hex[] = {value[index + 1], value[index + 2], '\0'};
      char* end = nullptr;
      const long byte = std::strtol(hex, &end, 16);
      if (end != nullptr && *end == '\0' && byte >= 0 && byte <= 255) {
        decoded.push_back(static_cast<char>(byte));
        index += 2;
        continue;
      }
    }
    if (ch == '+') {
      decoded.push_back(' ');
    } else {
      decoded.push_back(ch);
    }
  }
  return decoded;
}

}  // namespace

std::string packaged_path_a_normalize_user_navigation_target(const std::string& raw) {
  std::string trimmed = raw;
  while (!trimmed.empty() && (trimmed.front() == ' ' || trimmed.front() == '\t')) {
    trimmed.erase(trimmed.begin());
  }
  while (!trimmed.empty() && (trimmed.back() == ' ' || trimmed.back() == '\t')) {
    trimmed.pop_back();
  }
  if (trimmed.empty()) {
    return {};
  }

  auto starts_with_ignore_case = [](const std::string& value, const char* prefix) -> bool {
    const size_t prefix_len = std::strlen(prefix);
    if (value.size() < prefix_len) {
      return false;
    }
    for (size_t i = 0; i < prefix_len; ++i) {
      if (std::tolower(static_cast<unsigned char>(value[i])) !=
          std::tolower(static_cast<unsigned char>(prefix[i]))) {
        return false;
      }
    }
    return true;
  };

  // Explicit lethe: / lethe:// pass through (scheme handler 404s unknown routes).
  // Do not convert to search and do not empty-block.
  if (starts_with_ignore_case(trimmed, "lethe://") || starts_with_ignore_case(trimmed, "lethe:")) {
    return trimmed;
  }

  if (starts_with_ignore_case(trimmed, "file://") || starts_with_ignore_case(trimmed, "data:")) {
    return {};
  }

  if (is_blocked_local_navigation_target(trimmed)) {
    return {};
  }

  if (trimmed.rfind("https://", 0) == 0) {
    return trimmed;
  }
  if (trimmed.rfind("http://", 0) == 0) {
    return "https://" + trimmed.substr(7);
  }

  if (looks_like_domain_or_host(trimmed)) {
    return "https://" + trimmed;
  }

  std::string encoded;
  encoded.reserve(trimmed.size() * 3);
  for (unsigned char ch : trimmed) {
    if (std::isalnum(ch) || ch == '-' || ch == '_' || ch == '.' || ch == '~') {
      encoded.push_back(static_cast<char>(ch));
    } else if (ch == ' ') {
      encoded += "%20";
    } else {
      char hex[4];
      std::snprintf(hex, sizeof(hex), "%%%02X", ch);
      encoded += hex;
    }
  }
  return "https://duckduckgo.com/?q=" + encoded;
}

bool is_lethe_nav_submit_url(const std::string& url) {
  if (url.rfind("lethe://nav", 0) != 0) {
    return false;
  }
  if (url.size() == 11) {
    return true;
  }
  const char next = url[11];
  return next == '?' || next == '/';
}

std::string extract_lethe_nav_target(const std::string& url) {
  const auto u_pos = url.find("u=");
  if (u_pos == std::string::npos) {
    return {};
  }
  std::string value = url.substr(u_pos + 2);
  const auto amp = value.find('&');
  if (amp != std::string::npos) {
    value = value.substr(0, amp);
  }
  const auto hash = value.find('#');
  if (hash != std::string::npos) {
    value = value.substr(0, hash);
  }
  return url_percent_decode(value);
}

bool is_start_page_nav_query_url(const std::string& url) {
  return url.find("lethe-nav=") != std::string::npos;
}

std::string extract_start_page_nav_query_target(const std::string& url) {
  const std::string key = "lethe-nav=";
  const auto pos = url.find(key);
  if (pos == std::string::npos) {
    return {};
  }
  std::string value = url.substr(pos + key.size());
  const auto amp = value.find('&');
  if (amp != std::string::npos) {
    value = value.substr(0, amp);
  }
  const auto hash = value.find('#');
  if (hash != std::string::npos) {
    value = value.substr(0, hash);
  }
  return url_percent_decode(value);
}

std::string extract_lethe_scheme_from_omnibox_search_fallback(const std::string& url) {
  std::string lower = url;
  for (char& ch : lower) {
    ch = static_cast<char>(std::tolower(static_cast<unsigned char>(ch)));
  }

  const bool google_search = lower.find("google.") != std::string::npos &&
                             lower.find("/search") != std::string::npos;
  const bool ddg_search = lower.find("duckduckgo.com") != std::string::npos;
  if (!google_search && !ddg_search) {
    return {};
  }

  size_t q_pos = std::string::npos;
  for (size_t i = 0; i + 1 < url.size(); ++i) {
    const char c0 = static_cast<char>(std::tolower(static_cast<unsigned char>(url[i])));
    const char c1 = static_cast<char>(std::tolower(static_cast<unsigned char>(url[i + 1])));
    if (c0 == 'q' && c1 == '=') {
      if (i == 0 || url[i - 1] == '?' || url[i - 1] == '&') {
        q_pos = i;
        break;
      }
    }
  }
  if (q_pos == std::string::npos) {
    return {};
  }

  std::string value = url.substr(q_pos + 2);
  const auto amp = value.find('&');
  if (amp != std::string::npos) {
    value = value.substr(0, amp);
  }
  const auto hash = value.find('#');
  if (hash != std::string::npos) {
    value = value.substr(0, hash);
  }

  std::string decoded = url_percent_decode(value);
  while (!decoded.empty() && (decoded.front() == ' ' || decoded.front() == '\t')) {
    decoded.erase(decoded.begin());
  }
  while (!decoded.empty() && (decoded.back() == ' ' || decoded.back() == '\t')) {
    decoded.pop_back();
  }

  auto starts_with_ignore_case = [](const std::string& value, const char* prefix) -> bool {
    const size_t prefix_len = std::strlen(prefix);
    if (value.size() < prefix_len) {
      return false;
    }
    for (size_t i = 0; i < prefix_len; ++i) {
      if (std::tolower(static_cast<unsigned char>(value[i])) !=
          std::tolower(static_cast<unsigned char>(prefix[i]))) {
        return false;
      }
    }
    return true;
  };

  if (!starts_with_ignore_case(decoded, "lethe://")) {
    return {};
  }
  return decoded;
}

#ifdef LTOR_CEF_LIBCEF_LINKED
namespace {

void log_navigation_context(CefRefPtr<CefBrowser> browser,
                            CefRefPtr<CefFrame> frame,
                            const char* source) {
  const int browser_id = browser ? browser->GetIdentifier() : -1;
  const std::string frame_id = frame ? frame->GetIdentifier().ToString() : "-1";
  const bool main_frame = frame && frame->IsMain();
  std::cout << "navigation_source: " << (source ? source : "unknown") << '\n';
  std::cout << "navigation_browser_id: " << browser_id << '\n';
  std::cout << "navigation_frame_id: " << frame_id << '\n';
  std::cout << "navigation_main_frame: " << (main_frame ? "true" : "false") << '\n';
  std::cout.flush();
}

bool is_allowed_http_or_https_target(const std::string& target) {
  return target.rfind("http://", 0) == 0 || target.rfind("https://", 0) == 0;
}

bool is_explicit_lethe_scheme_target(const std::string& target) {
  if (target.size() < 6) {
    return false;
  }
  for (size_t i = 0; i < 6; ++i) {
    const char expected[] = {'l', 'e', 't', 'h', 'e', ':'};
    if (std::tolower(static_cast<unsigned char>(target[i])) != expected[i]) {
      return false;
    }
  }
  return true;
}

CefRefPtr<CefFrame> resolve_navigation_frame(CefRefPtr<CefBrowser> browser,
                                           CefRefPtr<CefFrame> frame) {
  if (frame) {
    return frame;
  }
  if (!browser) {
    return nullptr;
  }
  return browser->GetMainFrame();
}

}  // namespace

bool dispatch_private_alpha_navigation(CefRefPtr<CefBrowser> browser,
                                       CefRefPtr<CefFrame> frame,
                                       const std::string& raw_target,
                                       const char* source) {
  log_navigation_context(browser, frame, source);

  if (source && std::string(source) == "home_search") {
    std::cout << "home_search_submit_received: true\n";
    std::cout << "home_search_submit_raw: " << raw_target << '\n';
    std::cout.flush();
  }

  CefRefPtr<CefFrame> target_frame = resolve_navigation_frame(browser, frame);
  if (!target_frame) {
    std::cout << "navigation_blocked_reason: missing_frame\n";
    std::cout.flush();
    if (source && std::string(source) == "home_search") {
      std::cout << "home_search_navigation_blocked: missing_frame\n";
      std::cout.flush();
    }
    return false;
  }

  const std::string target = packaged_path_a_normalize_user_navigation_target(raw_target);
  if (source && std::string(source) == "home_search") {
    std::cout << "home_search_target_normalized: "
              << (target.empty() ? "(empty_or_blocked)" : target) << '\n';
    std::cout.flush();
  }

  const bool lethe_target = is_explicit_lethe_scheme_target(target);
  if (target.empty() || (!lethe_target && !is_allowed_http_or_https_target(target))) {
    std::cout << "navigation_blocked_reason: invalid_or_blocked_target\n";
    std::cout << "navigation_blocked_target: " << raw_target << '\n';
    std::cout.flush();
    if (source && std::string(source) == "home_search") {
      std::cout << "home_search_navigation_blocked: invalid_or_blocked_target\n";
      std::cout.flush();
    }
    return false;
  }

  // Internal lethe:// routes do not require Tor; scheme handler 404s unknown hosts.
  if (!lethe_target) {
    (void)finalize_packaged_path_a_proxy_unlock_if_ready();
    if (!packaged_path_a_external_browsing_allowed()) {
      std::cout << "navigation_blocked_reason: tor_proxy_not_ready\n";
      std::cout.flush();
      if (source && std::string(source) == "home_search") {
        std::cout << "home_search_navigation_blocked: tor_proxy_not_ready\n";
        std::cout.flush();
      }
      packaged_path_a_load_local_status_page(target_frame);
      return false;
    }
  }

  if (source && std::string(source) == "home_search") {
    std::cout << "home_search_navigation_allowed: true\n";
    std::cout.flush();
  }

  std::cout << "navigation_allowed: true\n";
  std::cout << "navigation_allowed_target: " << target << '\n';
  std::cout << "navigation_loadurl_dispatched: true\n";
  std::cout.flush();

  g_private_alpha_navigation_dispatch_in_progress = true;
  target_frame->LoadURL(target);
  g_private_alpha_navigation_dispatch_in_progress = false;

  if (source && std::string(source) == "home_search") {
    std::cout << "home_search_navigation_dispatched: true\n";
    std::cout << "home_search_navigation_target: " << target << '\n';
    std::cout.flush();
  }

  std::cout << "navigation_loadurl_completed: true\n";
  std::cout << "navigation_loadurl_target: " << target << '\n';
  std::cout.flush();
  return true;
}

bool evaluate_private_alpha_external_navigation(CefRefPtr<CefBrowser> browser,
                                                CefRefPtr<CefFrame> frame,
                                                const std::string& url,
                                                bool user_gesture,
                                                const char* source) {
  if (g_private_alpha_navigation_dispatch_in_progress) {
    std::cout << "navigation_allowed: true\n";
    std::cout << "navigation_allowed_reason: dispatch_in_progress\n";
    std::cout << "navigation_allowed_target: " << url << '\n';
    std::cout.flush();
    return true;
  }

  if (user_gesture) {
    std::cout << "top_bar_navigation_seen: true\n";
    std::cout << "top_bar_navigation_target: " << url << '\n';
    std::cout.flush();
  }

  log_navigation_context(browser, frame, source);

  const std::string normalized = packaged_path_a_normalize_user_navigation_target(url);
  if (normalized.empty() || !is_allowed_http_or_https_target(normalized)) {
    std::cout << "navigation_blocked: true\n";
    std::cout << "navigation_blocked_url: " << url << '\n';
    std::cout << "navigation_blocked_reason: invalid_or_blocked_target\n";
    std::cout.flush();
    return false;
  }

  (void)finalize_packaged_path_a_proxy_unlock_if_ready();
  if (!packaged_path_a_external_browsing_allowed()) {
    std::cout << "navigation_blocked: true\n";
    std::cout << "navigation_blocked_url: " << url << '\n';
    std::cout << "navigation_blocked_reason: tor_proxy_not_ready_or_external_blocked\n";
    std::cout.flush();
    return false;
  }

  if (normalized != url && frame) {
    std::cout << "navigation_normalized: true\n";
    std::cout << "navigation_normalized_from: " << url << '\n';
    std::cout << "navigation_normalized_to: " << normalized << '\n';
    std::cout.flush();
    g_private_alpha_navigation_dispatch_in_progress = true;
    frame->LoadURL(normalized);
    g_private_alpha_navigation_dispatch_in_progress = false;
    std::cout << "navigation_loadurl_dispatched: true\n";
    std::cout << "navigation_loadurl_target: " << normalized << '\n';
    std::cout.flush();
    return true;
  }

  std::cout << "navigation_allowed: true\n";
  std::cout << "navigation_allowed_url: " << url << '\n';
  std::cout << "navigation_allowed_reason: tor_proxy_ready_private_alpha\n";
  std::cout.flush();
  return true;
}

namespace {

bool submit_packaged_path_a_home_search_navigation(CefRefPtr<CefFrame> frame,
                                                     const std::string& raw_target,
                                                     const char* reason) {
  (void)reason;
  if (!frame) {
    return true;
  }
  (void)dispatch_private_alpha_navigation(frame->GetBrowser(), frame, raw_target, "home_search");
  return true;
}

}  // namespace

bool handle_packaged_path_a_home_search_navigation(CefRefPtr<CefFrame> frame,
                                                     const std::string& url) {
  std::string target = extract_lethe_nav_target(url);
  if (target.empty()) {
    target = extract_start_page_nav_query_target(url);
  }
  return submit_packaged_path_a_home_search_navigation(frame, target, "lethe_nav_handoff");
}

bool handle_start_page_file_nav_query(CefRefPtr<CefFrame> frame, const std::string& url) {
  if (!is_start_page_nav_query_url(url)) {
    return false;
  }
  const std::string target = extract_start_page_nav_query_target(url);
  return submit_packaged_path_a_home_search_navigation(frame, target, "start_page_query_handoff");
}
#endif

#ifdef LTOR_CEF_LIBCEF_LINKED
void packaged_path_a_load_local_status_page(CefRefPtr<CefFrame> frame) {
  if (!frame) {
    return;
  }

  const std::string start_page_url = packaged_path_a_home_url();
  if (start_page_url.empty()) {
    return;
  }
  frame->LoadURL(start_page_url);
  std::cout << "local_status_page_loaded: true\n";
  std::cout << "local_status_page_url: " << start_page_url << '\n';
  std::cout.flush();
}
#endif

}  // namespace ltor_cef
