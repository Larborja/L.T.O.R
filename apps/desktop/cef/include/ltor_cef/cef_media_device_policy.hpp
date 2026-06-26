#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Media device permission decision for CEF scaffolding (not live enforcement).
enum class CefMediaDevicePermissionDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Media device operation kind for placeholder evaluation.
enum class CefMediaDeviceOperation {
  Camera,
  Microphone,
  AudioCapture,
  VideoCapture,
  ScreenCapture,
  DisplayCapture,
  DeviceEnumeration,
  GetUserMedia,
  Unknown,
};

const char* cef_media_device_permission_decision_label(CefMediaDevicePermissionDecision decision);

const char* cef_media_device_operation_label(CefMediaDeviceOperation operation);

/// Locked media-device policy diagnostics (not wired to live CEF callbacks).
struct CefMediaDevicePolicySummary {
  bool cef_media_device_policy_present = true;
  std::string cef_media_device_permission_default = "deny";
  std::string cef_media_device_permission_enforcement_mode = "locked_scaffold";
  bool cef_media_device_handler_hook_wired = false;
  bool cef_media_device_camera_allowed = false;
  bool cef_media_device_microphone_allowed = false;
  bool cef_media_device_audio_capture_allowed = false;
  bool cef_media_device_video_capture_allowed = false;
  bool cef_media_device_screen_capture_allowed = false;
  bool cef_media_device_display_capture_allowed = false;
  bool cef_media_device_enumeration_allowed = false;
  bool cef_media_device_get_user_media_allowed = false;
  bool cef_media_device_native_prompt_allowed = false;
  bool cef_media_device_macos_privacy_permissions_requested = false;
  bool cef_media_device_permission_allows_media_devices = false;
};

/// Result from placeholder media-device evaluation.
struct CefMediaDevicePlaceholderResult {
  CefMediaDevicePermissionDecision decision = CefMediaDevicePermissionDecision::Deny;
  CefMediaDeviceOperation operation = CefMediaDeviceOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool media_access_allowed = false;
  bool native_prompt_shown = false;
  bool macos_privacy_permission_requested = false;
};

CefMediaDevicePolicySummary build_cef_media_device_policy_summary();

CefMediaDevicePolicySummary apply_cef_media_device_scaffold_defaults(
    CefMediaDevicePolicySummary summary);

void print_cef_media_device_policy_report(std::ostream& output,
                                        const CefMediaDevicePolicySummary& summary);

/// Documents future media-device / getUserMedia wiring without native prompts.
class CefMediaDevicePolicyScaffold {
 public:
  static CefMediaDevicePolicySummary locked_defaults();

  /// Returns true when default policy denies media-device access for private alpha.
  static bool denies_media_devices_by_default(const CefMediaDevicePolicySummary& summary);

  /// Placeholder media-device request check (always deny under locked defaults).
  static CefMediaDevicePlaceholderResult evaluate_media_device_request_placeholder(
      CefMediaDeviceOperation operation,
      const std::string& origin_label = "");

  /// Placeholder getUserMedia check (always deny under locked defaults).
  static CefMediaDevicePlaceholderResult evaluate_get_user_media_placeholder(
      const std::string& origin_label = "",
      bool audio_requested = false,
      bool video_requested = false);

  /// Placeholder enumerateDevices check (always deny under locked defaults).
  static CefMediaDevicePlaceholderResult evaluate_device_enumeration_placeholder(
      const std::string& origin_label = "");

  /// Placeholder screen/display capture check (always deny under locked defaults).
  static CefMediaDevicePlaceholderResult evaluate_screen_capture_placeholder(
      const std::string& origin_label = "",
      bool display_capture = false);
};

}  // namespace ltor_cef
