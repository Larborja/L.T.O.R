#include "ltor_cef/cef_fingerprint_preferences.hpp"

#include <ostream>

namespace ltor_cef {

CefFingerprintPreferencesSummary build_fingerprint_preferences_summary(
    const CefFingerprintBuildInput& input) {
  CefFingerprintPreferencesSummary summary;
  summary.fingerprint_mode =
      input.fingerprint_mode.empty() ? "standard" : input.fingerprint_mode;
  summary.security_level = input.security_level.empty() ? "standard" : input.security_level;

  if (summary.fingerprint_mode == "safer" || summary.fingerprint_mode == "safest") {
    summary.webgl_policy = "disabled";
    summary.canvas_policy =
        summary.fingerprint_mode == "safest" ? "disabled" : "restricted";
  }

  summary.intended_webgl_policy_flag =
      std::string("webgl_policy=") + summary.webgl_policy;
  return summary;
}

void print_fingerprint_preferences_report(std::ostream& output,
                                          const CefFingerprintPreferencesSummary& summary) {
  output << "\n== CEF fingerprint runtime preferences (scaffold) ==\n";
  output << "  fingerprint_mode: " << summary.fingerprint_mode << '\n';
  output << "  security_level: " << summary.security_level << '\n';
  output << "  webrtc_policy: " << summary.webrtc_policy << '\n';
  output << "  media_devices_policy: " << summary.media_devices_policy << '\n';
  output << "  geolocation_policy: " << summary.geolocation_policy << '\n';
  output << "  notifications_policy: " << summary.notifications_policy << '\n';
  output << "  clipboard_policy: " << summary.clipboard_policy << '\n';
  output << "  canvas_policy: " << summary.canvas_policy << '\n';
  output << "  webgl_policy: " << summary.webgl_policy << '\n';
  output << "  fingerprint_surface_reduction_enabled: "
         << (summary.fingerprint_surface_reduction_enabled ? "true" : "false") << '\n';
  output << "  complete_protection_claimed: "
         << (summary.complete_protection_claimed ? "true" : "false") << '\n';
  output << "  enforcement_phase: " << summary.enforcement_phase << '\n';
  output << "  runtime_enforcement_active: "
         << (summary.runtime_enforcement_active ? "true" : "false") << '\n';
  output << "  intended_disable_webrtc_flag: " << summary.intended_disable_webrtc_flag << '\n';
  output << "  intended_webgl_policy_flag: " << summary.intended_webgl_policy_flag << '\n';
  output << "  Note: preference flags are not applied until CefInitialize wiring exists.\n";
  output << "  Note: reduces fingerprinting surface; not complete protection.\n";
}

}  // namespace ltor_cef
