#pragma once

#include <iosfwd>
#include <string>
#include <utility>
#include <vector>

#include "ltor_desktop/action_gate_bridge.hpp"
#include "ltor_desktop/cef_hook_interfaces.hpp"

namespace ltor_desktop {

/// Placeholder download request routed through the action gate hook adapter.
struct DownloadGateRequest {
  std::string raw_url;
  std::string normalized_url;
  std::string suggested_filename;
  std::string mime_type;
  long long content_length = -1;
  bool is_main_frame_initiated = true;
  bool user_initiated = true;
  std::string tor_readiness_state = "not_configured";
  bool is_internal_local_asset = false;
  bool same_session_resume = false;
  std::string target_directory_policy_label = "user_chosen_destination";
};

/// Decision returned from placeholder download gating (not active CEF enforcement).
struct DownloadGateDecision {
  CefHookDecision decision;
  std::string reason_code;
  std::string user_safe_message;
  std::string normalized_url;
  bool tor_readiness_required;
  bool session_wipe_blocks_action;
  bool placeholder_only;
  bool auto_open_allowed;
  bool metadata_persistence_allowed;
  std::string resume_mode;
};

/// Routes download requests through CefPlaceholderHookHandler / action gate adapter.
class DownloadGate {
 public:
  explicit DownloadGate(ActionGateSummary gate_summary);

  DownloadGateDecision evaluate_download_request_placeholder(
      const DownloadGateRequest& request) const;

  DownloadGateDecision on_before_download_placeholder(
      const DownloadGateRequest& request) const;

  const ActionGateSummary& gate_summary() const;

  static std::string normalize_url(const std::string& url);
  static bool is_internal_local_asset_url(const std::string& normalized_url);

 private:
  DownloadGateDecision from_hook_result(const CefHookDecisionResult& hook_result,
                                       const DownloadGateRequest& request,
                                       bool auto_open_allowed,
                                       bool metadata_persistence_allowed,
                                       const std::string& resume_mode) const;

  DownloadGateDecision make_decision(const DownloadGateRequest& request,
                                     CefHookDecision decision,
                                     const std::string& reason_code,
                                     const std::string& user_safe_message,
                                     bool tor_readiness_required) const;

  ActionGateSummary gate_summary_;
  CefPlaceholderHookHandler hook_handler_;
};

std::vector<std::pair<std::string, DownloadGateRequest>> sample_download_gate_urls();

void print_sample_download_gate_decisions(std::ostream& output,
                                          const ActionGateSummary& gate_summary);

}  // namespace ltor_desktop
