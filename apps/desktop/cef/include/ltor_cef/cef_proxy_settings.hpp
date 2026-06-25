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
  std::string reason_code = "proxy_not_configured";
  std::string intended_proxy_server_flag;
  std::string intended_host_resolver_rules;
  std::string intended_proxy_enforcement = "placeholder_only";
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

void print_tor_proxy_settings_report(std::ostream& output,
                                     const CefTorProxySettingsSummary& summary);

}  // namespace ltor_cef
