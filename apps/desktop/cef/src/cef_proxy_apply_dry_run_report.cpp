#include "ltor_cef/cef_proxy_apply_dry_run_report.hpp"

#include <sstream>

namespace ltor_cef {

const char* cef_proxy_apply_dry_run_report_state_label(CefProxyApplyDryRunReportState state) {
  switch (state) {
    case CefProxyApplyDryRunReportState::NotRequested:
      return "not_requested";
    case CefProxyApplyDryRunReportState::DryRunOnly:
      return "dry_run_only";
    case CefProxyApplyDryRunReportState::BlockedUntilTorReady:
      return "blocked_until_tor_ready";
    case CefProxyApplyDryRunReportState::ReadyLabelOnly:
      return "ready_label_only";
    case CefProxyApplyDryRunReportState::ManualValidationRequired:
      return "manual_validation_required";
    case CefProxyApplyDryRunReportState::Unknown:
      return "unknown";
  }
  return "unknown";
}

const char* cef_proxy_apply_dry_run_report_decision_label(
    CefProxyApplyDryRunReportDecision decision) {
  switch (decision) {
    case CefProxyApplyDryRunReportDecision::Deny:
      return "deny";
    case CefProxyApplyDryRunReportDecision::Block:
      return "block";
    case CefProxyApplyDryRunReportDecision::ReportOnly:
      return "report_only";
    case CefProxyApplyDryRunReportDecision::AllowApplyOnlyWhenTorReady:
      return "allow_apply_only_when_tor_ready";
    case CefProxyApplyDryRunReportDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

CefProxyApplyDryRunReportSummary build_cef_proxy_apply_dry_run_report_summary() {
  return apply_cef_proxy_apply_dry_run_report_scaffold_defaults(
      CefProxyApplyDryRunReportScaffold::locked_defaults());
}

CefProxyApplyDryRunReportSummary apply_cef_proxy_apply_dry_run_report_scaffold_defaults(
    CefProxyApplyDryRunReportSummary summary) {
  summary.cef_proxy_apply_dry_run_report_present = true;
  summary.cef_proxy_apply_dry_run_report_enforcement_mode = "locked_scaffold";
  summary.cef_proxy_apply_dry_run_report_enabled = true;
  summary.cef_proxy_apply_dry_run_only = true;
  summary.cef_proxy_apply_planned = true;
  summary.cef_proxy_apply_performed = false;
  summary.cef_proxy_apply_requires_tor_readiness = true;
  summary.cef_proxy_apply_current_state = "dry_run_only";
  summary.cef_proxy_apply_future_mode = "localhost_socks5_planned";
  summary.cef_proxy_apply_future_socks_host = "127.0.0.1";
  summary.cef_proxy_apply_future_socks_port = "9050";
  summary.cef_proxy_apply_future_scheme = "socks5";
  summary.cef_proxy_apply_future_bypass_list_empty = true;
  summary.cef_proxy_apply_direct_clearnet_fallback_allowed = false;
  summary.cef_proxy_apply_unlocks_external_browsing = false;
  summary.cef_proxy_apply_network_validation_performed = false;
  summary.cef_proxy_apply_dns_leak_warning_present = true;
  summary.cef_proxy_apply_manual_validation_required = true;
  summary.cef_proxy_apply_dry_run_report_handler_hook_wired = false;
  summary.placeholder_only = true;

  std::ostringstream proxy_flag;
  proxy_flag << "--proxy-server=socks5://" << summary.cef_proxy_apply_future_socks_host << ':'
             << summary.cef_proxy_apply_future_socks_port;
  summary.intended_proxy_server_flag = proxy_flag.str();
  summary.intended_host_resolver_rules = "MAP * ~NOTFOUND , EXCLUDE localhost";
  return summary;
}

void print_cef_proxy_apply_dry_run_report(std::ostream& output,
                                          const CefProxyApplyDryRunReportSummary& summary) {
  output << "\n== CEF proxy-apply dry-run report (locked scaffold) ==\n";
  output << "  cef_proxy_apply_dry_run_report_present: "
         << (summary.cef_proxy_apply_dry_run_report_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dry_run_report_enforcement_mode: "
         << summary.cef_proxy_apply_dry_run_report_enforcement_mode << '\n';
  output << "  cef_proxy_apply_dry_run_report_enabled: "
         << (summary.cef_proxy_apply_dry_run_report_enabled ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dry_run_only: "
         << (summary.cef_proxy_apply_dry_run_only ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_planned: "
         << (summary.cef_proxy_apply_planned ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_performed: "
         << (summary.cef_proxy_apply_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_requires_tor_readiness: "
         << (summary.cef_proxy_apply_requires_tor_readiness ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_current_state: " << summary.cef_proxy_apply_current_state << '\n';
  output << "  cef_proxy_apply_future_mode: " << summary.cef_proxy_apply_future_mode << '\n';
  output << "  cef_proxy_apply_future_socks_host: " << summary.cef_proxy_apply_future_socks_host
         << '\n';
  output << "  cef_proxy_apply_future_socks_port: " << summary.cef_proxy_apply_future_socks_port
         << '\n';
  output << "  cef_proxy_apply_future_scheme: " << summary.cef_proxy_apply_future_scheme << '\n';
  output << "  cef_proxy_apply_future_bypass_list_empty: "
         << (summary.cef_proxy_apply_future_bypass_list_empty ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_direct_clearnet_fallback_allowed: "
         << (summary.cef_proxy_apply_direct_clearnet_fallback_allowed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_unlocks_external_browsing: "
         << (summary.cef_proxy_apply_unlocks_external_browsing ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_network_validation_performed: "
         << (summary.cef_proxy_apply_network_validation_performed ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_dns_leak_warning_present: "
         << (summary.cef_proxy_apply_dns_leak_warning_present ? "true" : "false") << '\n';
  output << "  cef_proxy_apply_manual_validation_required: "
         << (summary.cef_proxy_apply_manual_validation_required ? "true" : "false") << '\n';
  output << "  intended_proxy_server_flag: " << summary.intended_proxy_server_flag << '\n';
  output << "  intended_host_resolver_rules: " << summary.intended_host_resolver_rules << '\n';
  output << "  cef_proxy_apply_dry_run_report_handler_hook_wired: "
         << (summary.cef_proxy_apply_dry_run_report_handler_hook_wired ? "true" : "false") << '\n';
  output << "  placeholder_only: " << (summary.placeholder_only ? "true" : "false") << '\n';
  output << "  Note: dry-run report only; live CEF proxy settings are not applied.\n";
  output << "  Note: proxy apply requires Tor readiness; Tor is not ready by default.\n";
  output << "  Note: external browsing is not unlocked by dry-run report.\n";
  output << "  Note: bypass list empty; no clearnet fallback; DNS leak warning documented.\n";
  output << "  Note: does not guarantee anonymity; manual validation required later.\n";
}

CefProxyApplyDryRunReportSummary CefProxyApplyDryRunReportScaffold::locked_defaults() {
  return apply_cef_proxy_apply_dry_run_report_scaffold_defaults(
      CefProxyApplyDryRunReportSummary{});
}

bool CefProxyApplyDryRunReportScaffold::is_dry_run_only_and_inert(
    const CefProxyApplyDryRunReportSummary& summary) {
  return summary.cef_proxy_apply_dry_run_report_present &&
         summary.cef_proxy_apply_dry_run_report_enforcement_mode == "locked_scaffold" &&
         summary.cef_proxy_apply_dry_run_report_enabled && summary.cef_proxy_apply_dry_run_only &&
         summary.cef_proxy_apply_planned && !summary.cef_proxy_apply_performed &&
         summary.cef_proxy_apply_requires_tor_readiness &&
         summary.cef_proxy_apply_future_bypass_list_empty &&
         !summary.cef_proxy_apply_direct_clearnet_fallback_allowed &&
         !summary.cef_proxy_apply_unlocks_external_browsing &&
         !summary.cef_proxy_apply_network_validation_performed &&
         summary.cef_proxy_apply_dns_leak_warning_present &&
         summary.cef_proxy_apply_manual_validation_required &&
         !summary.cef_proxy_apply_dry_run_report_handler_hook_wired;
}

namespace {

CefProxyApplyDryRunReportPlaceholderResult make_report_only_result(
    CefProxyApplyDryRunReportState state,
    const char* reason_code,
    const char* user_safe_message) {
  CefProxyApplyDryRunReportPlaceholderResult result;
  result.state = state;
  result.decision = CefProxyApplyDryRunReportDecision::ReportOnly;
  result.reason_code = reason_code;
  result.user_safe_message = user_safe_message;
  result.placeholder_only = true;
  result.live_apply_allowed = false;
  result.external_browsing_unlocked = false;
  result.clearnet_fallback_allowed = false;
  result.bypass_allowed = false;
  result.network_validation_performed = false;
  return result;
}

}  // namespace

CefProxyApplyDryRunReportPlaceholderResult
CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_dry_run_report_placeholder(
    const std::string& /*context_label*/) {
  return make_report_only_result(
      CefProxyApplyDryRunReportState::DryRunOnly,
      "cef_proxy_apply_dry_run_report_only",
      "CEF proxy-apply dry-run report is scaffold-only; live proxy settings are not applied.");
}

CefProxyApplyDryRunReportPlaceholderResult
CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_planned_settings_placeholder(
    const std::string& /*context_label*/) {
  return make_report_only_result(
      CefProxyApplyDryRunReportState::DryRunOnly,
      "cef_proxy_apply_planned_settings_reported",
      "Dry-run report shows planned future CEF Tor SOCKS proxy settings only.");
}

CefProxyApplyDryRunReportPlaceholderResult
CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_future_bypass_placeholder(
    const std::string& /*context_label*/) {
  return make_report_only_result(
      CefProxyApplyDryRunReportState::BlockedUntilTorReady,
      "cef_proxy_apply_future_bypass_denied",
      "Future proxy bypass list remains empty; no proxy bypass rules.");
}

CefProxyApplyDryRunReportPlaceholderResult
CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_future_external_unlock_placeholder(
    const std::string& /*context_label*/) {
  return make_report_only_result(
      CefProxyApplyDryRunReportState::BlockedUntilTorReady,
      "cef_proxy_apply_dry_run_external_browsing_locked",
      "Dry-run report does not unlock external browsing.");
}

CefProxyApplyDryRunReportPlaceholderResult
CefProxyApplyDryRunReportScaffold::evaluate_cef_proxy_apply_future_network_validation_placeholder(
    const std::string& /*context_label*/) {
  return make_report_only_result(
      CefProxyApplyDryRunReportState::ManualValidationRequired,
      "cef_proxy_apply_dry_run_network_validation_deferred",
      "No DNS/network/leak validation is performed by the dry-run report.");
}

}  // namespace ltor_cef
