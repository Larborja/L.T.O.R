#include "ltor_cef/cef_browser_runtime.hpp"
#include "ltor_cef/cef_browser_runtime_window.hpp"
#include "ltor_cef/cef_packaged_path_a_runtime.hpp"
#include "ltor_cef/cef_start_page.hpp"

#include <cstdlib>
#include <iostream>

namespace {

void apply_env_override(const char* name, std::string& target) {
  if (const char* value = std::getenv(name)) {
    if (value[0] != '\0') {
      target = value;
    }
  }
}

ltor_cef::CefBrowserRuntimeConfig config_from_environment() {
  ltor_cef::CefBrowserRuntimeConfig config = ltor_cef::default_runtime_config();

  apply_env_override("LTOR_CEF_RESOURCES_PATH", config.resources_path);
  apply_env_override("LTOR_CEF_SUBPROCESS_PATH", config.subprocess_path);
  apply_env_override("LTOR_CEF_APP_NAME", config.app_name);
  apply_env_override("LTOR_CEF_APP_VERSION", config.app_version);

  if (const char* tor_ready = std::getenv("LTOR_CEF_TOR_CAN_BROWSE")) {
    config.tor_can_browse = tor_ready[0] == '1';
  }

  ltor_cef::resolve_runtime_paths(config);

  const auto start_page_resolution = ltor_cef::resolve_cef_start_page_from_environment();
  ltor_cef::apply_start_page_resolution(config, start_page_resolution);

  if (const char* explicit_page = std::getenv("LTOR_CEF_START_PAGE");
      explicit_page != nullptr && explicit_page[0] != '\0' &&
      std::getenv("LTOR_CEF_START_PAGE_MODE") == nullptr) {
    config.configured_start_page = explicit_page;
    config.resolved_start_page_target = explicit_page;
    config.start_page_url = explicit_page;
  }

  // Packaged Path A: load via internal lethe://home (scheme handler reads generated file).
  if (ltor_cef::packaged_path_a_mode_from_environment()) {
    const std::string home = ltor_cef::packaged_path_a_home_url();
    config.start_page_url = home;
    config.resolved_start_page_target = home;
    config.start_page_gate_decision = "allow";
    config.start_page_gate_reason = "local_start_page";
  }

  return config;
}

}  // namespace

int main(int argc, char** argv) {
  if (!ltor_cef::local_cef_runtime_scaffold_compiled()) {
    std::cerr << "ltor-cef-runtime was built without LTOR_ENABLE_LOCAL_CEF.\n";
    std::cerr << "Rebuild with -DLTOR_ENABLE_LOCAL_CEF=ON and a valid LTOR_CEF_ROOT.\n";
    return 1;
  }

  const int subprocess_exit = ltor_cef::handle_cef_subprocess_if_needed(argc, argv);
  if (subprocess_exit >= 0) {
    return subprocess_exit;
  }

  ltor_cef::CefBrowserRuntime runtime(config_from_environment());
  return runtime.run(argc, argv);
}
