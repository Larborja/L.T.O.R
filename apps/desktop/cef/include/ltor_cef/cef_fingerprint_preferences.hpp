#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

struct CefFingerprintPreferencesSummary {
  std::string fingerprint_mode = "standard";
  std::string security_level = "standard";
  std::string webrtc_policy = "disabled";
  std::string media_devices_policy = "disabled";
  std::string geolocation_policy = "blocked_by_default";
  std::string notifications_policy = "blocked_by_default";
  std::string clipboard_policy = "deferred_placeholder";
  std::string canvas_policy = "restricted";
  std::string webgl_policy = "restricted";
  std::string language_policy = "normalized";
  std::string timezone_policy = "normalized";
  std::string user_agent_policy = "normalized";
  std::string hardware_concurrency_policy = "normalized";
  std::string device_memory_policy = "normalized";
  std::string fonts_policy = "restricted";
  bool fingerprint_surface_reduction_enabled = true;
  bool complete_protection_claimed = false;
  bool policy_planned = true;
  bool preference_scaffold_present = true;
  bool runtime_enforcement_active = false;
  std::string enforcement_phase = "not_complete_protection";
  std::string intended_disable_webrtc_flag = "--disable-webrtc";
  std::string intended_webgl_policy_flag = "webgl_policy=restricted";
};

struct CefFingerprintBuildInput {
  std::string fingerprint_mode = "standard";
  std::string security_level = "standard";
};

CefFingerprintPreferencesSummary build_fingerprint_preferences_summary(
    const CefFingerprintBuildInput& input);

void print_fingerprint_preferences_report(std::ostream& output,
                                          const CefFingerprintPreferencesSummary& summary);

}  // namespace ltor_cef
