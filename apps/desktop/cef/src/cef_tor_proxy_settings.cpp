#include "ltor_cef/cef_tor_proxy_settings.hpp"

#include <sstream>

namespace ltor_cef {

const char* cef_tor_proxy_settings_state_label(CefTorProxySettingsState state) {
  switch (state) {
    case CefTorProxySettingsState::NotConfigured:
      return "not_configured";
    case CefTorProxySettingsState::Planned:
      return "planned";
    case CefTorProxySettingsState::BlockedUntilTorReady:
      return "blocked_until_tor_ready";
    case CefTorProxySettingsState::ApplyWhenReady:
      return "apply_when_ready";
    case CefTorProxySettingsState::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_tor_proxy_settings_mode_label(CefTorProxySettingsMode mode) {
  switch (mode) {
    case CefTorProxySettingsMode::Disabled:
      return "disabled";
    case CefTorProxySettingsMode::LocalhostSocks5Planned:
      return "localhost_socks5_planned";
    case CefTorProxySettingsMode::LocalhostSocks5ApplyWhenReady:
      return "localhost_socks5_apply_when_ready";
    case CefTorProxySettingsMode::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefTorProxySettingsPolicySummary build_cef_tor_proxy_settings_policy_summary() {
  return apply_cef_tor_proxy_settings_scaffold_defaults(
      CefTorProxySettingsScaffold::locked_defaults());
}

CefTorProxySettingsPolicySummary apply_cef_tor_proxy_settings_scaffold_defaults(
    CefTorProxySettingsPolicySummary summary) {
  summary.cef_tor_proxy_settings_present = true;
  summary.cef_tor_proxy_settings_state = "blocked_until_tor_ready";
  summary.cef_tor_proxy_settings_mode = "localhost_socks5_planned";
  summary.cef_tor_proxy_settings_enforcement_mode = "locked_scaffold";
  summary.cef_tor_proxy_settings_planned = true;
  summary.cef_tor_proxy_live_apply_enabled = false;
  summary.cef_tor_proxy_requires_tor_readiness = true;
  summary.cef_tor_proxy_no_clearnet_fallback = true;
  summary.cef_tor_proxy_external_browsing_blocked_until_ready = true;
  summary.cef_tor_proxy_bypass_list_empty = true;
  summary.cef_tor_proxy_dns_leak_warning_present = true;
  summary.cef_tor_proxy_socks_host = "127.0.0.1";
  summary.cef_tor_proxy_socks_port = "9050";
  summary.cef_tor_proxy_scheme = "socks5";
  summary.cef_tor_proxy_handler_hook_wired = false;
  summary.placeholder_only = true;

  std::ostringstream endpoint;
  endpoint << summary.cef_tor_proxy_socks_host << ':' << summary.cef_tor_proxy_socks_port;
  std::ostringstream proxy_flag;
  proxy_flag << "--proxy-server=socks5://" << endpoint.str();
  summary.intended_proxy_server_flag = proxy_flag.str();
  summary.intended_host_resolver_rules = "MAP * ~NOTFOUND , EXCLUDE localhost";

  return summary;
}

void print_cef_tor_proxy_settings_policy_report(
    std::ostream& output,
    const CefTorProxySettingsPolicySummary& summary) {
  output << "\n== CEF Tor proxy settings policy (locked scaffold) ==\n";
  output << "  cef_tor_proxy_settings_present: "
         << (summary.cef_tor_proxy_settings_present ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_settings_state: " << summary.cef_tor_proxy_settings_state << '\n';
  output << "  cef_tor_proxy_settings_mode: " << summary.cef_tor_proxy_settings_mode << '\n';
  output << "  cef_tor_proxy_settings_enforcement_mode: "
         << summary.cef_tor_proxy_settings_enforcement_mode << '\n';
  output << "  cef_tor_proxy_settings_planned: "
         << (summary.cef_tor_proxy_settings_planned ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_live_apply_enabled: "
         << (summary.cef_tor_proxy_live_apply_enabled ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_requires_tor_readiness: "
         << (summary.cef_tor_proxy_requires_tor_readiness ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_no_clearnet_fallback: "
         << (summary.cef_tor_proxy_no_clearnet_fallback ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_external_browsing_blocked_until_ready: "
         << (summary.cef_tor_proxy_external_browsing_blocked_until_ready ? "true" : "false")
         << '\n';
  output << "  cef_tor_proxy_bypass_list_empty: "
         << (summary.cef_tor_proxy_bypass_list_empty ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_dns_leak_warning_present: "
         << (summary.cef_tor_proxy_dns_leak_warning_present ? "true" : "false") << '\n';
  output << "  cef_tor_proxy_socks_host: " << summary.cef_tor_proxy_socks_host << '\n';
  output << "  cef_tor_proxy_socks_port: " << summary.cef_tor_proxy_socks_port << '\n';
  output << "  cef_tor_proxy_scheme: " << summary.cef_tor_proxy_scheme << '\n';
  output << "  cef_tor_proxy_handler_hook_wired: "
         << (summary.cef_tor_proxy_handler_hook_wired ? "true" : "false") << '\n';
  output << "  intended_proxy_server_flag: " << summary.intended_proxy_server_flag << '\n';
  output << "  intended_host_resolver_rules: " << summary.intended_host_resolver_rules << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: Tor proxy settings are planned but not live-applied.\n";
  output << "  Note: Tor is not launched and no connection to Tor is attempted.\n";
  output << "  Note: external browsing remains blocked until Tor readiness is verified.\n";
  output << "  Note: no clearnet fallback; proxy bypass list remains empty.\n";
  output << "  Note: DNS leak risk must be manually validated later.\n";
  output << "  Note: does not guarantee anonymity; not production ready.\n";
}

CefTorProxySettingsPolicySummary CefTorProxySettingsScaffold::locked_defaults() {
  return apply_cef_tor_proxy_settings_scaffold_defaults(CefTorProxySettingsPolicySummary{});
}

bool CefTorProxySettingsScaffold::blocks_live_proxy_apply_by_default(
    const CefTorProxySettingsPolicySummary& summary) {
  return summary.cef_tor_proxy_settings_present &&
         summary.cef_tor_proxy_settings_enforcement_mode == "locked_scaffold" &&
         !summary.cef_tor_proxy_live_apply_enabled && !summary.cef_tor_proxy_handler_hook_wired &&
         summary.cef_tor_proxy_external_browsing_blocked_until_ready &&
         summary.cef_tor_proxy_no_clearnet_fallback && summary.cef_tor_proxy_bypass_list_empty;
}

namespace {

CefTorProxySettingsPlaceholderResult make_blocked_result(
    CefTorProxySettingsState state,
    CefTorProxySettingsMode mode,
    const char* reason_code,
    const char* user_safe_message) {
  CefTorProxySettingsPlaceholderResult result;
  result.state = state;
  result.mode = mode;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.live_apply_allowed = false;
  result.clearnet_fallback_allowed = false;
  result.bypass_allowed = false;
  result.external_browsing_unlocked = false;
  return result;
}

}  // namespace

CefTorProxySettingsPlaceholderResult
CefTorProxySettingsScaffold::evaluate_tor_proxy_settings_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorProxySettingsState::BlockedUntilTorReady,
      CefTorProxySettingsMode::LocalhostSocks5Planned,
      "tor_proxy_settings_not_live_applied",
      "CEF Tor proxy settings are planned but not live-applied in this private-alpha scaffold.");
}

CefTorProxySettingsPlaceholderResult
CefTorProxySettingsScaffold::evaluate_tor_readiness_gate_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorProxySettingsState::BlockedUntilTorReady,
      CefTorProxySettingsMode::LocalhostSocks5Planned,
      "tor_readiness_required",
      "External browsing remains blocked until Tor readiness is verified.");
}

CefTorProxySettingsPlaceholderResult
CefTorProxySettingsScaffold::evaluate_no_clearnet_fallback_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorProxySettingsState::BlockedUntilTorReady,
      CefTorProxySettingsMode::LocalhostSocks5Planned,
      "no_clearnet_fallback",
      "Direct clearnet fallback is denied by Tor proxy settings policy.");
}

CefTorProxySettingsPlaceholderResult CefTorProxySettingsScaffold::evaluate_proxy_bypass_placeholder(
    const std::string& /*context_label*/) {
  return make_blocked_result(
      CefTorProxySettingsState::BlockedUntilTorReady,
      CefTorProxySettingsMode::LocalhostSocks5Planned,
      "proxy_bypass_denied",
      "Proxy bypass rules for external traffic are denied by Tor proxy settings policy.");
}

}  // namespace ltor_cef
