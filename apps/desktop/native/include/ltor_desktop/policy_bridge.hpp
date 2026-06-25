#pragma once

#include <cstdint>
#include <string>

namespace ltor_desktop {

struct PolicySummary {
  std::string app_name;
  std::string security_level;
  bool tor_required;
  bool clearnet_fallback_allowed;
  bool wipe_on_close;
  bool telemetry_enabled;
  bool extensions_enabled;
  bool webrtc_enabled;
  bool tracker_blocking_enabled;
  bool site_isolation_enabled;
  std::string fingerprint_protection_level;
  std::string tor_socks_host;
  std::uint16_t tor_socks_port;
  std::string privacy_disclaimer;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct PolicyBridgeLoadResult {
  PolicySummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

PolicyBridgeLoadResult load_policy_summary(const std::string& json_path);

PolicySummary default_policy_summary();

bool is_safe_policy_summary(const PolicySummary& summary);

}  // namespace ltor_desktop
