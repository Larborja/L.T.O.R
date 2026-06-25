#include "ltor_desktop/runtime_shell.hpp"

#include "ltor_desktop/cef_hook_interfaces.hpp"
#include "ltor_desktop/cef_policy_enforcement.hpp"
#include "ltor_desktop/enforcement_state_bridge.hpp"
#include "ltor_desktop/navigation_gate.hpp"
#include "ltor_desktop/download_gate.hpp"
#include "ltor_desktop/permission_gate.hpp"
#include "ltor_desktop/protocol_gate.hpp"
#include "ltor_desktop/start_page_bridge.hpp"
#include "ltor_desktop/tor_runtime_bridge.hpp"
#include "ltor_desktop/tor_status_bridge.hpp"

#include <iostream>

namespace ltor_desktop {

const char* runtime_shell_phase_label(RuntimeShellPhase phase) {
  switch (phase) {
    case RuntimeShellPhase::ProcessStarted:
      return "process_started";
    case RuntimeShellPhase::ConfigLoaded:
      return "config_loaded";
    case RuntimeShellPhase::PolicySummaryLoaded:
      return "policy_summary_loaded";
    case RuntimeShellPhase::EnforcementStateLoaded:
      return "enforcement_state_loaded";
    case RuntimeShellPhase::ActionGateLoaded:
      return "action_gate_loaded";
    case RuntimeShellPhase::CefHookStubsLoaded:
      return "cef_hook_stubs_loaded";
    case RuntimeShellPhase::TorRuntimePending:
      return "tor_runtime_pending";
    case RuntimeShellPhase::BrowserWindowPlaceholderPending:
      return "browser_window_placeholder_pending";
    case RuntimeShellPhase::ReadyForFutureCefIntegration:
      return "ready_for_future_cef_integration";
    case RuntimeShellPhase::Failed:
      return "failed";
  }
  return "unknown";
}

const char* runtime_launch_mode_label(RuntimeLaunchMode mode) {
  switch (mode) {
    case RuntimeLaunchMode::PlaceholderOnly:
      return "placeholder_only";
    case RuntimeLaunchMode::CefRuntimeRequired:
      return "cef_runtime_required";
    case RuntimeLaunchMode::TorRuntimeRequired:
      return "tor_runtime_required";
    case RuntimeLaunchMode::FutureFullRuntime:
      return "future_full_runtime";
  }
  return "unknown";
}

NativeRuntimeShell::NativeRuntimeShell(AppConfig config)
    : config_(std::move(config)),
      status_{
          RuntimeShellPhase::ProcessStarted,
          RuntimeLaunchMode::PlaceholderOnly,
          false,
          false,
          false,
          false,
          false,
          false,
          false,
          false,
          true,
          "Native runtime scaffold started.",
          "process_started",
      } {}

RuntimeShellStatus NativeRuntimeShell::bootstrap() {
  status_.phase = RuntimeShellPhase::ConfigLoaded;
  status_.internal_reason_code = "config_loaded";

  if (!is_safe_default_policy(config_)) {
    status_ = compose_status(RuntimeShellPhase::Failed);
    status_.user_safe_message =
        "Refusing to start: default browser policy failed privacy baseline checks.";
    status_.internal_reason_code = "unsafe_policy_rejected";
    return status_;
  }

  status_.phase = RuntimeShellPhase::PolicySummaryLoaded;
  status_.policy_loaded = config_.policy_summary.loaded_from_bridge
                          || config_.enforcement_state_summary.policy_loaded;

  status_.phase = RuntimeShellPhase::EnforcementStateLoaded;
  status_.enforcement_loaded = config_.enforcement_state_summary.loaded_from_bridge
                               || config_.enforcement_state_summary.policy_loaded;

  status_.phase = RuntimeShellPhase::ActionGateLoaded;
  status_.action_gate_loaded = config_.action_gate_summary.loaded_from_bridge
                               || config_.action_gate_summary.policy_loaded;

  status_.phase = RuntimeShellPhase::CefHookStubsLoaded;
  status_.cef_hooks_available = !planned_cef_hook_interfaces().empty();

  const bool tor_ready = config_.tor_status_summary.can_browse
                         && config_.enforcement_state_summary.can_browse;

  status_.tor_runtime_required = config_.tor_required && !tor_ready;
  status_.cef_runtime_required = true;
  status_.cef_runtime_active = false;
  status_.can_open_real_browser_window = false;
  status_.placeholder_only = true;

  if (status_.tor_runtime_required) {
    status_.phase = RuntimeShellPhase::TorRuntimePending;
    status_.internal_reason_code = "tor_runtime_pending";
  }

  status_.phase = RuntimeShellPhase::BrowserWindowPlaceholderPending;
  status_.internal_reason_code = "browser_window_placeholder_pending";

  if (!summaries_loaded_successfully()) {
    status_ = compose_status(RuntimeShellPhase::Failed);
    status_.user_safe_message =
        "Runtime scaffold could not load required policy summaries.";
    status_.internal_reason_code = "summary_load_incomplete";
    return status_;
  }

  status_ = compose_status(RuntimeShellPhase::ReadyForFutureCefIntegration);
  status_.launch_mode = resolve_launch_mode();
  status_.internal_reason_code = "ready_for_future_cef_integration";
  status_.user_safe_message =
      "Placeholder shell is ready for future CEF integration. Real browser runtime "
      "enforcement is not active yet and does not guarantee anonymity.";
  return status_;
}

const RuntimeShellStatus& NativeRuntimeShell::status() const {
  return status_;
}

const AppConfig& NativeRuntimeShell::config() const {
  return config_;
}

RuntimeLaunchMode NativeRuntimeShell::resolve_launch_mode() const {
  const bool tor_ready = config_.tor_status_summary.can_browse
                         && config_.enforcement_state_summary.can_browse;

  if (config_.cef_sdk_configured && config_.tor_required && !tor_ready) {
    return RuntimeLaunchMode::FutureFullRuntime;
  }

  if (config_.cef_sdk_configured) {
    return RuntimeLaunchMode::CefRuntimeRequired;
  }

  if (config_.tor_required && !tor_ready) {
    return RuntimeLaunchMode::TorRuntimeRequired;
  }

  return RuntimeLaunchMode::PlaceholderOnly;
}

bool NativeRuntimeShell::summaries_loaded_successfully() const {
  return status_.policy_loaded && status_.enforcement_loaded && status_.action_gate_loaded
         && status_.cef_hooks_available;
}

RuntimeShellStatus NativeRuntimeShell::compose_status(RuntimeShellPhase phase) const {
  RuntimeShellStatus composed = status_;
  composed.phase = phase;
  composed.launch_mode = resolve_launch_mode();
  composed.policy_loaded = config_.policy_summary.loaded_from_bridge
                           || config_.enforcement_state_summary.policy_loaded;
  composed.enforcement_loaded = config_.enforcement_state_summary.loaded_from_bridge
                                || config_.enforcement_state_summary.policy_loaded;
  composed.action_gate_loaded = config_.action_gate_summary.loaded_from_bridge
                                || config_.action_gate_summary.policy_loaded;
  composed.cef_hooks_available = !planned_cef_hook_interfaces().empty();
  composed.tor_runtime_required =
      config_.tor_required
      && !(config_.tor_status_summary.can_browse
           && config_.enforcement_state_summary.can_browse);
  composed.cef_runtime_required = true;
  composed.cef_runtime_active = false;
  composed.can_open_real_browser_window = false;
  composed.placeholder_only = true;
  return composed;
}

void NativeRuntimeShell::print_startup_report(std::ostream& output) const {
  const auto& policy = config_.policy_summary;
  const auto& tor = config_.tor_status_summary;
  const auto& tor_runtime = config_.tor_runtime_summary;
  const auto& start_page = config_.start_page_summary;
  const auto& enforcement = config_.enforcement_state_summary;
  const auto& gate = config_.action_gate_summary;
  const auto cef_plan = build_cef_policy_enforcement_plan(config_);

  output << config_.app_name << " prototype status dashboard " << config_.version << '\n';
  output << "Experimental prototype — does not guarantee anonymity.\n";
  output << "Runtime phase: " << runtime_shell_phase_label(status_.phase)
         << " · launch_mode: " << runtime_launch_mode_label(status_.launch_mode)
         << " · placeholder_only: " << bool_label(status_.placeholder_only) << '\n';
  output << '\n';

  output << "== Tor & browsing ==\n";
  output << "  Tor lifecycle: " << tor_status_display_label(tor) << " (can_browse="
         << bool_label(tor.can_browse) << ")\n";
  output << "  Tor message: " << tor.user_safe_message << '\n';
  output << "  Tor runtime planning: " << tor_runtime_display_label(tor_runtime) << " ("
         << tor_runtime.internal_reason_code << ")\n";
  output << "  Browsing: "
         << (start_page.browsing_locked ? "locked" : "ready_placeholder") << " — "
         << start_page.user_facing_title << '\n';
  output << "  Start page reason: " << start_page.internal_reason_code << '\n';
  output << "  Start page: " << start_page.user_facing_message << '\n';
  output << "  Next safe actions: " << start_page.primary_action_label << " · "
         << start_page.secondary_action_label << '\n';
  output << '\n';

  output << "== Policy & enforcement ==\n";
  output << "  Security level: " << policy.security_level << " (tor_required="
         << bool_label(policy.tor_required) << ")\n";
  output << "  Enforcement: " << enforcement_state_display_label(enforcement) << '\n';
  output << "  Action gate sample (https://example.com): "
         << gate.sample_navigation_https_decision << " ("
         << gate.sample_navigation_https_reason << ")\n";
  output << "  Action gate file URL sample: " << gate.sample_navigation_file_decision
         << " (" << gate.sample_navigation_file_reason << ")\n";
  output << '\n';

  output << "== CEF runtime ==\n";
  output << "  cef_runtime_active: " << bool_label(status_.cef_runtime_active) << '\n';
  output << "  cef_runtime_required: " << bool_label(status_.cef_runtime_required) << '\n';
  output << "  CEF enforcement: "
         << (cef_plan.enforcement_active ? "active" : "not active yet") << '\n';
  output << "  CEF hook stubs planned: " << planned_cef_hook_interfaces().size() << '\n';
  if (config_.cef_sdk_configured) {
    output << "  CEF SDK path configured (CefInitialize not wired).\n";
  } else {
    output << "  CEF SDK not configured. Placeholder shell runs without Chromium.\n";
  }
  output << '\n';

  output << "== Readiness ==\n";
  output << "  policy_loaded: " << bool_label(status_.policy_loaded) << '\n';
  output << "  enforcement_loaded: " << bool_label(status_.enforcement_loaded) << '\n';
  output << "  action_gate_loaded: " << bool_label(status_.action_gate_loaded) << '\n';
  output << "  tor_runtime_required: " << bool_label(status_.tor_runtime_required) << '\n';
  output << "  can_open_real_browser_window: "
         << bool_label(status_.can_open_real_browser_window) << '\n';
  output << "  Privacy note: " << policy.privacy_disclaimer << '\n';
  output << '\n';

  print_sample_navigation_gate_decisions(output, gate);
  print_sample_download_gate_decisions(output, gate);
  print_sample_permission_gate_decisions(output, gate);
  print_sample_protocol_gate_decisions(output, gate);
}

}  // namespace ltor_desktop
