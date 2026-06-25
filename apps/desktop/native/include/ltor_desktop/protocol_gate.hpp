#pragma once

#include <iosfwd>
#include <string>
#include <utility>
#include <vector>

#include "ltor_desktop/action_gate_bridge.hpp"
#include "ltor_desktop/cef_hook_interfaces.hpp"

namespace ltor_desktop {

struct ProtocolGateRequest {
  std::string target_url;
  std::string normalized_target;
  std::string protocol_scheme;
  std::string source_url;
  bool user_gesture = true;
  std::string tor_readiness_state = "not_configured";
  bool local_dev_mode_enabled = false;
  bool is_internal_source = false;
};

struct ProtocolGateDecision {
  CefHookDecision decision;
  std::string reason_code;
  std::string user_safe_message;
  std::string protocol_scheme;
  std::string normalized_url;
  bool tor_readiness_required;
  bool session_wipe_blocks_action;
  bool placeholder_only;
};

class ProtocolGate {
 public:
  explicit ProtocolGate(ActionGateSummary gate_summary);

  ProtocolGateDecision evaluate_protocol_request_placeholder(
      const ProtocolGateRequest& request) const;

  ProtocolGateDecision on_before_external_protocol_placeholder(
      const ProtocolGateRequest& request) const;

  const ActionGateSummary& gate_summary() const;

  static std::string normalize_url(const std::string& url);
  static std::string extract_scheme(const std::string& url);
  static bool is_external_app_scheme(const std::string& scheme, const std::string& url);
  static bool is_unsafe_scheme(const std::string& scheme, const std::string& url);
  static bool is_ltor_local_start_page_url(const std::string& normalized_url);

 private:
  ProtocolGateDecision make_decision(const ProtocolGateRequest& request,
                                     CefHookDecision decision,
                                     const std::string& reason_code,
                                     const std::string& user_safe_message,
                                     bool tor_readiness_required) const;

  ActionGateSummary gate_summary_;
  CefPlaceholderHookHandler hook_handler_;
};

std::vector<std::pair<std::string, ProtocolGateRequest>> sample_protocol_gate_requests();

void print_sample_protocol_gate_decisions(std::ostream& output,
                                          const ActionGateSummary& gate_summary);

}  // namespace ltor_desktop
