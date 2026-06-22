#pragma once

namespace ltor_desktop {

struct AppConfig {
  bool tor_required;
  bool clearnet_fallback_allowed;
  bool persist_history;
  bool persist_cookies;
  bool persist_cache;
  bool save_passwords;
  bool autofill_enabled;
  bool webrtc_enabled;
  bool telemetry_enabled;
  bool extensions_enabled;
  bool wipe_on_close;
};

constexpr AppConfig default_app_config() {
  return AppConfig{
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
  };
}

}  // namespace ltor_desktop
