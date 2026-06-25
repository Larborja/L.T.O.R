#pragma once

#include <cstdint>
#include <string>

namespace ltor_desktop {

struct TorStatusSummary {
  bool tor_required;
  std::string tor_status;
  std::uint8_t bootstrap_percent;
  std::string bootstrap_phase;
  std::string socks_host;
  std::uint16_t socks_port;
  std::string error_message;
  std::string user_safe_message;
  bool can_browse;
  std::string bridge_mode;
  bool loaded_from_bridge;
};

struct TorStatusBridgeLoadResult {
  TorStatusSummary summary;
  bool used_fallback_defaults;
  std::string source_label;
};

TorStatusSummary default_tor_status_summary();

TorStatusBridgeLoadResult load_tor_status_summary(const std::string& json_path);

std::string tor_status_display_label(const TorStatusSummary& summary);

}  // namespace ltor_desktop
