#pragma once

#include "ltor_cef/cef_browser_runtime.hpp"
#include "ltor_cef/cef_sdk_validation.hpp"

namespace ltor_cef {

/// Result of an opt-in first browser window attempt (local developer builds only).
struct FirstWindowAttemptResult {
  bool requested;
  bool attempted;
  bool succeeded;
  bool cef_initialize_called;
  bool browser_window_created;
  bool cef_message_loop_entered;
  bool close_requested;
  bool cef_shutdown_called;
  bool shutdown_clean;
  const char* launch_status;
  std::string detail;
};

/// Returns true when LTOR_CEF_ATTEMPT_FIRST_WINDOW=1 is set in the environment.
bool first_window_attempt_requested_from_environment();

/// Handle CEF subprocess routing when libcef is linked. Returns >= 0 when the process should exit.
int handle_cef_subprocess_if_needed(int argc, char** argv);

/// Attempt a minimal CEF browser window when libcef is linked and opt-in env is set.
FirstWindowAttemptResult maybe_attempt_first_browser_window(
    const CefBrowserRuntimeConfig& config,
    int argc,
    char** argv);

const char* default_browser_window_launch_status(
    const CefSdkLayoutSummary& layout,
    bool libcef_linked,
    bool attempt_requested);

/// True when LTOR_CEF_MACOS_APP_BUNDLE=1 (staged local .app layout).
bool macos_app_bundle_mode_from_environment();

/// Request graceful browser close (window button, Cmd+Q, SIGTERM). Safe during message loop.
void request_first_browser_window_close();

#if defined(__APPLE__)
bool prepare_macos_application_for_cef_window();
#endif

}  // namespace ltor_cef
