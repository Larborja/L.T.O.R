#pragma once

#include <iosfwd>
#include <string>
#include <utility>
#include <vector>

#include "ltor_desktop/action_gate_bridge.hpp"
#include "ltor_desktop/cef_hook_interfaces.hpp"

namespace ltor_desktop {

struct PermissionGateRequest {
  std::string origin_url;
  std::string normalized_origin;
  std::string permission_kind;
  bool is_main_frame = true;
  bool user_gesture = true;
  std::string tor_readiness_state = "not_configured";
  bool local_dev_mode_enabled = false;
  bool is_internal_origin = false;
};

struct PopupGateRequest {
  std::string target_url;
  std::string normalized_target;
  std::string opener_url;
  bool user_gesture = true;
  std::string tor_readiness_state = "not_configured";
  bool local_dev_mode_enabled = false;
  bool is_internal_target = false;
};

struct PermissionGateDecision {
  CefHookDecision decision;
  std::string reason_code;
  std::string user_safe_message;
  std::string permission_kind;
  bool tor_readiness_required;
  bool session_wipe_blocks_action;
  bool placeholder_only;
};

class PermissionGate {
 public:
  explicit PermissionGate(ActionGateSummary gate_summary);

  PermissionGateDecision evaluate_permission_request_placeholder(
      const PermissionGateRequest& request) const;

  PermissionGateDecision on_before_permission_placeholder(
      const PermissionGateRequest& request) const;

  PermissionGateDecision evaluate_popup_request_placeholder(
      const PopupGateRequest& request) const;

  PermissionGateDecision on_before_popup_placeholder(
      const PopupGateRequest& request) const;

  const ActionGateSummary& gate_summary() const;

  static std::string normalize_url(const std::string& url);
  static std::string normalize_permission_kind(const std::string& kind);
  static bool is_sensitive_permission(const std::string& kind);
  static bool is_popup_permission_kind(const std::string& kind);
  static bool is_limited_dev_permission(const std::string& kind);
  static bool is_internal_browser_url(const std::string& normalized_url);
  static bool is_ltor_local_start_page_url(const std::string& normalized_url);
  static bool is_local_ui_dev_server_url(const std::string& normalized_url);

 private:
  PermissionGateDecision make_decision(const std::string& permission_kind,
                                       CefHookDecision decision,
                                       const std::string& reason_code,
                                       const std::string& user_safe_message,
                                       bool tor_readiness_required) const;

  ActionGateSummary gate_summary_;
  CefPlaceholderHookHandler hook_handler_;
};

std::vector<std::pair<std::string, PermissionGateRequest>> sample_permission_gate_requests();
std::vector<std::pair<std::string, PopupGateRequest>> sample_popup_gate_requests();

void print_sample_permission_gate_decisions(std::ostream& output,
                                            const ActionGateSummary& gate_summary);

}  // namespace ltor_desktop
