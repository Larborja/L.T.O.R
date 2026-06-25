#include "ltor_cef/cef_browser_runtime_window.hpp"

#include "ltor_cef/cef_start_page.hpp"

#include <cstdlib>
#include <iostream>
#include <string>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#include "include/cef_browser.h"
#include "include/cef_client.h"
#include "include/cef_life_span_handler.h"
#if defined(__APPLE__)
#include "include/wrapper/cef_library_loader.h"
#endif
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

std::string environment_path_or_empty(const char* name) {
  if (const char* value = std::getenv(name)) {
    if (value[0] != '\0') {
      return value;
    }
  }
  return {};
}

void apply_macos_bundle_cef_settings(CefSettings& settings,
                                     const CefBrowserRuntimeConfig& config) {
  const std::string framework_dir = environment_path_or_empty("LTOR_CEF_FRAMEWORK_DIR_PATH");
  const std::string main_bundle = environment_path_or_empty("LTOR_CEF_MAIN_BUNDLE_PATH");
  const std::string resources_path = environment_path_or_empty("LTOR_CEF_RESOURCES_PATH");

  if (!framework_dir.empty()) {
    CefString(&settings.framework_dir_path).FromASCII(framework_dir.c_str());
  }
  if (!main_bundle.empty()) {
    CefString(&settings.main_bundle_path).FromASCII(main_bundle.c_str());
  }
  if (!resources_path.empty()) {
    CefString(&settings.resources_dir_path).FromASCII(resources_path.c_str());
  } else if (!config.resources_path.empty()) {
    CefString(&settings.resources_dir_path).FromASCII(config.resources_path.c_str());
  }
}
#endif

}  // namespace

bool first_window_attempt_requested_from_environment() {
  const char* value = std::getenv("LTOR_CEF_ATTEMPT_FIRST_WINDOW");
  return value != nullptr && value[0] == '1';
}

bool macos_app_bundle_mode_from_environment() {
#if defined(__APPLE__)
  const char* value = std::getenv("LTOR_CEF_MACOS_APP_BUNDLE");
  return value != nullptr && value[0] == '1';
#else
  return false;
#endif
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
  if (macos_app_bundle_mode_from_environment()) {
    // macOS subprocesses run from dedicated Helper .app bundles (ltor-cef-helper).
    // The browser executable must not call CefExecuteProcess here.
    return -1;
  }
  std::cerr << "macOS CEF subprocess routing deferred: staged .app bundle required.\n";
  std::cerr << "Run ./scripts/run-local-cef-demo.sh --attempt-window to stage Helper apps.\n";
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

#if defined(__APPLE__)
  CefScopedLibraryLoader library_loader;
  if (macos_app_bundle_mode_from_environment()) {
    if (!library_loader.LoadInMain()) {
      return unavailable_result(
          "Failed to load CEF framework from staged macOS .app bundle (LoadInMain).");
    }
    if (!prepare_macos_application_for_cef_window()) {
      return unavailable_result("Failed to initialize NSApplication for local CEF window attempt.");
    }
    std::cout << "macOS staged .app bundle mode: Helper apps expected under Contents/Frameworks/.\n";
  } else {
    return unavailable_result(
        "macOS first-window attempt requires a staged .app bundle with Helper apps. "
        "Run ./scripts/run-local-cef-demo.sh --attempt-window.");
  }
#endif

  CefMainArgs main_args(argc, argv);
  CefRefPtr<LtorFirstWindowApp> app(new LtorFirstWindowApp());

  CefSettings settings;
  settings.no_sandbox = true;

#if defined(__APPLE__)
  apply_macos_bundle_cef_settings(settings, config);
#else
  CefString(&settings.resources_dir_path).FromASCII(config.resources_path.c_str());
  CefString(&settings.browser_subprocess_path).FromASCII(argv[0]);
#endif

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

  std::cout << "cef_initialize_called: true\n";
  std::cout.flush();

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
    std::cout << "browser_window_created: false\n";
    std::cout.flush();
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

  std::cout << "browser_window_created: true\n";
  std::cout << "Loading local start page: " << config.start_page_url << '\n';
  std::cout.flush();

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
