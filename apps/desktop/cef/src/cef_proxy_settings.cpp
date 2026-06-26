#include "ltor_cef/cef_proxy_settings.hpp"

#include <cstdlib>
#include <sstream>
#include <sys/stat.h>

namespace ltor_cef {

namespace {

CefTorProxyMode resolve_proxy_mode(const std::string& tor_readiness_state,
                                   std::string& reason_code) {
  const std::string state = tor_readiness_state;
  if (state == "ready_from_status_file" || state == "ready_from_opt_in_check") {
    reason_code = "tor_socks_endpoint_ready";
    return CefTorProxyMode::TorSocksReady;
  }
  if (state == "binary_configured" || state == "runtime_planned") {
    reason_code = "tor_proxy_not_ready";
    return CefTorProxyMode::TorSocksConfigured;
  }
  if (state == "unavailable") {
    reason_code = "tor_proxy_not_ready";
    return CefTorProxyMode::Unavailable;
  }
  if (state == "disabled") {
    reason_code = "proxy_not_configured";
    return CefTorProxyMode::Disabled;
  }
  reason_code = "proxy_not_configured";
  return CefTorProxyMode::TorSocksPlanned;
}

const char* env_or_null(const char* name) {
  const char* value = std::getenv(name);
  if (value == nullptr || value[0] == '\0') {
    return nullptr;
  }
  return value;
}

bool regular_file_exists(const char* path) {
  if (path == nullptr || path[0] == '\0') {
    return false;
  }
  struct stat status {};
  if (stat(path, &status) != 0) {
    return false;
  }
  return (status.st_mode & S_IFMT) == S_IFREG;
}

}  // namespace

const char* cef_tor_proxy_mode_label(CefTorProxyMode mode) {
  switch (mode) {
    case CefTorProxyMode::Disabled:
      return "disabled";
    case CefTorProxyMode::TorSocksPlanned:
      return "tor_socks_planned";
    case CefTorProxyMode::TorSocksConfigured:
      return "tor_socks_configured";
    case CefTorProxyMode::TorSocksReady:
      return "tor_socks_ready";
    case CefTorProxyMode::Unavailable:
      return "unavailable";
  }
  return "unknown";
}

CefTorProxySettingsSummary build_tor_proxy_settings_summary(
    const CefTorProxyBuildInput& input) {
  CefTorProxySettingsSummary summary;
  summary.socks_host = input.socks_host.empty() ? "127.0.0.1" : input.socks_host;
  summary.socks_port = input.socks_port > 0 ? input.socks_port : 9050;
  summary.source = input.source.empty() ? "default" : input.source;
  summary.tor_readiness_state = input.tor_readiness_state.empty()
                                    ? "not_configured"
                                    : input.tor_readiness_state;
  summary.tor_can_browse = input.tor_can_browse;
  summary.dns_over_socks = true;
  summary.clearnet_fallback_allowed = false;
  summary.browsing_locked = true;
  summary.external_browsing_allowed = false;
  summary.placeholder_only = true;
  summary.intended_proxy_enforcement = "placeholder_only";

  std::ostringstream endpoint;
  endpoint << summary.socks_host << ':' << summary.socks_port;
  summary.socks_endpoint = endpoint.str();

  summary.proxy_mode = resolve_proxy_mode(summary.tor_readiness_state, summary.reason_code);

  std::ostringstream proxy_flag;
  proxy_flag << "--proxy-server=socks5://" << summary.socks_endpoint;
  summary.intended_proxy_server_flag = proxy_flag.str();
  summary.intended_host_resolver_rules = "MAP * ~NOTFOUND , EXCLUDE localhost";

  summary = apply_tor_supervision_scaffold_defaults(std::move(summary));
  summary = apply_tor_detection_scaffold_defaults(std::move(summary));
  summary = apply_tor_bootstrap_readiness_scaffold_defaults(std::move(summary));
  return apply_cef_tor_proxy_settings_scaffold_defaults(std::move(summary));
}

CefTorProxySettingsSummary apply_tor_supervision_scaffold_defaults(
    CefTorProxySettingsSummary summary) {
  summary.tor_supervision_enabled = "scaffold_only";
  summary.tor_launch_in_normal_validation = false;
  summary.tor_binary_bundled = false;
  summary.tor_bootstrap_verified = false;
  summary.browsing_locked_until_tor_ready = true;
  summary.clearnet_fallback_allowed = false;
  summary.external_browsing_allowed = false;
  summary.browsing_locked = true;
  summary.tor_supervision_state = "not_configured";
  summary.placeholder_only = true;
  summary.intended_proxy_enforcement = "placeholder_only";
  return summary;
}

CefTorProxySettingsSummary apply_tor_detection_scaffold_defaults(
    CefTorProxySettingsSummary summary) {
  summary.tor_detection_mode = "passive_only";
  summary.tor_detection_launches_process = false;
  summary.tor_detection_makes_network_calls = false;
  summary.tor_browsing_enabled = false;
  summary.tor_socks_endpoint_configured = true;

  bool env_configured = false;
  if (const char* binary = env_or_null("LTOR_TOR_BINARY")) {
    summary.tor_binary_configured = true;
    env_configured = true;
    if (regular_file_exists(binary)) {
      summary.tor_binary_path_label = "detected";
      summary.tor_binary_detected = true;
      summary.tor_supervision_state = "tor_config_detected";
    } else {
      summary.tor_binary_path_label = "configured_missing";
      summary.tor_supervision_state = "tor_binary_missing";
    }
  } else {
    summary.tor_binary_configured = false;
    summary.tor_binary_path_label = "not_configured";
    summary.tor_binary_detected = false;
  }

  if (env_or_null("LTOR_TOR_SOCKS_HOST") != nullptr) {
    summary.socks_host = env_or_null("LTOR_TOR_SOCKS_HOST");
    env_configured = true;
  }
  if (const char* socks_port = env_or_null("LTOR_TOR_SOCKS_PORT")) {
    summary.socks_port = std::atoi(socks_port);
    env_configured = true;
  }
  if (env_or_null("LTOR_TOR_CONTROL_PORT") != nullptr) {
    summary.tor_control_port_configured = true;
    env_configured = true;
  } else {
    summary.tor_control_port_configured = false;
  }

  summary.tor_config_source = env_configured ? "env" : "default_policy";

  std::ostringstream endpoint;
  endpoint << summary.socks_host << ':' << summary.socks_port;
  summary.socks_endpoint = endpoint.str();

  return summary;
}

CefTorProxySettingsSummary apply_tor_bootstrap_readiness_scaffold_defaults(
    CefTorProxySettingsSummary summary) {
  summary.tor_bootstrap_check_mode = "scaffold_only";
  summary.tor_control_connection_attempted = false;
  summary.tor_control_auth_attempted = false;
  summary.tor_bootstrap_verified = false;
  summary.tor_browsing_unlocked_by_bootstrap = false;
  summary.browsing_locked_until_tor_ready = true;
  summary.external_browsing_allowed = false;
  summary.clearnet_fallback_allowed = false;
  summary.browsing_locked = true;

  if (!summary.tor_control_port_configured) {
    if (summary.tor_binary_configured) {
      summary.tor_bootstrap_status_label = "control_port_not_configured";
      summary.tor_bootstrap_percent_label = "not_checked";
    } else {
      summary.tor_bootstrap_status_label = "bootstrap_not_checked";
      summary.tor_bootstrap_percent_label = "not_checked";
    }
  } else {
    summary.tor_bootstrap_status_label = "control_connection_deferred";
    summary.tor_bootstrap_percent_label = "unknown";
  }

  return summary;
}

CefTorProxySettingsSummary apply_cef_tor_proxy_settings_scaffold_defaults(
    CefTorProxySettingsSummary summary) {
  summary.cef_proxy_mode = cef_tor_proxy_mode_label(summary.proxy_mode);
  summary.cef_proxy_scheme = "socks5";
  summary.cef_proxy_host_label = summary.socks_host.empty() ? "127.0.0.1" : summary.socks_host;
  summary.cef_proxy_port_label =
      summary.socks_port > 0 ? std::to_string(summary.socks_port) : "9050";
  summary.cef_proxy_dns_mode = "socks5_remote_dns_required";
  summary.cef_proxy_bypass_list_policy = "no_bypass_planned";
  summary.cef_proxy_applied_to_command_line = false;
  summary.cef_proxy_enforcement_enabled = false;
  summary.cef_proxy_requires_tor_bootstrap = true;
  summary.cef_proxy_waits_for_tor_ready = true;
  summary.cef_external_browsing_unlocked = false;
  summary.proxy_bypass_list.clear();
  summary.dns_over_socks = true;
  summary.external_browsing_allowed = false;
  summary.browsing_locked = true;
  summary.placeholder_only = true;
  summary.intended_proxy_enforcement = "placeholder_only";

  std::ostringstream endpoint;
  endpoint << summary.cef_proxy_host_label << ':' << summary.cef_proxy_port_label;
  summary.socks_endpoint = endpoint.str();

  std::ostringstream proxy_flag;
  proxy_flag << "--proxy-server=socks5://" << summary.socks_endpoint;
  summary.intended_proxy_server_flag = proxy_flag.str();
  summary.intended_host_resolver_rules = "MAP * ~NOTFOUND , EXCLUDE localhost";

  return summary;
}

void print_tor_proxy_settings_report(std::ostream& output,
                                     const CefTorProxySettingsSummary& summary) {
  output << "\n== CEF Tor proxy settings (scaffold) ==\n";
  output << "  proxy_mode: " << cef_tor_proxy_mode_label(summary.proxy_mode) << '\n';
  output << "  reason_code: " << summary.reason_code << '\n';
  output << "  source: " << summary.source << '\n';
  output << "  clearnet_fallback_allowed: "
         << (summary.clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  proxy_bypass_list: "
         << (summary.proxy_bypass_list.empty() ? "(empty)" : "non-empty") << '\n';
  output << "  dns_over_socks: " << (summary.dns_over_socks ? "true" : "false") << '\n';
  output << "  socks_host: " << summary.socks_host << '\n';
  output << "  socks_port: " << summary.socks_port << '\n';
  output << "  socks_endpoint: " << summary.socks_endpoint << '\n';
  output << "  tor_readiness_state: " << summary.tor_readiness_state << '\n';
  output << "  tor_can_browse (placeholder): "
         << (summary.tor_can_browse ? "true" : "false") << '\n';
  output << "  browsing_locked: " << (summary.browsing_locked ? "true" : "false") << '\n';
  output << "  external_browsing_allowed: "
         << (summary.external_browsing_allowed ? "true" : "false") << '\n';
  output << "  tor_supervision_state: " << summary.tor_supervision_state << '\n';
  output << "  tor_supervision_enabled: " << summary.tor_supervision_enabled << '\n';
  output << "  tor_launch_in_normal_validation: "
         << (summary.tor_launch_in_normal_validation ? "true" : "false") << '\n';
  output << "  tor_binary_bundled: " << (summary.tor_binary_bundled ? "true" : "false") << '\n';
  output << "  tor_bootstrap_verified: "
         << (summary.tor_bootstrap_verified ? "true" : "false") << '\n';
  output << "  browsing_locked_until_tor_ready: "
         << (summary.browsing_locked_until_tor_ready ? "true" : "false") << '\n';
  output << "  tor_binary_configured: "
         << (summary.tor_binary_configured ? "true" : "false") << '\n';
  output << "  tor_binary_path_label: " << summary.tor_binary_path_label << '\n';
  output << "  tor_binary_detected: " << (summary.tor_binary_detected ? "true" : "false") << '\n';
  output << "  tor_config_source: " << summary.tor_config_source << '\n';
  output << "  tor_socks_endpoint_configured: "
         << (summary.tor_socks_endpoint_configured ? "true" : "false") << '\n';
  output << "  tor_control_port_configured: "
         << (summary.tor_control_port_configured ? "true" : "false") << '\n';
  output << "  tor_detection_mode: " << summary.tor_detection_mode << '\n';
  output << "  tor_detection_launches_process: "
         << (summary.tor_detection_launches_process ? "true" : "false") << '\n';
  output << "  tor_detection_makes_network_calls: "
         << (summary.tor_detection_makes_network_calls ? "true" : "false") << '\n';
  output << "  tor_browsing_enabled: " << (summary.tor_browsing_enabled ? "true" : "false") << '\n';
  output << "  tor_bootstrap_check_mode: " << summary.tor_bootstrap_check_mode << '\n';
  output << "  tor_control_connection_attempted: "
         << (summary.tor_control_connection_attempted ? "true" : "false") << '\n';
  output << "  tor_control_auth_attempted: "
         << (summary.tor_control_auth_attempted ? "true" : "false") << '\n';
  output << "  tor_bootstrap_percent_label: " << summary.tor_bootstrap_percent_label << '\n';
  output << "  tor_bootstrap_status_label: " << summary.tor_bootstrap_status_label << '\n';
  output << "  tor_browsing_unlocked_by_bootstrap: "
         << (summary.tor_browsing_unlocked_by_bootstrap ? "true" : "false") << '\n';
  output << "  cef_proxy_mode: " << summary.cef_proxy_mode << '\n';
  output << "  cef_proxy_scheme: " << summary.cef_proxy_scheme << '\n';
  output << "  cef_proxy_host_label: " << summary.cef_proxy_host_label << '\n';
  output << "  cef_proxy_port_label: " << summary.cef_proxy_port_label << '\n';
  output << "  cef_proxy_dns_mode: " << summary.cef_proxy_dns_mode << '\n';
  output << "  cef_proxy_bypass_list_policy: " << summary.cef_proxy_bypass_list_policy
         << '\n';
  output << "  cef_proxy_applied_to_command_line: "
         << (summary.cef_proxy_applied_to_command_line ? "true" : "false") << '\n';
  output << "  cef_proxy_enforcement_enabled: "
         << (summary.cef_proxy_enforcement_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_requires_tor_bootstrap: "
         << (summary.cef_proxy_requires_tor_bootstrap ? "true" : "false") << '\n';
  output << "  cef_proxy_waits_for_tor_ready: "
         << (summary.cef_proxy_waits_for_tor_ready ? "true" : "false") << '\n';
  output << "  cef_external_browsing_unlocked: "
         << (summary.cef_external_browsing_unlocked ? "true" : "false") << '\n';
  output << "  intended_proxy_server_flag: " << summary.intended_proxy_server_flag << '\n';
  output << "  intended_host_resolver_rules: " << summary.intended_host_resolver_rules
         << '\n';
  output << "  intended_proxy_enforcement: " << summary.intended_proxy_enforcement << '\n';
  output << "  Note: proxy flags are not applied until CefInitialize wiring exists.\n";
  output << "  Note: CEF traffic is not routed through Tor yet; proxy enforcement disabled.\n";
  output << "  Note: passive Tor detection does not launch Tor or make network calls.\n";
  output << "  Note: bootstrap readiness is scaffold only; control port not connected.\n";
  output << "  Note: does not guarantee anonymity; runtime leak validation is pending.\n";
}

}  // namespace ltor_cef
