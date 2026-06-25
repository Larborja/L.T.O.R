#pragma once

#include <string>
#include <vector>

namespace ltor_desktop {

struct NewIdentitySummary {
  bool request_allowed;
  std::string current_session_state;
  std::string new_identity_state;
  std::vector<std::string> planned_steps;
  bool requires_tor_circuit_reset;
  bool requires_storage_wipe;
  bool requires_site_context_wipe;
  std::string user_safe_warning;
  bool placeholder_only;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct NewIdentityBridgeLoadResult {
  NewIdentitySummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

NewIdentitySummary default_new_identity_summary();

NewIdentityBridgeLoadResult load_new_identity_summary(const std::string& json_path);

}  // namespace ltor_desktop
