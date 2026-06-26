#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// General permission request decision for CEF scaffolding (not live enforcement).
enum class CefPermissionRequestDecision {
  Deny,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Browser permission kind for placeholder evaluation.
enum class CefPermissionRequestKind {
  Geolocation,
  Notifications,
  Camera,
  Microphone,
  MediaCapture,
  Midi,
  Sensors,
  PointerLock,
  Fullscreen,
  BackgroundSync,
  PersistentStorage,
  IdleDetection,
  Serial,
  Hid,
  Bluetooth,
  Unknown,
};

const char* cef_permission_request_decision_label(CefPermissionRequestDecision decision);

const char* cef_permission_request_kind_label(CefPermissionRequestKind kind);

/// Locked general permission-request policy diagnostics (not wired to live CEF callbacks).
struct CefPermissionRequestPolicySummary {
  bool cef_permission_request_policy_present = true;
  std::string cef_permission_request_default = "deny";
  std::string cef_permission_request_enforcement_mode = "locked_scaffold";
  bool cef_permission_request_handler_hook_wired = false;
  bool cef_permission_request_geolocation_allowed = false;
  bool cef_permission_request_notifications_allowed = false;
  bool cef_permission_request_camera_allowed = false;
  bool cef_permission_request_microphone_allowed = false;
  bool cef_permission_request_media_capture_allowed = false;
  bool cef_permission_request_midi_allowed = false;
  bool cef_permission_request_sensors_allowed = false;
  bool cef_permission_request_pointer_lock_allowed = false;
  bool cef_permission_request_fullscreen_allowed = false;
  bool cef_permission_request_background_sync_allowed = false;
  bool cef_permission_request_persistent_storage_allowed = false;
  bool cef_permission_request_idle_detection_allowed = false;
  bool cef_permission_request_serial_allowed = false;
  bool cef_permission_request_hid_allowed = false;
  bool cef_permission_request_bluetooth_allowed = false;
  bool cef_permission_request_native_prompt_allowed = false;
  bool cef_permission_request_allows_permissions = false;
};

/// Result from placeholder permission request evaluation.
struct CefPermissionRequestPlaceholderResult {
  CefPermissionRequestDecision decision = CefPermissionRequestDecision::Deny;
  CefPermissionRequestKind kind = CefPermissionRequestKind::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool permission_granted = false;
  bool native_prompt_shown = false;
};

CefPermissionRequestPolicySummary build_cef_permission_request_policy_summary();

CefPermissionRequestPolicySummary apply_cef_permission_request_scaffold_defaults(
    CefPermissionRequestPolicySummary summary);

void print_cef_permission_request_policy_report(std::ostream& output,
                                                const CefPermissionRequestPolicySummary& summary);

/// Documents future CefPermissionHandler wiring without showing native prompts.
class CefPermissionRequestPolicyScaffold {
 public:
  static CefPermissionRequestPolicySummary locked_defaults();

  /// Returns true when default policy denies permission requests for private alpha.
  static bool denies_permission_requests_by_default(
      const CefPermissionRequestPolicySummary& summary);

  /// Placeholder permission request check (always deny under locked defaults).
  static CefPermissionRequestPlaceholderResult evaluate_permission_request_placeholder(
      CefPermissionRequestKind kind,
      const std::string& origin_label = "");

  /// Placeholder camera/microphone/media capture check (always deny under locked defaults).
  static CefPermissionRequestPlaceholderResult evaluate_media_permission_placeholder(
      CefPermissionRequestKind kind,
      const std::string& origin_label = "");

  /// Placeholder unknown permission check (always deny under locked defaults).
  static CefPermissionRequestPlaceholderResult evaluate_unknown_permission_placeholder(
      const std::string& permission_name = "");
};

}  // namespace ltor_cef
