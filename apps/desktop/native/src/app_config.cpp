#include "ltor_desktop/app_config.hpp"

#ifndef LTOR_VERSION
#define LTOR_VERSION "0.1.0"
#endif

#ifndef LTOR_CEF_ROOT_PATH
#define LTOR_CEF_ROOT_PATH ""
#endif

#ifndef LTOR_POLICY_SUMMARY_PATH
#define LTOR_POLICY_SUMMARY_PATH "apps/desktop/native/generated/policy_summary.json"
#endif

#ifndef LTOR_TOR_STATUS_PATH
#define LTOR_TOR_STATUS_PATH "apps/desktop/native/generated/tor_status.json"
#endif

#ifndef LTOR_TOR_RUNTIME_SUMMARY_PATH
#define LTOR_TOR_RUNTIME_SUMMARY_PATH "apps/desktop/native/generated/tor_runtime_summary.json"
#endif

#ifndef LTOR_START_PAGE_SUMMARY_PATH
#define LTOR_START_PAGE_SUMMARY_PATH "apps/desktop/native/generated/start_page_summary.json"
#endif

#ifndef LTOR_NEW_IDENTITY_SUMMARY_PATH
#define LTOR_NEW_IDENTITY_SUMMARY_PATH "apps/desktop/native/generated/new_identity_summary.json"
#endif

#ifndef LTOR_ENFORCEMENT_STATE_PATH
#define LTOR_ENFORCEMENT_STATE_PATH "apps/desktop/native/generated/enforcement_state.json"
#endif

#ifndef LTOR_ACTION_GATE_SUMMARY_PATH
#define LTOR_ACTION_GATE_SUMMARY_PATH "apps/desktop/native/generated/action_gate_summary.json"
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

void apply_policy_summary(AppConfig& config, const PolicySummary& summary) {
  config.tor_required = summary.tor_required;
  config.clearnet_fallback_allowed = summary.clearnet_fallback_allowed;
  config.webrtc_enabled = summary.webrtc_enabled;
  config.telemetry_enabled = summary.telemetry_enabled;
  config.extensions_enabled = summary.extensions_enabled;
  config.wipe_on_close = summary.wipe_on_close;
  config.policy_summary = summary;
}

}  // namespace

AppConfig load_default_app_config() {
  AppConfig config{
      "Lethe Browser",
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
      default_policy_summary(),
      default_tor_status_summary(),
      default_tor_runtime_summary(),
      default_new_identity_summary(),
      default_enforcement_state_summary(),
      default_action_gate_summary(),
      default_start_page_summary(),
  };

  const auto bridge = load_policy_summary(LTOR_POLICY_SUMMARY_PATH);
  apply_policy_summary(config, bridge.summary);

  const auto tor_bridge = load_tor_status_summary(LTOR_TOR_STATUS_PATH);
  config.tor_status_summary = tor_bridge.summary;

  const auto tor_runtime_bridge = load_tor_runtime_summary(LTOR_TOR_RUNTIME_SUMMARY_PATH);
  config.tor_runtime_summary = tor_runtime_bridge.summary;

  const auto identity_bridge = load_new_identity_summary(LTOR_NEW_IDENTITY_SUMMARY_PATH);
  config.new_identity_summary = identity_bridge.summary;

  const auto enforcement_bridge = load_enforcement_state_summary(LTOR_ENFORCEMENT_STATE_PATH);
  config.enforcement_state_summary = enforcement_bridge.summary;

  const auto action_gate_bridge = load_action_gate_summary(LTOR_ACTION_GATE_SUMMARY_PATH);
  config.action_gate_summary = action_gate_bridge.summary;

  const auto start_page_bridge = load_start_page_summary(LTOR_START_PAGE_SUMMARY_PATH);
  config.start_page_summary = start_page_bridge.summary;
  return config;
}

bool is_safe_default_policy(const AppConfig& config) {
  return is_safe_policy_summary(config.policy_summary) && config.tor_required &&
         !config.clearnet_fallback_allowed && !config.persist_history &&
         !config.persist_cookies && !config.persist_cache && !config.save_passwords &&
         !config.autofill_enabled && !config.webrtc_enabled && !config.telemetry_enabled &&
         !config.extensions_enabled && config.wipe_on_close;
}

std::string bool_label(bool value) {
  return value ? "true" : "false";
}

}  // namespace ltor_desktop
