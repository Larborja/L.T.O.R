#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Tor proxy settings lifecycle state for CEF scaffolding (not live enforcement).
enum class CefTorProxySettingsState {
  NotConfigured,
  Planned,
  BlockedUntilTorReady,
  ApplyWhenReady,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Intended CEF proxy mode for Tor routing (planning only; not applied at runtime).
enum class CefTorProxySettingsMode {
  Disabled,
  LocalhostSocks5Planned,
  LocalhostSocks5ApplyWhenReady,
  Unknown,
};

const char* cef_tor_proxy_settings_state_label(CefTorProxySettingsState state);

const char* cef_tor_proxy_settings_mode_label(CefTorProxySettingsMode mode);

/// Locked Tor proxy settings diagnostics (not wired to live CefInitialize proxy flags).
struct CefTorProxySettingsPolicySummary {
  bool cef_tor_proxy_settings_present = true;
  std::string cef_tor_proxy_settings_state = "blocked_until_tor_ready";
  std::string cef_tor_proxy_settings_mode = "localhost_socks5_planned";
  std::string cef_tor_proxy_settings_enforcement_mode = "locked_scaffold";
  bool cef_tor_proxy_settings_planned = true;
  bool cef_tor_proxy_live_apply_enabled = false;
  bool cef_tor_proxy_requires_tor_readiness = true;
  bool cef_tor_proxy_no_clearnet_fallback = true;
  bool cef_tor_proxy_external_browsing_blocked_until_ready = true;
  bool cef_tor_proxy_bypass_list_empty = true;
  bool cef_tor_proxy_dns_leak_warning_present = true;
  std::string cef_tor_proxy_socks_host = "127.0.0.1";
  std::string cef_tor_proxy_socks_port = "9050";
  std::string cef_tor_proxy_scheme = "socks5";
  bool cef_tor_proxy_handler_hook_wired = false;
  std::string intended_proxy_server_flag;
  std::string intended_host_resolver_rules;
  bool placeholder_only = true;
};

/// Result from placeholder Tor proxy settings evaluation.
struct CefTorProxySettingsPlaceholderResult {
  CefTorProxySettingsState state = CefTorProxySettingsState::BlockedUntilTorReady;
  CefTorProxySettingsMode mode = CefTorProxySettingsMode::LocalhostSocks5Planned;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool live_apply_allowed = false;
  bool clearnet_fallback_allowed = false;
  bool bypass_allowed = false;
  bool external_browsing_unlocked = false;
};

CefTorProxySettingsPolicySummary build_cef_tor_proxy_settings_policy_summary();

CefTorProxySettingsPolicySummary apply_cef_tor_proxy_settings_scaffold_defaults(
    CefTorProxySettingsPolicySummary summary);

void print_cef_tor_proxy_settings_policy_report(
    std::ostream& output,
    const CefTorProxySettingsPolicySummary& summary);

/// Documents future CEF Tor proxy wiring without applying flags or connecting to Tor.
class CefTorProxySettingsScaffold {
 public:
  static CefTorProxySettingsPolicySummary locked_defaults();

  /// Returns true when proxy settings remain planned and not live-applied.
  static bool blocks_live_proxy_apply_by_default(
      const CefTorProxySettingsPolicySummary& summary);

  /// Placeholder Tor proxy settings check (always blocked until Tor ready under locked defaults).
  static CefTorProxySettingsPlaceholderResult evaluate_tor_proxy_settings_placeholder(
      const std::string& context_label = "");

  /// Placeholder Tor readiness gate check (always block browsing until ready).
  static CefTorProxySettingsPlaceholderResult evaluate_tor_readiness_gate_placeholder(
      const std::string& context_label = "");

  /// Placeholder no-clearnet-fallback check (always deny clearnet fallback).
  static CefTorProxySettingsPlaceholderResult evaluate_no_clearnet_fallback_placeholder(
      const std::string& context_label = "");

  /// Placeholder proxy bypass check (always deny bypass rules).
  static CefTorProxySettingsPlaceholderResult evaluate_proxy_bypass_placeholder(
      const std::string& context_label = "");
};

}  // namespace ltor_cef
