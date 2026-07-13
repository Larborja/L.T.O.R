#include "ltor_cef/cef_permission_request_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_permission_request_decision_label(CefPermissionRequestDecision decision) {
  switch (decision) {
    case CefPermissionRequestDecision::Deny:
      return "deny";
    case CefPermissionRequestDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_permission_request_kind_label(CefPermissionRequestKind kind) {
  switch (kind) {
    case CefPermissionRequestKind::Geolocation:
      return "geolocation";
    case CefPermissionRequestKind::Notifications:
      return "notifications";
    case CefPermissionRequestKind::Camera:
      return "camera";
    case CefPermissionRequestKind::Microphone:
      return "microphone";
    case CefPermissionRequestKind::MediaCapture:
      return "media_capture";
    case CefPermissionRequestKind::Midi:
      return "midi";
    case CefPermissionRequestKind::Sensors:
      return "sensors";
    case CefPermissionRequestKind::PointerLock:
      return "pointer_lock";
    case CefPermissionRequestKind::Fullscreen:
      return "fullscreen";
    case CefPermissionRequestKind::BackgroundSync:
      return "background_sync";
    case CefPermissionRequestKind::PersistentStorage:
      return "persistent_storage";
    case CefPermissionRequestKind::IdleDetection:
      return "idle_detection";
    case CefPermissionRequestKind::Serial:
      return "serial";
    case CefPermissionRequestKind::Hid:
      return "hid";
    case CefPermissionRequestKind::Bluetooth:
      return "bluetooth";
    case CefPermissionRequestKind::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefPermissionRequestPolicySummary build_cef_permission_request_policy_summary() {
  return apply_cef_permission_request_scaffold_defaults(
      CefPermissionRequestPolicyScaffold::locked_defaults());
}

CefPermissionRequestPolicySummary apply_cef_permission_request_scaffold_defaults(
    CefPermissionRequestPolicySummary summary) {
  summary.cef_permission_request_policy_present = true;
  summary.cef_permission_request_default = "deny";
  summary.cef_permission_request_enforcement_mode = "locked_scaffold";
  summary.cef_permission_request_handler_hook_wired = false;
  summary.cef_permission_request_geolocation_allowed = false;
  summary.cef_permission_request_notifications_allowed = false;
  summary.cef_permission_request_camera_allowed = false;
  summary.cef_permission_request_microphone_allowed = false;
  summary.cef_permission_request_media_capture_allowed = false;
  summary.cef_permission_request_midi_allowed = false;
  summary.cef_permission_request_sensors_allowed = false;
  summary.cef_permission_request_pointer_lock_allowed = false;
  summary.cef_permission_request_fullscreen_allowed = false;
  summary.cef_permission_request_background_sync_allowed = false;
  summary.cef_permission_request_persistent_storage_allowed = false;
  summary.cef_permission_request_idle_detection_allowed = false;
  summary.cef_permission_request_serial_allowed = false;
  summary.cef_permission_request_hid_allowed = false;
  summary.cef_permission_request_bluetooth_allowed = false;
  summary.cef_permission_request_native_prompt_allowed = false;
  summary.cef_permission_request_allows_permissions = false;
  return summary;
}

void print_cef_permission_request_policy_report(
    std::ostream& output,
    const CefPermissionRequestPolicySummary& summary) {
  output << "\n== CEF permission request policy (locked scaffold) ==\n";
  output << "  cef_permission_request_policy_present: "
         << (summary.cef_permission_request_policy_present ? "true" : "false") << '\n';
  output << "  cef_permission_request_default: " << summary.cef_permission_request_default
         << '\n';
  output << "  cef_permission_request_enforcement_mode: "
         << summary.cef_permission_request_enforcement_mode << '\n';
  output << "  cef_permission_request_handler_hook_wired: "
         << (summary.cef_permission_request_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_permission_request_geolocation_allowed: "
         << (summary.cef_permission_request_geolocation_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_notifications_allowed: "
         << (summary.cef_permission_request_notifications_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_camera_allowed: "
         << (summary.cef_permission_request_camera_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_microphone_allowed: "
         << (summary.cef_permission_request_microphone_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_media_capture_allowed: "
         << (summary.cef_permission_request_media_capture_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_midi_allowed: "
         << (summary.cef_permission_request_midi_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_sensors_allowed: "
         << (summary.cef_permission_request_sensors_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_pointer_lock_allowed: "
         << (summary.cef_permission_request_pointer_lock_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_fullscreen_allowed: "
         << (summary.cef_permission_request_fullscreen_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_background_sync_allowed: "
         << (summary.cef_permission_request_background_sync_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_persistent_storage_allowed: "
         << (summary.cef_permission_request_persistent_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_idle_detection_allowed: "
         << (summary.cef_permission_request_idle_detection_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_serial_allowed: "
         << (summary.cef_permission_request_serial_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_hid_allowed: "
         << (summary.cef_permission_request_hid_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_bluetooth_allowed: "
         << (summary.cef_permission_request_bluetooth_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_native_prompt_allowed: "
         << (summary.cef_permission_request_native_prompt_allowed ? "true" : "false") << '\n';
  output << "  cef_permission_request_allows_permissions: "
         << (summary.cef_permission_request_allows_permissions ? "true" : "false") << '\n';
  output << "  Note: permission request policy is scaffolded only; CefPermissionHandler "
            "callbacks are not wired.\n";
  output << "  Note: geolocation, notifications, media, sensors, and device permissions are "
            "denied by default.\n";
  output << "  Note: no native permission prompts in private alpha.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefPermissionRequestPolicySummary CefPermissionRequestPolicyScaffold::locked_defaults() {
  CefPermissionRequestPolicySummary summary;
  summary.cef_permission_request_policy_present = true;
  return apply_cef_permission_request_scaffold_defaults(std::move(summary));
}

bool CefPermissionRequestPolicyScaffold::denies_permission_requests_by_default(
    const CefPermissionRequestPolicySummary& summary) {
  return summary.cef_permission_request_policy_present
         && summary.cef_permission_request_default == "deny"
         && summary.cef_permission_request_enforcement_mode == "locked_scaffold"
         && !summary.cef_permission_request_handler_hook_wired
         && !summary.cef_permission_request_geolocation_allowed
         && !summary.cef_permission_request_notifications_allowed
         && !summary.cef_permission_request_camera_allowed
         && !summary.cef_permission_request_microphone_allowed
         && !summary.cef_permission_request_media_capture_allowed
         && !summary.cef_permission_request_midi_allowed
         && !summary.cef_permission_request_sensors_allowed
         && !summary.cef_permission_request_pointer_lock_allowed
         && !summary.cef_permission_request_fullscreen_allowed
         && !summary.cef_permission_request_background_sync_allowed
         && !summary.cef_permission_request_persistent_storage_allowed
         && !summary.cef_permission_request_idle_detection_allowed
         && !summary.cef_permission_request_serial_allowed
         && !summary.cef_permission_request_hid_allowed
         && !summary.cef_permission_request_bluetooth_allowed
         && !summary.cef_permission_request_native_prompt_allowed
         && !summary.cef_permission_request_allows_permissions;
}

namespace {

CefPermissionRequestPlaceholderResult make_deny_result(CefPermissionRequestKind kind,
                                                       const std::string& reason_code,
                                                       const std::string& user_safe_message) {
  return CefPermissionRequestPlaceholderResult{
      CefPermissionRequestDecision::Deny,
      kind,
      reason_code,
      user_safe_message,
      true,
      false,
      false,
  };
}

const char* permission_deny_message(CefPermissionRequestKind kind) {
  switch (kind) {
    case CefPermissionRequestKind::Geolocation:
      return "Geolocation permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Notifications:
      return "Notification permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Camera:
      return "Camera permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Microphone:
      return "Microphone permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::MediaCapture:
      return "Media capture permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Midi:
      return "MIDI permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Sensors:
      return "Sensor permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::PointerLock:
      return "Pointer lock permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Fullscreen:
      return "Fullscreen permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::BackgroundSync:
      return "Background sync permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::PersistentStorage:
      return "Persistent storage permission is blocked by default in the private alpha "
             "scaffold.";
    case CefPermissionRequestKind::IdleDetection:
      return "Idle detection permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Serial:
      return "Serial device permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Hid:
      return "HID device permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Bluetooth:
      return "Bluetooth permission is blocked by default in the private alpha scaffold.";
    case CefPermissionRequestKind::Unknown:
      return "Permission request is blocked by default in the private alpha scaffold.";
  }
  return "Permission request is blocked by default in the private alpha scaffold.";
}

std::string permission_reason_code(CefPermissionRequestKind kind) {
  return std::string("permission_") + cef_permission_request_kind_label(kind) + "_denied_default";
}

}  // namespace

CefPermissionRequestPlaceholderResult
CefPermissionRequestPolicyScaffold::evaluate_permission_request_placeholder(
    CefPermissionRequestKind kind,
    const std::string& origin_label) {
  (void)origin_label;
  return make_deny_result(kind, permission_reason_code(kind), permission_deny_message(kind));
}

CefPermissionRequestPlaceholderResult
CefPermissionRequestPolicyScaffold::evaluate_media_permission_placeholder(
    CefPermissionRequestKind kind,
    const std::string& origin_label) {
  (void)origin_label;
  if (kind != CefPermissionRequestKind::Camera && kind != CefPermissionRequestKind::Microphone
      && kind != CefPermissionRequestKind::MediaCapture) {
    kind = CefPermissionRequestKind::MediaCapture;
  }
  return make_deny_result(
      kind,
      permission_reason_code(kind),
      "Camera, microphone, and media capture permissions are blocked by default in the private "
      "alpha scaffold.");
}

CefPermissionRequestPlaceholderResult
CefPermissionRequestPolicyScaffold::evaluate_unknown_permission_placeholder(
    const std::string& permission_name) {
  (void)permission_name;
  return make_deny_result(
      CefPermissionRequestKind::Unknown,
      "permission_unknown_denied_default",
      "Unknown permission requests are blocked by default in the private alpha scaffold.");
}

}  // namespace ltor_cef
