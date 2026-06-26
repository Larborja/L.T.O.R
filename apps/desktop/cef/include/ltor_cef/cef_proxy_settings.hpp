#pragma once

#include <iosfwd>
#include <string>
#include <vector>

namespace ltor_cef {

/// Planned proxy lifecycle for local CEF builds (not active until runtime wiring exists).
enum class CefTorProxyMode {
  Disabled,
  TorSocksPlanned,
  TorSocksConfigured,
  TorSocksReady,
  Unavailable,
};

const char* cef_tor_proxy_mode_label(CefTorProxyMode mode);

/// Resolved Tor SOCKS proxy settings for future Chromium/CEF wiring (scaffold only).
struct CefTorProxySettingsSummary {
  CefTorProxyMode proxy_mode = CefTorProxyMode::TorSocksPlanned;
  std::string socks_host = "127.0.0.1";
  int socks_port = 9050;
  std::string socks_endpoint;
  bool dns_over_socks = true;
  bool clearnet_fallback_allowed = false;
  std::vector<std::string> proxy_bypass_list;
  std::string source = "default";
  std::string tor_readiness_state = "not_configured";
  bool tor_can_browse = false;
  bool browsing_locked = true;
  bool external_browsing_allowed = false;
  bool placeholder_only = true;
  std::string tor_supervision_state = "not_configured";
  std::string tor_supervision_enabled = "scaffold_only";
  bool tor_launch_in_normal_validation = false;
  bool tor_binary_bundled = false;
  bool tor_bootstrap_verified = false;
  bool browsing_locked_until_tor_ready = true;
  bool tor_binary_configured = false;
  std::string tor_binary_path_label = "not_configured";
  bool tor_binary_detected = false;
  std::string tor_config_source = "default_policy";
  bool tor_socks_endpoint_configured = true;
  bool tor_control_port_configured = false;
  std::string tor_detection_mode = "passive_only";
  bool tor_detection_launches_process = false;
  bool tor_detection_makes_network_calls = false;
  bool tor_browsing_enabled = false;
  std::string tor_bootstrap_check_mode = "scaffold_only";
  bool tor_control_connection_attempted = false;
  bool tor_control_auth_attempted = false;
  std::string tor_bootstrap_percent_label = "not_checked";
  std::string tor_bootstrap_status_label = "bootstrap_not_checked";
  bool tor_browsing_unlocked_by_bootstrap = false;
  std::string reason_code = "proxy_not_configured";
  std::string intended_proxy_server_flag;
  std::string intended_host_resolver_rules;
  std::string intended_proxy_enforcement = "placeholder_only";
  std::string cef_proxy_mode = "tor_socks_planned";
  std::string cef_proxy_scheme = "socks5";
  std::string cef_proxy_host_label = "127.0.0.1";
  std::string cef_proxy_port_label = "9050";
  std::string cef_proxy_dns_mode = "socks5_remote_dns_required";
  std::string cef_proxy_bypass_list_policy = "no_bypass_planned";
  bool cef_proxy_applied_to_command_line = false;
  bool cef_proxy_enforcement_enabled = false;
  bool cef_proxy_requires_tor_bootstrap = true;
  bool cef_proxy_waits_for_tor_ready = true;
  bool cef_external_browsing_unlocked = false;
};

struct CefTorProxyBuildInput {
  std::string socks_host = "127.0.0.1";
  int socks_port = 9050;
  std::string source = "default";
  std::string tor_readiness_state = "not_configured";
  bool tor_can_browse = false;
};

CefTorProxySettingsSummary build_tor_proxy_settings_summary(
    const CefTorProxyBuildInput& input);

/// Default Tor supervision scaffold diagnostics (planning only; no Tor spawn).
CefTorProxySettingsSummary apply_tor_supervision_scaffold_defaults(
    CefTorProxySettingsSummary summary);

/// Passive Tor binary/config detection defaults (env/filesystem only; no spawn/network).
CefTorProxySettingsSummary apply_tor_detection_scaffold_defaults(
    CefTorProxySettingsSummary summary);

/// Tor bootstrap readiness scaffold defaults (no control port connection).
CefTorProxySettingsSummary apply_tor_bootstrap_readiness_scaffold_defaults(
    CefTorProxySettingsSummary summary);

/// CEF Tor SOCKS proxy command-line planning defaults (not applied at runtime).
CefTorProxySettingsSummary apply_cef_tor_proxy_settings_scaffold_defaults(
    CefTorProxySettingsSummary summary);

void print_tor_proxy_settings_report(std::ostream& output,
                                     const CefTorProxySettingsSummary& summary);

}  // namespace ltor_cef
