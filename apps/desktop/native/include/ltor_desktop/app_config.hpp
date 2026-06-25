#pragma once

#include <string>

#include "ltor_desktop/policy_bridge.hpp"
#include "ltor_desktop/new_identity_bridge.hpp"
#include "ltor_desktop/navigation_bridge.hpp"
#include "ltor_desktop/start_page_bridge.hpp"
#include "ltor_desktop/tor_runtime_bridge.hpp"
#include "ltor_desktop/tor_status_bridge.hpp"
#include "ltor_desktop/enforcement_state_bridge.hpp"
#include "ltor_desktop/action_gate_bridge.hpp"

namespace ltor_desktop {

struct AppConfig {
  std::string app_name;
  std::string version;
  std::string default_url;
  std::string ui_entry_point;
  std::string cef_root;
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
  bool cef_sdk_configured;
  PolicySummary policy_summary;
  TorStatusSummary tor_status_summary;
  TorRuntimeSummary tor_runtime_summary;
  NewIdentitySummary new_identity_summary;
  EnforcementStateSummary enforcement_state_summary;
  ActionGateSummary action_gate_summary;
  StartPageSummary start_page_summary;
};

AppConfig load_default_app_config();

bool is_safe_default_policy(const AppConfig& config);

std::string bool_label(bool value);

}  // namespace ltor_desktop
