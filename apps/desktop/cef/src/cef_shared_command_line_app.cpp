#include "ltor_cef/cef_shared_command_line_app.hpp"

#ifdef LTOR_CEF_LIBCEF_LINKED

#include "ltor_cef/cef_keychain_safe_storage_avoidance.hpp"
#include "ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"
#include "ltor_cef/cef_packaged_path_a_runtime.hpp"

#include "include/cef_app.h"
#include "include/cef_scheme.h"

namespace ltor_cef {

namespace {

class LtorSharedCommandLineApp : public CefApp {
 public:
  IMPLEMENT_REFCOUNTING(LtorSharedCommandLineApp);

  CefRefPtr<CefRenderProcessHandler> GetRenderProcessHandler() override {
    return create_packaged_path_a_home_search_render_handler();
  }

  void OnRegisterCustomSchemes(CefRawPtr<CefSchemeRegistrar> registrar) override {
    if (!registrar) {
      return;
    }
    registrar->AddCustomScheme(
        "lethe",
        CEF_SCHEME_OPTION_STANDARD | CEF_SCHEME_OPTION_SECURE | CEF_SCHEME_OPTION_CORS_ENABLED |
            CEF_SCHEME_OPTION_FETCH_ENABLED);
  }

  void OnBeforeCommandLineProcessing(const CefString& process_type,
                                     CefRefPtr<CefCommandLine> command_line) override {
    if (!command_line) {
      return;
    }

    for (const auto& avoidance_switch : cef_keychain_safe_storage_avoidance_switches()) {
      if (command_line->HasSwitch(avoidance_switch.name)) {
        continue;
      }
      if (avoidance_switch.value.empty()) {
        command_line->AppendSwitch(avoidance_switch.name);
      } else {
        command_line->AppendSwitchWithValue(avoidance_switch.name, avoidance_switch.value);
      }
    }

    apply_packaged_path_a_tor_proxy_to_command_line(command_line, process_type);
  }
};

}  // namespace

CefRefPtr<CefApp> create_shared_command_line_cef_app() {
  return new LtorSharedCommandLineApp();
}

}  // namespace ltor_cef

#endif
