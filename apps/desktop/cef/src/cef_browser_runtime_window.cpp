#include "ltor_cef/cef_browser_runtime_window.hpp"

#include "ltor_cef/cef_start_page.hpp"

#include <cstdlib>
#include <iostream>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#include "include/cef_browser.h"
#include "include/cef_client.h"
#include "include/cef_life_span_handler.h"
#endif

namespace ltor_cef {

namespace {

FirstWindowAttemptResult unavailable_result(const char* detail) {
  return FirstWindowAttemptResult{
      true,
      false,
      false,
      false,
      false,
      "local_launch_unavailable",
      detail,
  };
}

#ifdef LTOR_CEF_LIBCEF_LINKED
class LtorFirstWindowApp : public CefApp {
 public:
  IMPLEMENT_REFCOUNTING(LtorFirstWindowApp);
};

class LtorFirstWindowClient : public CefClient, public CefLifeSpanHandler {
 public:
  IMPLEMENT_REFCOUNTING(LtorFirstWindowClient);

  CefRefPtr<CefLifeSpanHandler> GetLifeSpanHandler() override {
    return this;
  }

  void OnAfterCreated(CefRefPtr<CefBrowser> browser) override {
    browser_ = browser;
  }

  void OnBeforeClose(CefRefPtr<CefBrowser> browser) override {
    if (browser_ && browser_->IsSame(browser)) {
      browser_ = nullptr;
      CefQuitMessageLoop();
    }
  }

 private:
  CefRefPtr<CefBrowser> browser_;
};
#endif

}  // namespace

bool first_window_attempt_requested_from_environment() {
  const char* value = std::getenv("LTOR_CEF_ATTEMPT_FIRST_WINDOW");
  return value != nullptr && value[0] == '1';
}

const char* default_browser_window_launch_status(const CefSdkLayoutSummary& layout,
                                                 bool libcef_linked,
                                                 bool attempt_requested) {
  if (attempt_requested && !libcef_linked) {
    return "local_launch_unavailable";
  }

  if (!layout.root_configured || !layout.include_dir) {
    return "local_launch_unavailable";
  }

  if (!layout.layout_valid) {
    return "local_launch_unavailable";
  }

  if (libcef_linked || layout.link_prerequisites_met) {
    return "local_build_ready";
  }

  return "local_build_ready";
}

int handle_cef_subprocess_if_needed(int argc, char** argv) {
#ifndef LTOR_CEF_LIBCEF_LINKED
  (void)argc;
  (void)argv;
  return -1;
#else
  if (!first_window_attempt_requested_from_environment()) {
    return -1;
  }

#if defined(__APPLE__)
  // macOS CEF expects Helper app bundles for CefExecuteProcess subprocess routing.
  // Until dedicated Helper binaries are wired, defer subprocess routing for the local
  // first-window attempt so the browser process can report a clearer runtime blocker.
  std::cerr << "macOS CEF subprocess routing deferred: Helper app bundles not wired yet.\n";
  std::cerr << "Proceeding with browser-process-only local first-window attempt.\n";
  return -1;
#endif

  if (argc < 1 || argv == nullptr || argv[0] == nullptr) {
    return -1;
  }

  CefMainArgs main_args(argc, argv);
  CefRefPtr<LtorFirstWindowApp> app(new LtorFirstWindowApp());
  return CefExecuteProcess(main_args, app, nullptr);
#endif
}

FirstWindowAttemptResult maybe_attempt_first_browser_window(
    const CefBrowserRuntimeConfig& config,
    int argc,
    char** argv) {
  if (!first_window_attempt_requested_from_environment()) {
    return FirstWindowAttemptResult{
        false,
        false,
        false,
        false,
        false,
        nullptr,
        "",
    };
  }

  if (!is_safe_local_cef_start_page_target(config.start_page_url)) {
    return unavailable_result(
        "First window attempt is limited to safe local start pages after action gate evaluation.");
  }

#ifndef LTOR_CEF_LIBCEF_LINKED
  (void)argc;
  (void)argv;
  return unavailable_result(
      "libcef is not linked. Rebuild with -DLTOR_CEF_LINK_LIBCEF=ON and a complete local "
      "CEF SDK. See docs/cef-local-build.md.");
#else
  if (argc < 1 || argv == nullptr || argv[0] == nullptr) {
    return FirstWindowAttemptResult{
        true,
        true,
        false,
        false,
        false,
        "local_launch_unavailable",
        "Missing argv[0] for CEF subprocess routing.",
    };
  }

  CefMainArgs main_args(argc, argv);
  CefRefPtr<LtorFirstWindowApp> app(new LtorFirstWindowApp());

  CefSettings settings;
  settings.no_sandbox = true;
  CefString(&settings.resources_dir_path).FromASCII(config.resources_path.c_str());
  CefString(&settings.browser_subprocess_path).FromASCII(argv[0]);

  if (!CefInitialize(main_args, settings, app, nullptr)) {
    return FirstWindowAttemptResult{
        true,
        true,
        false,
        false,
        false,
        "local_launch_unavailable",
        "CefInitialize failed.",
    };
  }

  CefWindowInfo window_info;
#if defined(__APPLE__)
  window_info.SetAsChild(nullptr, CefRect(0, 0, 800, 600));
#else
  window_info.bounds = CefRect(0, 0, 800, 600);
  window_info.hidden = false;
#endif

  CefBrowserSettings browser_settings;
  CefRefPtr<LtorFirstWindowClient> client(new LtorFirstWindowClient());

  const bool browser_created = CefBrowserHost::CreateBrowser(
      window_info, client, config.start_page_url, browser_settings, nullptr, nullptr);
  if (!browser_created) {
    CefShutdown();
    FirstWindowAttemptResult failed{
        true,
        true,
        false,
        true,
        false,
        "local_launch_unavailable",
        "CefBrowserHost::CreateBrowser failed.",
    };
    return failed;
  }

  CefRunMessageLoop();
  CefShutdown();

  return FirstWindowAttemptResult{
      true,
      true,
      true,
      true,
      true,
      "local_launch_attempted",
      "Minimal local CEF window attempt completed (safe local start page only).",
  };
#endif
}

}  // namespace ltor_cef
