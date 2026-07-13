#include "ltor_cef/cef_media_device_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_media_device_permission_decision_label(CefMediaDevicePermissionDecision decision) {
  switch (decision) {
    case CefMediaDevicePermissionDecision::Deny:
      return "deny";
    case CefMediaDevicePermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_media_device_operation_label(CefMediaDeviceOperation operation) {
  switch (operation) {
    case CefMediaDeviceOperation::Camera:
      return "camera";
    case CefMediaDeviceOperation::Microphone:
      return "microphone";
    case CefMediaDeviceOperation::AudioCapture:
      return "audio_capture";
    case CefMediaDeviceOperation::VideoCapture:
      return "video_capture";
    case CefMediaDeviceOperation::ScreenCapture:
      return "screen_capture";
    case CefMediaDeviceOperation::DisplayCapture:
      return "display_capture";
    case CefMediaDeviceOperation::DeviceEnumeration:
      return "device_enumeration";
    case CefMediaDeviceOperation::GetUserMedia:
      return "get_user_media";
    case CefMediaDeviceOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefMediaDevicePolicySummary build_cef_media_device_policy_summary() {
  return apply_cef_media_device_scaffold_defaults(CefMediaDevicePolicyScaffold::locked_defaults());
}

CefMediaDevicePolicySummary apply_cef_media_device_scaffold_defaults(
    CefMediaDevicePolicySummary summary) {
  summary.cef_media_device_policy_present = true;
  summary.cef_media_device_permission_default = "deny";
  summary.cef_media_device_permission_enforcement_mode = "locked_scaffold";
  summary.cef_media_device_handler_hook_wired = false;
  summary.cef_media_device_camera_allowed = false;
  summary.cef_media_device_microphone_allowed = false;
  summary.cef_media_device_audio_capture_allowed = false;
  summary.cef_media_device_video_capture_allowed = false;
  summary.cef_media_device_screen_capture_allowed = false;
  summary.cef_media_device_display_capture_allowed = false;
  summary.cef_media_device_enumeration_allowed = false;
  summary.cef_media_device_get_user_media_allowed = false;
  summary.cef_media_device_native_prompt_allowed = false;
  summary.cef_media_device_macos_privacy_permissions_requested = false;
  summary.cef_media_device_permission_allows_media_devices = false;
  return summary;
}

void print_cef_media_device_policy_report(std::ostream& output,
                                          const CefMediaDevicePolicySummary& summary) {
  output << "\n== CEF media device policy (locked scaffold) ==\n";
  output << "  cef_media_device_policy_present: "
         << (summary.cef_media_device_policy_present ? "true" : "false") << '\n';
  output << "  cef_media_device_permission_default: " << summary.cef_media_device_permission_default
         << '\n';
  output << "  cef_media_device_permission_enforcement_mode: "
         << summary.cef_media_device_permission_enforcement_mode << '\n';
  output << "  cef_media_device_handler_hook_wired: "
         << (summary.cef_media_device_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_media_device_camera_allowed: "
         << (summary.cef_media_device_camera_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_microphone_allowed: "
         << (summary.cef_media_device_microphone_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_audio_capture_allowed: "
         << (summary.cef_media_device_audio_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_video_capture_allowed: "
         << (summary.cef_media_device_video_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_screen_capture_allowed: "
         << (summary.cef_media_device_screen_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_display_capture_allowed: "
         << (summary.cef_media_device_display_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_enumeration_allowed: "
         << (summary.cef_media_device_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_get_user_media_allowed: "
         << (summary.cef_media_device_get_user_media_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_native_prompt_allowed: "
         << (summary.cef_media_device_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_media_device_macos_privacy_permissions_requested: "
         << (summary.cef_media_device_macos_privacy_permissions_requested ? "true" : "false")
         << '\n';
  output << "  cef_media_device_permission_allows_media_devices: "
         << (summary.cef_media_device_permission_allows_media_devices ? "true" : "false") << '\n';
  output << "  Note: media device policy is scaffolded only; media-device callbacks are not "
            "wired.\n";
  output << "  Note: camera, microphone, capture, enumeration, and getUserMedia are denied by "
            "default.\n";
  output << "  Note: no native camera/microphone/screen permission prompts in private alpha.\n";
  output << "  Note: no macOS privacy permissions are requested by L.T.O.R in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefMediaDevicePolicySummary CefMediaDevicePolicyScaffold::locked_defaults() {
  CefMediaDevicePolicySummary summary;
  summary.cef_media_device_policy_present = true;
  return apply_cef_media_device_scaffold_defaults(std::move(summary));
}

bool CefMediaDevicePolicyScaffold::denies_media_devices_by_default(
    const CefMediaDevicePolicySummary& summary) {
  return summary.cef_media_device_policy_present
         && summary.cef_media_device_permission_default == "deny"
         && summary.cef_media_device_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_media_device_handler_hook_wired
         && !summary.cef_media_device_camera_allowed
         && !summary.cef_media_device_microphone_allowed
         && !summary.cef_media_device_audio_capture_allowed
         && !summary.cef_media_device_video_capture_allowed
         && !summary.cef_media_device_screen_capture_allowed
         && !summary.cef_media_device_display_capture_allowed
         && !summary.cef_media_device_enumeration_allowed
         && !summary.cef_media_device_get_user_media_allowed
         && !summary.cef_media_device_native_prompt_allowed
         && !summary.cef_media_device_macos_privacy_permissions_requested
         && !summary.cef_media_device_permission_allows_media_devices;
}

namespace {

CefMediaDevicePlaceholderResult make_deny_result(CefMediaDeviceOperation operation,
                                               const std::string& reason_code,
                                               const std::string& user_safe_message) {
  return CefMediaDevicePlaceholderResult{
      CefMediaDevicePermissionDecision::Deny,
      operation,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
      false,
  };
}

const char* media_device_deny_message(CefMediaDeviceOperation operation) {
  switch (operation) {
    case CefMediaDeviceOperation::Camera:
      return "Camera access is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::Microphone:
      return "Microphone access is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::AudioCapture:
      return "Audio capture is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::VideoCapture:
      return "Video capture is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::ScreenCapture:
      return "Screen capture is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::DisplayCapture:
      return "Display capture is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::DeviceEnumeration:
      return "Media device enumeration is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::GetUserMedia:
      return "getUserMedia is blocked by default in the private alpha scaffold.";
    case CefMediaDeviceOperation::Unknown:
      return "Media device access is blocked by default in the private alpha scaffold.";
  }
  return "Media device access is blocked by default in the private alpha scaffold.";
}

std::string media_device_reason_code(CefMediaDeviceOperation operation) {
  return std::string("media_device_") + cef_media_device_operation_label(operation)
         + "_denied_default";
}

}  // namespace

CefMediaDevicePlaceholderResult CefMediaDevicePolicyScaffold::evaluate_media_device_request_placeholder(
    CefMediaDeviceOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      operation,
      media_device_reason_code(operation),
      media_device_deny_message(operation));
}

CefMediaDevicePlaceholderResult CefMediaDevicePolicyScaffold::evaluate_get_user_media_placeholder(
    const std::string& origin_label,
    bool audio_requested,
    bool video_requested) {
  (void)origin_label;
  (void)audio_requested;
  (void)video_requested;
  return make_deny_result(
      CefMediaDeviceOperation::GetUserMedia,
      "media_device_get_user_media_denied_default",
      "getUserMedia is blocked by default in the private alpha scaffold.");
}

CefMediaDevicePlaceholderResult CefMediaDevicePolicyScaffold::evaluate_device_enumeration_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(
      CefMediaDeviceOperation::DeviceEnumeration,
      "media_device_enumeration_denied_default",
      "Media device enumeration is blocked by default in the private alpha scaffold.");
}

CefMediaDevicePlaceholderResult CefMediaDevicePolicyScaffold::evaluate_screen_capture_placeholder(
    const std::string& origin_label,
    bool display_capture) {
  (void)origin_label;
  const auto operation =
      display_capture ? CefMediaDeviceOperation::DisplayCapture
                      : CefMediaDeviceOperation::ScreenCapture;
  return make_deny_result(
      operation,
      media_device_reason_code(operation),
      media_device_deny_message(operation));
}

}  // namespace ltor_cef
