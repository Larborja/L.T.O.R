#include "ltor_desktop/app_config.hpp"

#ifndef LTOR_VERSION
#define LTOR_VERSION "0.1.0"
#endif

#ifndef LTOR_CEF_ROOT_PATH
#define LTOR_CEF_ROOT_PATH ""
#endif

namespace ltor_desktop {

namespace {

bool cef_sdk_configured() {
#ifdef LTOR_CEF_SDK_CONFIGURED
  return true;
#else
  return false;
#endif
}

}  // namespace

AppConfig load_default_app_config() {
  return AppConfig{
      "L.T.O.R",
      LTOR_VERSION,
      "about:blank",
      "apps/desktop/ui/dist/index.html",
      LTOR_CEF_ROOT_PATH,
      true,   // tor_required
      false,  // clearnet_fallback_allowed
      false,  // persist_history
      false,  // persist_cookies
      false,  // persist_cache
      false,  // save_passwords
      false,  // autofill_enabled
      false,  // webrtc_enabled
      false,  // telemetry_enabled
      false,  // extensions_enabled
      true,   // wipe_on_close
      cef_sdk_configured(),
  };
}

bool is_safe_default_policy(const AppConfig& config) {
  return config.tor_required && !config.clearnet_fallback_allowed &&
         !config.persist_history && !config.persist_cookies &&
         !config.persist_cache && !config.save_passwords &&
         !config.autofill_enabled && !config.webrtc_enabled &&
         !config.telemetry_enabled && !config.extensions_enabled &&
         config.wipe_on_close;
}

std::string bool_label(bool value) {
  return value ? "true" : "false";
}

}  // namespace ltor_desktop
