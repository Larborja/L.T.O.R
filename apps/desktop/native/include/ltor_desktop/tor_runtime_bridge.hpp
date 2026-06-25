#pragma once

#include <cstdint>
#include <string>

namespace ltor_desktop {

struct TorRuntimeSummary {
  bool runtime_enabled_by_env;
  bool tor_binary_configured;
  std::string socks_host;
  std::uint16_t socks_port;
  std::string launch_phase;
  std::string bootstrap_status;
  bool process_id_present;
  std::string user_safe_message;
  std::string internal_reason_code;
  bool no_guaranteed_anonymity_claim;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct TorRuntimeBridgeLoadResult {
  TorRuntimeSummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

TorRuntimeSummary default_tor_runtime_summary();

TorRuntimeBridgeLoadResult load_tor_runtime_summary(const std::string& json_path);

std::string tor_runtime_display_label(const TorRuntimeSummary& summary);

}  // namespace ltor_desktop
