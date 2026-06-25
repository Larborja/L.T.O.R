#pragma once

#include <string>

namespace ltor_desktop {

struct EnforcementStateSummary {
  std::string enforcement_state;
  bool policy_loaded;
  bool tor_required;
  std::string tor_status;
  bool can_browse;
  bool can_navigate;
  bool can_download;
  bool new_identity_allowed;
  bool shutdown_allowed;
  bool policy_reload_allowed;
  std::string new_identity_state;
  std::string failure_message;
  std::string user_safe_message;
  bool placeholder_only;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct EnforcementStateBridgeLoadResult {
  EnforcementStateSummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

EnforcementStateSummary default_enforcement_state_summary();

EnforcementStateBridgeLoadResult load_enforcement_state_summary(const std::string& json_path);

std::string enforcement_state_display_label(const EnforcementStateSummary& summary);

}  // namespace ltor_desktop
