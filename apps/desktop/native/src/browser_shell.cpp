#include "ltor_desktop/browser_shell.hpp"

#include "ltor_desktop/download_bridge.hpp"
#include "ltor_desktop/navigation_gate.hpp"
#include "ltor_desktop/start_page_bridge.hpp"

#include <cstdlib>
#include <iostream>
#include <utility>

namespace ltor_desktop {

BrowserShell::BrowserShell(AppConfig config)
    : config_(std::move(config)),
      runtime_shell_(config_),
      initialized_(false),
      window_created_(false),
      new_identity_wipe_in_progress_(false) {}

int BrowserShell::run() {
  const auto runtime_status = runtime_shell_.bootstrap();
  runtime_shell_.print_startup_report(std::cout);

  if (runtime_status.phase == RuntimeShellPhase::Failed) {
    std::cerr << runtime_status.user_safe_message << '\n';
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

  if (!runtime_shell_.status().cef_runtime_active) {
    std::cout << "CEF runtime: not active (placeholder shell only).\n";
  }

  const auto& tor = config_.tor_status_summary;
  const auto& start_page = config_.start_page_summary;
  if (!tor.can_browse) {
    std::cout << "Browsing locked: " << tor.user_safe_message << '\n';
    std::cout << "Start page: " << start_page.user_facing_title << " — "
              << start_page.user_facing_message << '\n';
  }

  initialized_ = true;
  return true;
}

bool BrowserShell::create_window() {
  if (!initialized_) {
    std::cerr << "Cannot create browser window before initialization.\n";
    return false;
  }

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

  ActionGateSummary gate_summary = config_.action_gate_summary;
  gate_summary.tor_can_browse = config_.tor_status_summary.can_browse;
  gate_summary.session_wipe_in_progress = new_identity_wipe_in_progress_;

  const NavigationGate navigation_gate(gate_summary);
  const bool startup_navigation = url == config_.default_url;
  const NavigationGateDecision decision =
      startup_navigation ? navigation_gate.handle_start_page_navigation_placeholder(url)
                         : navigation_gate.handle_address_bar_navigation_placeholder(url);

  std::cout << "Navigation gate decision: " << cef_hook_decision_label(decision.decision)
            << " (" << decision.reason_code << ")\n";
  std::cout << "Navigation gate message: " << decision.user_safe_message << '\n';

  if (decision.decision == CefHookDecision::Block) {
    std::cerr << decision.user_safe_message << '\n';
    return false;
  }

  if (decision.decision == CefHookDecision::Defer) {
    std::cout << "Navigation deferred by placeholder action gate.\n";
    return false;
  }

  if (decision.decision == CefHookDecision::RequireUserConfirmation) {
    std::cout << "Navigation requires future user confirmation placeholder.\n";
    return false;
  }

  if (is_likely_download_url(url)) {
    return request_download_placeholder(url);
  }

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
  std::cout << "Shutdown lifecycle placeholder.\n";
  window_created_ = false;
  initialized_ = false;
  new_identity_wipe_in_progress_ = false;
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
