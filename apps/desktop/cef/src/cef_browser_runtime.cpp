#include "ltor_cef/cef_browser_runtime.hpp"

#include <iostream>

#ifndef LTOR_CEF_ROOT_PATH
#define LTOR_CEF_ROOT_PATH ""
#endif

#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
#include "ltor_desktop/action_gate_bridge.hpp"
#include "ltor_desktop/navigation_gate.hpp"
#endif

namespace ltor_cef {

namespace {

#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
ltor_desktop::ActionGateSummary action_gate_summary_from_config(
    const CefBrowserRuntimeConfig& config) {
  ltor_desktop::ActionGateSummary summary = ltor_desktop::default_action_gate_summary();
  summary.policy_loaded = true;
  summary.tor_can_browse = config.tor_can_browse;
  summary.session_wipe_in_progress = config.session_wipe_in_progress;
  summary.sample_navigation_https_decision = "defer";
  summary.sample_navigation_https_reason =
      config.tor_can_browse ? "cef_enforcement_placeholder" : "tor_not_ready";
  summary.sample_navigation_file_decision =
      config.tor_can_browse ? "block" : "defer";
  summary.sample_navigation_file_reason =
      config.tor_can_browse ? "file_url_blocked" : "tor_not_ready";
  return summary;
}

NavigationGatePlaceholderResult from_navigation_gate_decision(
    const ltor_desktop::NavigationGateDecision& decision) {
  return NavigationGatePlaceholderResult{
      decision.decision == ltor_desktop::CefHookDecision::Allow,
      decision.decision == ltor_desktop::CefHookDecision::Defer,
      decision.decision == ltor_desktop::CefHookDecision::Block,
      decision.reason_code,
      decision.user_safe_message,
      decision.placeholder_only,
      decision.tor_readiness_required,
  };
}
#endif

}  // namespace

const char* cef_browser_runtime_phase_label(CefBrowserRuntimePhase phase) {
  switch (phase) {
    case CefBrowserRuntimePhase::Uninitialized:
      return "uninitialized";
    case CefBrowserRuntimePhase::CefInitPlaceholder:
      return "cef_init_placeholder";
    case CefBrowserRuntimePhase::WindowCreatePlaceholder:
      return "window_create_placeholder";
    case CefBrowserRuntimePhase::TorGatePlaceholder:
      return "tor_gate_placeholder";
    case CefBrowserRuntimePhase::ActionGatePlaceholder:
      return "action_gate_placeholder";
    case CefBrowserRuntimePhase::StartPagePlaceholder:
      return "start_page_placeholder";
    case CefBrowserRuntimePhase::ReadyForFutureNavigation:
      return "ready_for_future_navigation";
    case CefBrowserRuntimePhase::ShutdownPlaceholder:
      return "shutdown_placeholder";
    case CefBrowserRuntimePhase::Failed:
      return "failed";
  }
  return "unknown";
}

bool local_cef_runtime_scaffold_compiled() {
#ifdef LTOR_CEF_LOCAL_RUNTIME_SCAFFOLD
  return true;
#else
  return false;
#endif
}

CefBrowserRuntimeConfig default_runtime_config() {
  CefBrowserRuntimeConfig config;
  config.cef_root = LTOR_CEF_ROOT_PATH;
  config.start_page_url = "about:blank";
  config.ui_entry_point = "apps/desktop/ui/dist/index.html";
  config.tor_can_browse = false;
  config.tor_required = true;
  config.session_wipe_in_progress = false;
  return config;
}

CefBrowserRuntime::CefBrowserRuntime(CefBrowserRuntimeConfig config)
    : config_(std::move(config)),
      phase_(CefBrowserRuntimePhase::Uninitialized),
      cef_initialized_placeholder_(false),
      window_created_placeholder_(false),
      hook_interface_connected_placeholder_(false),
      shutdown_complete_(false) {}

int CefBrowserRuntime::run() {
  print_scaffold_report(std::cout);

  if (!initialize_cef_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    return 2;
  }

  if (!create_browser_window_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    shutdown_placeholder();
    return 3;
  }

  phase_ = CefBrowserRuntimePhase::TorGatePlaceholder;
  if (!tor_gate_allows_loading()) {
    std::cout << "Tor gate placeholder: general browsing locked until Tor is ready.\n";
    std::cout << "Internal start pages may still pass the navigation gate placeholder.\n";
  }

  if (!connect_hook_interface_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    shutdown_placeholder();
    return 5;
  }

#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
  const auto gate_summary = action_gate_summary_from_config(config_);
  const ltor_desktop::NavigationGate navigation_gate(gate_summary);
  ltor_desktop::print_sample_navigation_gate_decisions(std::cout, gate_summary);

  const auto gate_decision =
      navigation_gate.handle_start_page_navigation_placeholder(config_.start_page_url);
  std::cout << "Navigation gate (start page): "
            << ltor_desktop::cef_hook_decision_label(gate_decision.decision) << " ("
            << gate_decision.reason_code << ") — " << gate_decision.user_safe_message << '\n';

  if (gate_decision.decision == ltor_desktop::CefHookDecision::Block) {
    shutdown_placeholder();
    return 6;
  }

  if (gate_decision.decision == ltor_desktop::CefHookDecision::Defer) {
    shutdown_placeholder();
    return 4;
  }
#else
  const auto gate = evaluate_action_gate_before_navigation(config_.start_page_url);
  std::cout << "Action gate placeholder (before navigation): "
            << gate.reason_code << " — " << gate.user_safe_message << '\n';

  if (gate.blocked) {
    shutdown_placeholder();
    return 6;
  }
#endif

  if (!load_start_page_placeholder()) {
    phase_ = CefBrowserRuntimePhase::Failed;
    shutdown_placeholder();
    return 7;
  }

  phase_ = CefBrowserRuntimePhase::ReadyForFutureNavigation;
  std::cout << "CEF browser runtime scaffold reached ready-for-future-navigation.\n";
  std::cout << "Real CefInitialize, CEF callbacks, and policy enforcement are not wired yet.\n";

  shutdown_placeholder();
  return 0;
}

bool CefBrowserRuntime::initialize_cef_placeholder() {
  phase_ = CefBrowserRuntimePhase::CefInitPlaceholder;
  std::cout << "CEF init placeholder: CefInitialize is not called in this scaffold.\n";
  if (local_cef_scaffold_enabled()) {
    std::cout << "Local CEF SDK path: " << config_.cef_root << '\n';
  } else {
    std::cout << "Local CEF runtime scaffold is disabled in this build.\n";
  }
  cef_initialized_placeholder_ = true;
  return true;
}

bool CefBrowserRuntime::create_browser_window_placeholder() {
  if (!cef_initialized_placeholder_) {
    return false;
  }

  phase_ = CefBrowserRuntimePhase::WindowCreatePlaceholder;
  std::cout << "Browser window placeholder: no real Chromium view is created.\n";
  std::cout << "Planned UI entry: " << config_.ui_entry_point << '\n';
  window_created_placeholder_ = true;
  return true;
}

bool CefBrowserRuntime::tor_gate_allows_loading() const {
  if (!window_created_placeholder_) {
    return false;
  }

  if (config_.tor_required && !config_.tor_can_browse) {
    return false;
  }

  return true;
}

NavigationGatePlaceholderResult CefBrowserRuntime::evaluate_action_gate_before_navigation(
    const std::string& url) const {
#ifdef LTOR_CEF_NAVIGATION_GATE_WIRED
  const ltor_desktop::NavigationGate navigation_gate(action_gate_summary_from_config(config_));
  return from_navigation_gate_decision(
      navigation_gate.handle_address_bar_navigation_placeholder(url));
#endif

  NavigationGatePlaceholderResult result{
      false,
      false,
      false,
      "action_gate_placeholder",
      "Action gate placeholder evaluated navigation request.",
      true,
      false,
  };

  if (config_.session_wipe_in_progress) {
    result.blocked = true;
    result.reason_code = "session_wipe_in_progress";
    result.user_safe_message = "Navigation blocked while New Identity wipe is in progress.";
    return result;
  }

  if (config_.tor_required && !config_.tor_can_browse) {
    result.deferred = true;
    result.reason_code = "tor_not_ready";
    result.tor_readiness_required = true;
    result.user_safe_message = "Navigation deferred until Tor is ready.";
    return result;
  }

  if (url.rfind("file://", 0) == 0) {
    result.blocked = true;
    result.reason_code = "unsafe_file_url";
    result.user_safe_message = "Local file URLs are blocked by default policy placeholder.";
    return result;
  }

  result.allowed = true;
  result.reason_code = "cef_enforcement_placeholder";
  result.user_safe_message =
      "Navigation permitted by placeholder gate; real CEF callbacks are not wired yet.";
  return result;
}

bool CefBrowserRuntime::connect_hook_interface_placeholder() {
  if (!window_created_placeholder_) {
    return false;
  }

  phase_ = CefBrowserRuntimePhase::ActionGatePlaceholder;
  std::cout << "CEF hook interface connection placeholder:\n";
  std::cout << "  - before_navigation -> future CefRequestHandler::OnBeforeBrowse\n";
  std::cout << "  - before_resource_request -> future OnBeforeResourceLoad\n";
  std::cout << "  - before_download -> future CefDownloadHandler::OnBeforeDownload\n";
  std::cout << "  - on_new_identity_request -> native shell action gate adapter (not wired)\n";
  std::cout << "Real CEF callbacks are not registered in this scaffold.\n";
  hook_interface_connected_placeholder_ = true;
  return true;
}

bool CefBrowserRuntime::load_start_page_placeholder() {
  phase_ = CefBrowserRuntimePhase::StartPagePlaceholder;
  std::cout << "Start page placeholder: " << config_.start_page_url << '\n';
  std::cout << "No real page load occurs in this scaffold.\n";
  return true;
}

void CefBrowserRuntime::shutdown_placeholder() {
  phase_ = CefBrowserRuntimePhase::ShutdownPlaceholder;
  std::cout << "Shutdown placeholder: future work must call CefShutdown and wipe session state.\n";
  window_created_placeholder_ = false;
  cef_initialized_placeholder_ = false;
  shutdown_complete_ = true;
}

CefBrowserRuntimePhase CefBrowserRuntime::phase() const {
  return phase_;
}

bool CefBrowserRuntime::local_cef_scaffold_enabled() const {
  return local_cef_runtime_scaffold_compiled();
}

bool CefBrowserRuntime::cef_headers_compiled() const;

const CefBrowserRuntimeConfig& CefBrowserRuntime::config() const {
  return config_;
}

void CefBrowserRuntime::print_scaffold_report(std::ostream& output) const {
  output << "L.T.O.R local-only CEF browser runtime scaffold\n";
  output << "This is not a fully functional browser. CEF SDK is required for local runtime builds.\n";
  output << "Real CEF callbacks and policy enforcement are not wired yet.\n";
  output << "Phase: " << cef_browser_runtime_phase_label(phase_) << '\n';
  output << "Local CEF scaffold compiled: "
         << (local_cef_scaffold_enabled() ? "true" : "false") << '\n';
  output << "CEF headers compiled: " << (cef_headers_compiled() ? "true" : "false") << '\n';
  output << "Tor required: " << (config_.tor_required ? "true" : "false") << '\n';
  output << "Tor can browse (placeholder): "
         << (config_.tor_can_browse ? "true" : "false") << '\n';
  output << "Start page: " << config_.start_page_url << '\n';
  output << "Privacy note: L.T.O.R is not fully enforcing browser privacy in this scaffold.\n";
}

}  // namespace ltor_cef
