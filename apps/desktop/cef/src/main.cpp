#include "ltor_cef/cef_browser_runtime.hpp"

#include <cstdlib>
#include <iostream>

namespace {

ltor_cef::CefBrowserRuntimeConfig config_from_environment() {
  ltor_cef::CefBrowserRuntimeConfig config = ltor_cef::default_runtime_config();

  if (const char* start_page = std::getenv("LTOR_CEF_START_PAGE")) {
    if (start_page[0] != '\0') {
      config.start_page_url = start_page;
    }
  }

  if (const char* tor_ready = std::getenv("LTOR_CEF_TOR_CAN_BROWSE")) {
    config.tor_can_browse = tor_ready[0] == '1';
  }

  return config;
}

}  // namespace

int main() {
  if (!ltor_cef::local_cef_runtime_scaffold_compiled()) {
    std::cerr << "ltor-cef-runtime was built without LTOR_ENABLE_LOCAL_CEF.\n";
    std::cerr << "Rebuild with -DLTOR_ENABLE_LOCAL_CEF=ON and a valid LTOR_CEF_ROOT.\n";
    return 1;
  }

  ltor_cef::CefBrowserRuntime runtime(config_from_environment());
  return runtime.run();
}
