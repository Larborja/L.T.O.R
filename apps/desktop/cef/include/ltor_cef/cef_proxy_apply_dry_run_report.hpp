#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

enum class CefProxyApplyDryRunReportState {
  NotRequested,
  DryRunOnly,
  BlockedUntilTorReady,
  ReadyLabelOnly,
  ManualValidationRequired,
  Unknown,
};

enum class CefProxyApplyDryRunReportDecision {
  Deny,
  Block,
  ReportOnly,
  AllowApplyOnlyWhenTorReady,
  AllowPrivateAlphaManualOverride,
};

const char* cef_proxy_apply_dry_run_report_state_label(CefProxyApplyDryRunReportState state);

const char* cef_proxy_apply_dry_run_report_decision_label(
    CefProxyApplyDryRunReportDecision decision);

struct CefProxyApplyDryRunReportSummary {
  bool cef_proxy_apply_dry_run_report_present = true;
  std::string cef_proxy_apply_dry_run_report_enforcement_mode = "locked_scaffold";
  bool cef_proxy_apply_dry_run_report_enabled = true;
  bool cef_proxy_apply_dry_run_only = true;
  bool cef_proxy_apply_planned = true;
  bool cef_proxy_apply_performed = false;
  bool cef_proxy_apply_requires_tor_readiness = true;
  std::string cef_proxy_apply_current_state = "dry_run_only";
  std::string cef_proxy_apply_future_mode = "localhost_socks5_planned";
  std::string cef_proxy_apply_future_socks_host = "127.0.0.1";
  std::string cef_proxy_apply_future_socks_port = "9050";
  std::string cef_proxy_apply_future_scheme = "socks5";
  bool cef_proxy_apply_future_bypass_list_empty = true;
  bool cef_proxy_apply_direct_clearnet_fallback_allowed = false;
  bool cef_proxy_apply_unlocks_external_browsing = false;
  bool cef_proxy_apply_network_validation_performed = false;
  bool cef_proxy_apply_dns_leak_warning_present = true;
  bool cef_proxy_apply_manual_validation_required = true;
  std::string intended_proxy_server_flag;
  std::string intended_host_resolver_rules;
  bool cef_proxy_apply_dry_run_report_handler_hook_wired = false;
  bool placeholder_only = true;
};

struct CefProxyApplyDryRunReportPlaceholderResult {
  CefProxyApplyDryRunReportState state = CefProxyApplyDryRunReportState::DryRunOnly;
  CefProxyApplyDryRunReportDecision decision = CefProxyApplyDryRunReportDecision::ReportOnly;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool live_apply_allowed = false;
  bool external_browsing_unlocked = false;
  bool clearnet_fallback_allowed = false;
  bool bypass_allowed = false;
  bool network_validation_performed = false;
};

CefProxyApplyDryRunReportSummary build_cef_proxy_apply_dry_run_report_summary();

CefProxyApplyDryRunReportSummary apply_cef_proxy_apply_dry_run_report_scaffold_defaults(
    CefProxyApplyDryRunReportSummary summary);

void print_cef_proxy_apply_dry_run_report(std::ostream& output,
                                          const CefProxyApplyDryRunReportSummary& summary);

class CefProxyApplyDryRunReportScaffold {
 public:
  static CefProxyApplyDryRunReportSummary locked_defaults();

  static bool is_dry_run_only_and_inert(const CefProxyApplyDryRunReportSummary& summary);

  static CefProxyApplyDryRunReportPlaceholderResult evaluate_cef_proxy_apply_dry_run_report_placeholder(
      const std::string& context_label = "");

  static CefProxyApplyDryRunReportPlaceholderResult evaluate_cef_proxy_apply_planned_settings_placeholder(
      const std::string& context_label = "");

  static CefProxyApplyDryRunReportPlaceholderResult evaluate_cef_proxy_apply_future_bypass_placeholder(
      const std::string& context_label = "");

  static CefProxyApplyDryRunReportPlaceholderResult
  evaluate_cef_proxy_apply_future_external_unlock_placeholder(const std::string& context_label = "");

  static CefProxyApplyDryRunReportPlaceholderResult
  evaluate_cef_proxy_apply_future_network_validation_placeholder(const std::string& context_label = "");
};

}  // namespace ltor_cef
