#pragma once

#include <string>

namespace ltor_desktop {

struct StartPageSummary {
  std::string page_state;
  bool browsing_locked;
  std::string tor_status;
  std::string tor_runtime_reason;
  std::string enforcement_state;
  std::string navigation_decision;
  std::string navigation_reason;
  std::string security_level;
  std::string new_identity_state;
  std::string user_facing_title;
  std::string user_facing_message;
  std::string primary_action_label;
  std::string secondary_action_label;
  std::string warning_disclaimer;
  std::string internal_reason_code;
  bool placeholder_only;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct StartPageBridgeLoadResult {
  StartPageSummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

StartPageSummary default_start_page_summary();

StartPageBridgeLoadResult load_start_page_summary(const std::string& json_path);

std::string start_page_display_label(const StartPageSummary& summary);

}  // namespace ltor_desktop
