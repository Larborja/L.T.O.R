#pragma once

#include <iosfwd>
#include <string>

#include "ltor_desktop/app_config.hpp"

namespace ltor_desktop {

/// Startup phase for the native desktop runtime scaffold.
enum class RuntimeShellPhase {
  ProcessStarted,
  ConfigLoaded,
  PolicySummaryLoaded,
  EnforcementStateLoaded,
  ActionGateLoaded,
  CefHookStubsLoaded,
  TorRuntimePending,
  BrowserWindowPlaceholderPending,
  ReadyForFutureCefIntegration,
  Failed,
};

const char* runtime_shell_phase_label(RuntimeShellPhase phase);

/// Documented launch mode — describes required future runtime, not an actual launch.
enum class RuntimeLaunchMode {
  PlaceholderOnly,
  CefRuntimeRequired,
  TorRuntimeRequired,
  FutureFullRuntime,
};

const char* runtime_launch_mode_label(RuntimeLaunchMode mode);

/// Composed startup status for the placeholder shell.
struct RuntimeShellStatus {
  RuntimeShellPhase phase;
  RuntimeLaunchMode launch_mode;
  bool policy_loaded;
  bool enforcement_loaded;
  bool action_gate_loaded;
  bool cef_hooks_available;
  bool tor_runtime_required;
  bool cef_runtime_required;
  bool cef_runtime_active;
  bool can_open_real_browser_window;
  bool placeholder_only;
  std::string user_safe_message;
  std::string internal_reason_code;
};

/// Centralizes startup sequencing and future CEF/Tor wiring points (no CEF headers).
class NativeRuntimeShell {
 public:
  explicit NativeRuntimeShell(AppConfig config);

  /// Walk startup phases using bridge summaries already embedded in config.
  RuntimeShellStatus bootstrap();

  const RuntimeShellStatus& status() const;
  const AppConfig& config() const;

  RuntimeLaunchMode resolve_launch_mode() const;

  void print_startup_report(std::ostream& output) const;

 private:
  RuntimeShellStatus compose_status(RuntimeShellPhase phase) const;
  bool summaries_loaded_successfully() const;

  AppConfig config_;
  RuntimeShellStatus status_;
};

}  // namespace ltor_desktop
