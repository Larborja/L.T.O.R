#include "ltor_desktop/browser_shell.hpp"

#include "ltor_desktop/cef_policy_enforcement.hpp"
#include "ltor_desktop/cef_hook_interfaces.hpp"
#include "ltor_desktop/download_bridge.hpp"

#include <cstdlib>
#include <iostream>
#include <utility>

namespace ltor_desktop {

BrowserShell::BrowserShell(AppConfig config)
    : config_(std::move(config)),
      initialized_(false),
      window_created_(false),
      new_identity_wipe_in_progress_(false) {}

int BrowserShell::run() {
  print_policy_summary();
  print_tor_status_summary();
  print_enforcement_state_summary();
  print_action_gate_summary();
  print_cef_hook_interface_summary();
  print_cef_policy_enforcement_summary();

  if (!is_safe_default_policy(config_)) {
    std::cerr << "Refusing to start with an unsafe default browser policy.\n";
    return 2;
  }

  if (!initialize()) {
    return 3;
  }

  if (!create_window()) {
    shutdown();
    return 4;
  }

  if (const char* trigger = std::getenv("LTOR_TRIGGER_NEW_IDENTITY")) {
    if (trigger[0] == '1') {
      request_new_identity_placeholder();
    }
  }

  if (const char* download_url = std::getenv("LTOR_TRIGGER_DOWNLOAD")) {
    request_download_placeholder(download_url);
  }

  if (!navigate(config_.default_url)) {
    shutdown();
    return 5;
  }

  shutdown();
  return 0;
}

bool BrowserShell::initialize() {
  std::cout << "Initializing browser shell lifecycle...\n";

  if (config_.cef_sdk_configured) {
    std::cout << "CEF SDK path configured: " << config_.cef_root << '\n';
    std::cout << "CEF initialization placeholder: real CefInitialize wiring is not implemented yet.\n";
  } else {
    std::cout << "CEF SDK path not configured. Running placeholder shell without Chromium.\n";
  }

  // Security-sensitive future work: this step must start or connect to Tor,
  // wait for bootstrap, and configure Chromium before any navigation occurs.
  const auto& tor = config_.tor_status_summary;
  if (!tor.can_browse) {
    std::cout << "Browsing locked: " << tor.user_safe_message << '\n';
    std::cout << "Tor status: " << tor_status_display_label(tor) << '\n';
    std::cout << "Tor is not running in this placeholder build.\n";
  }

  initialized_ = true;
  return true;
}

bool BrowserShell::create_window() {
  if (!initialized_) {
    std::cerr << "Cannot create browser window before initialization.\n";
    return false;
  }

  // Placeholder: future Linux builds should create the native window and bind
  // a CEF browser view. macOS development builds can keep the same lifecycle.
  std::cout << "Browser window creation placeholder.\n";
  std::cout << "UI entry point planned: " << config_.ui_entry_point << '\n';
  window_created_ = true;
  return true;
}

bool BrowserShell::navigate(const std::string& url) {
  if (!window_created_) {
    std::cerr << "Cannot navigate before browser window creation.\n";
    return false;
  }

  const NavigationEvaluationInput input{
      config_.tor_status_summary.can_browse,
      new_identity_wipe_in_progress_,
  };
  const auto decision = evaluate_navigation_policy(url, input);

  std::cout << "Navigation policy decision: " << decision.decision << '\n';
  if (!decision.block_reason.empty()) {
    std::cout << "Navigation block reason: " << decision.block_reason << '\n';
  }
  std::cout << "Navigation message: " << decision.user_safe_message << '\n';

  if (!navigation_is_permitted(decision) && decision.decision != "defer") {
    std::cerr << decision.user_safe_message << '\n';
    return false;
  }

  if (decision.decision == "defer") {
    std::cout << "Navigation deferred by policy placeholder.\n";
    return false;
  }

  if (is_likely_download_url(url)) {
    return request_download_placeholder(url);
  }

  // Placeholder: navigation must remain blocked until CEF proxy enforcement is implemented.
  std::cout << "Navigation placeholder requested for: " << url << '\n';
  std::cout << "Real page loading is disabled in this build.\n";
  return true;
}

bool BrowserShell::request_download_placeholder(const std::string& url) {
  const DownloadEvaluationInput input{
      config_.tor_status_summary.can_browse,
      new_identity_wipe_in_progress_,
  };
  const auto decision = evaluate_download_policy(url, input);

  std::cout << "Download policy decision: " << decision.decision << '\n';
  std::cout << "Download risk level: " << decision.risk_level << '\n';
  std::cout << "Download resume mode: " << decision.resume_mode << '\n';
  std::cout << "Metadata persistence allowed: "
            << bool_label(decision.metadata_persistence_allowed) << '\n';
  std::cout << "Wipe on New Identity: " << bool_label(decision.wipe_on_new_identity) << '\n';
  std::cout << "Download message: " << decision.user_safe_message << '\n';
  std::cout << "Download placeholder: no files were written in this build.\n";

  if (!download_is_permitted(decision)
      && decision.decision != "defer_until_tor_ready"
      && decision.decision != "require_user_confirmation") {
    std::cerr << decision.user_safe_message << '\n';
    return false;
  }

  if (decision.decision == "defer_until_tor_ready") {
    std::cout << "Download deferred until Tor is ready.\n";
    return false;
  }

  if (decision.decision == "require_user_confirmation") {
    std::cout << "Download requires future user confirmation placeholder.\n";
    return false;
  }

  return true;
}

bool BrowserShell::request_new_identity_placeholder() {
  const auto& summary = config_.new_identity_summary;

  if (!summary.request_allowed) {
    std::cerr << "New Identity is not allowed in the current session state.\n";
    return false;
  }

  if (new_identity_wipe_in_progress_) {
    std::cerr << "New Identity is already in progress.\n";
    return false;
  }

  print_new_identity_plan();

  new_identity_wipe_in_progress_ = true;
  std::cout << "New Identity wipe placeholder started. Navigation is blocked.\n";

  if (summary.placeholder_only) {
    std::cout << "No real storage deletion or Tor circuit rotation occurred in this build.\n";
  }

  new_identity_wipe_in_progress_ = false;
  std::cout << "New Identity wipe placeholder completed. Session returned to ready state.\n";
  return true;
}

void BrowserShell::shutdown() {
  // Placeholder: future shutdown must close CEF, clear session state, wipe the
  // ephemeral profile, and stop app-managed Tor if this app started it.
  std::cout << "Shutdown lifecycle placeholder.\n";
  window_created_ = false;
  initialized_ = false;
  new_identity_wipe_in_progress_ = false;
}

void BrowserShell::print_policy_summary() const {
  const auto& summary = config_.policy_summary;

  std::cout << config_.app_name << " desktop shell " << config_.version << '\n';
  std::cout << "Target: Linux desktop first; macOS development compatible where practical.\n";
  std::cout << "Policy bridge source: "
            << (summary.loaded_from_bridge ? "policy_summary.json" : "cpp_fallback_defaults")
            << '\n';
  std::cout << "Bridge mode: " << summary.bridge_mode << '\n';
  std::cout << "Security level: " << summary.security_level << '\n';
  std::cout << "Tor required: " << bool_label(summary.tor_required) << '\n';
  std::cout << "Clear-net fallback allowed: "
            << bool_label(summary.clearnet_fallback_allowed) << '\n';
  std::cout << "Persist history: " << bool_label(config_.persist_history) << '\n';
  std::cout << "Persist cookies: " << bool_label(config_.persist_cookies) << '\n';
  std::cout << "Persist cache: " << bool_label(config_.persist_cache) << '\n';
  std::cout << "WebRTC enabled: " << bool_label(summary.webrtc_enabled) << '\n';
  std::cout << "Tracker blocking enabled: "
            << bool_label(summary.tracker_blocking_enabled) << '\n';
  std::cout << "Site isolation enabled: "
            << bool_label(summary.site_isolation_enabled) << '\n';
  std::cout << "Fingerprint protection level: "
            << summary.fingerprint_protection_level << '\n';
  std::cout << "Tor SOCKS proxy: " << summary.tor_socks_host << ':'
            << summary.tor_socks_port << '\n';
  std::cout << "Telemetry enabled: " << bool_label(summary.telemetry_enabled) << '\n';
  std::cout << "Extensions enabled: " << bool_label(summary.extensions_enabled) << '\n';
  std::cout << "Wipe on close: " << bool_label(summary.wipe_on_close) << '\n';
  std::cout << "Privacy note: " << summary.privacy_disclaimer << '\n';
  std::cout << "CEF runtime enforcement: placeholder only\n";
}

void BrowserShell::print_tor_status_summary() const {
  const auto& tor = config_.tor_status_summary;

  std::cout << "Tor status bridge source: "
            << (tor.loaded_from_bridge ? "tor_status.json" : "cpp_fallback_defaults")
            << '\n';
  std::cout << "Tor status: " << tor_status_display_label(tor) << '\n';
  std::cout << "Tor bootstrap: " << static_cast<int>(tor.bootstrap_percent) << "% ("
            << tor.bootstrap_phase << ")\n";
  std::cout << "Tor SOCKS proxy: " << tor.socks_host << ':' << tor.socks_port << '\n';
  std::cout << "Can browse: " << bool_label(tor.can_browse) << '\n';
  if (!tor.error_message.empty()) {
    std::cout << "Tor error: " << tor.error_message << '\n';
  }
  std::cout << "Tor message: " << tor.user_safe_message << '\n';
  if (!tor.can_browse) {
    std::cout << "Browsing locked until Tor is ready.\n";
  }
}

void BrowserShell::print_enforcement_state_summary() const {
  const auto& enforcement = config_.enforcement_state_summary;

  std::cout << "Enforcement state bridge source: "
            << (enforcement.loaded_from_bridge ? "enforcement_state.json"
                                               : "cpp_fallback_defaults")
            << '\n';
  std::cout << "Enforcement state: "
            << enforcement_state_display_label(enforcement) << '\n';
  std::cout << "Policy loaded: " << bool_label(enforcement.policy_loaded) << '\n';
  std::cout << "Can browse: " << bool_label(enforcement.can_browse) << '\n';
  std::cout << "Can navigate: " << bool_label(enforcement.can_navigate) << '\n';
  std::cout << "Can download: " << bool_label(enforcement.can_download) << '\n';
  std::cout << "New Identity allowed: "
            << bool_label(enforcement.new_identity_allowed) << '\n';
  std::cout << "Shutdown allowed: " << bool_label(enforcement.shutdown_allowed) << '\n';
  if (!enforcement.failure_message.empty()) {
    std::cout << "Enforcement failure: " << enforcement.failure_message << '\n';
  }
  std::cout << "Enforcement message: " << enforcement.user_safe_message << '\n';
  if (enforcement.placeholder_only) {
    std::cout << "Native enforcement coordination: placeholder only (CEF hooks not active).\n";
  }
}

void BrowserShell::print_action_gate_summary() const {
  const auto& gate = config_.action_gate_summary;

  std::cout << "Action gate bridge source: "
            << (gate.loaded_from_bridge ? "action_gate_summary.json"
                                        : "cpp_fallback_defaults")
            << '\n';
  std::cout << "Sample navigation (HTTPS): " << gate.sample_navigation_https_decision
            << " (" << gate.sample_navigation_https_reason << ")\n";
  std::cout << "Sample navigation (file URL): " << gate.sample_navigation_file_decision
            << " (" << gate.sample_navigation_file_reason << ")\n";
  std::cout << "Sample download: " << gate.sample_download_decision << " ("
            << gate.sample_download_reason << ")\n";
  std::cout << "Sample New Identity: " << gate.sample_new_identity_decision << '\n';
  std::cout << "Sample shutdown: " << gate.sample_shutdown_decision << '\n';
  std::cout << "Sample policy reload: " << gate.sample_policy_reload_decision << '\n';
  if (gate.placeholder_only) {
    std::cout << "Action gate adapter: placeholder only (CEF hooks not active).\n";
  }
}

void BrowserShell::print_cef_hook_interface_summary() const {
  ltor_desktop::print_cef_hook_interface_summary(std::cout, config_.action_gate_summary);
}

void BrowserShell::print_cef_policy_enforcement_summary() const {
  const auto plan = build_cef_policy_enforcement_plan(config_);
  ltor_desktop::print_cef_policy_enforcement_summary(std::cout, plan);
}

void BrowserShell::print_new_identity_plan() const {
  const auto& summary = config_.new_identity_summary;

  std::cout << "New Identity bridge source: "
            << (summary.loaded_from_bridge ? "new_identity_summary.json"
                                           : "cpp_fallback_defaults")
            << '\n';
  std::cout << "New Identity session state: " << summary.current_session_state << '\n';
  std::cout << "New Identity status: " << summary.new_identity_state << '\n';
  std::cout << "Requires storage wipe: " << bool_label(summary.requires_storage_wipe) << '\n';
  std::cout << "Requires site context wipe: "
            << bool_label(summary.requires_site_context_wipe) << '\n';
  std::cout << "Requires Tor circuit reset: "
            << bool_label(summary.requires_tor_circuit_reset) << '\n';
  std::cout << "New Identity warning: " << summary.user_safe_warning << '\n';
  std::cout << "Planned New Identity steps:\n";
  for (const auto& step : summary.planned_steps) {
    std::cout << "  - " << step << '\n';
  }
  if (summary.placeholder_only) {
    std::cout << "New Identity execution: placeholder only (no real wipe performed).\n";
  }
}

}  // namespace ltor_desktop
