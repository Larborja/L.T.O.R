#include "ltor_desktop/browser_shell.hpp"

#include <iostream>
#include <utility>

namespace ltor_desktop {

BrowserShell::BrowserShell(AppConfig config)
    : config_(std::move(config)), initialized_(false), window_created_(false) {}

int BrowserShell::run() {
  print_policy_summary();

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

  // Placeholder: navigation must remain blocked until Tor readiness and CEF
  // proxy enforcement are implemented and tested.
  std::cout << "Navigation placeholder requested for: " << url << '\n';
  std::cout << "Real page loading is disabled in this build.\n";
  return true;
}

void BrowserShell::shutdown() {
  // Placeholder: future shutdown must close CEF, clear session state, wipe the
  // ephemeral profile, and stop app-managed Tor if this app started it.
  std::cout << "Shutdown lifecycle placeholder.\n";
  window_created_ = false;
  initialized_ = false;
}

void BrowserShell::print_policy_summary() const {
  std::cout << config_.app_name << " desktop shell " << config_.version << '\n';
  std::cout << "Target: Linux desktop first; macOS development compatible where practical.\n";
  std::cout << "Tor required: " << bool_label(config_.tor_required) << '\n';
  std::cout << "Clear-net fallback allowed: "
            << bool_label(config_.clearnet_fallback_allowed) << '\n';
  std::cout << "Persist history: " << bool_label(config_.persist_history) << '\n';
  std::cout << "Persist cookies: " << bool_label(config_.persist_cookies) << '\n';
  std::cout << "Persist cache: " << bool_label(config_.persist_cache) << '\n';
  std::cout << "WebRTC enabled: " << bool_label(config_.webrtc_enabled) << '\n';
  std::cout << "Wipe on close: " << bool_label(config_.wipe_on_close) << '\n';
}

}  // namespace ltor_desktop
