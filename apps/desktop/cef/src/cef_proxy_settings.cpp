#include "ltor_cef/cef_proxy_settings.hpp"

#include <sstream>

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

  return apply_tor_supervision_scaffold_defaults(std::move(summary));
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
  output << "  intended_proxy_server_flag: " << summary.intended_proxy_server_flag << '\n';
  output << "  intended_host_resolver_rules: " << summary.intended_host_resolver_rules
         << '\n';
  output << "  intended_proxy_enforcement: " << summary.intended_proxy_enforcement << '\n';
  output << "  Note: proxy flags are not applied until CefInitialize wiring exists.\n";
  output << "  Note: does not guarantee anonymity; runtime leak validation is pending.\n";
}

}  // namespace ltor_cef
