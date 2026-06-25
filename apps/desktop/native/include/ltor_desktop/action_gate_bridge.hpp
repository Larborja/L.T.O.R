#pragma once

#include <string>

namespace ltor_desktop {

struct ActionGateSummary {
  std::string enforcement_state;
  bool policy_loaded;
  bool policy_failed;
  std::string tor_status;
  bool tor_can_browse;
  bool session_wipe_in_progress;
  std::string sample_navigation_https_decision;
  std::string sample_navigation_https_reason;
  std::string sample_navigation_file_decision;
  std::string sample_navigation_file_reason;
  std::string sample_download_decision;
  std::string sample_download_reason;
  std::string sample_new_identity_decision;
  std::string sample_shutdown_decision;
  std::string sample_policy_reload_decision;
  bool placeholder_only;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct ActionGateBridgeLoadResult {
  ActionGateSummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

ActionGateSummary default_action_gate_summary();

ActionGateBridgeLoadResult load_action_gate_summary(const std::string& json_path);

}  // namespace ltor_desktop
