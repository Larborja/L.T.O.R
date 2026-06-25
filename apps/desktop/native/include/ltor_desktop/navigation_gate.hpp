#pragma once

#include <iosfwd>
#include <string>
#include <utility>
#include <vector>

#include "ltor_desktop/action_gate_bridge.hpp"
#include "ltor_desktop/cef_hook_interfaces.hpp"

namespace ltor_desktop {

/// Where a navigation request originated (placeholder routing metadata).
enum class NavigationRequestSource {
  AddressBar,
  StartupPage,
  LinkClick,
  Redirect,
  Popup,
};

const char* navigation_request_source_label(NavigationRequestSource source);

/// Placeholder navigation request routed through the action gate hook adapter.
struct NavigationGateRequest {
  std::string raw_url;
  std::string normalized_url;
  NavigationRequestSource source;
  bool user_initiated;
  bool is_main_frame = true;
  std::string tor_readiness_state = "not_configured";
  bool is_local_start_page = false;
  bool local_dev_mode_enabled = false;
};

/// Decision returned from placeholder navigation gating (not active CEF enforcement).
struct NavigationGateDecision {
  CefHookDecision decision;
  std::string reason_code;
  std::string user_safe_message;
  std::string normalized_url;
  NavigationRequestSource source;
  bool tor_readiness_required;
  bool session_wipe_blocks_action;
  bool requires_user_confirmation;
  bool placeholder_only;
};

/// Routes navigation requests through CefPlaceholderHookHandler / action gate adapter.
class NavigationGate {
 public:
  explicit NavigationGate(ActionGateSummary gate_summary);

  NavigationGateDecision evaluate_navigation_request_placeholder(
      const NavigationGateRequest& request) const;

  NavigationGateDecision handle_address_bar_navigation_placeholder(
      const std::string& url) const;

  NavigationGateDecision handle_start_page_navigation_placeholder(
      const std::string& url) const;

  /// Future CefRequestHandler::OnBeforeBrowse entry point (placeholder; no CEF headers).
  NavigationGateDecision on_before_browse_navigation_placeholder(
      const NavigationGateRequest& request) const;

  const ActionGateSummary& gate_summary() const;

  static std::string normalize_url(const std::string& url);
  static bool is_internal_browser_url(const std::string& normalized_url);
  static bool is_ltor_local_start_page_url(const std::string& normalized_url);
  static bool is_local_ui_dev_server_url(const std::string& normalized_url);

 private:
  NavigationGateDecision from_hook_result(const CefHookDecisionResult& hook_result,
                                          const NavigationGateRequest& request) const;

  ActionGateSummary gate_summary_;
  CefPlaceholderHookHandler hook_handler_;
};

std::vector<std::pair<std::string, NavigationRequestSource>> sample_navigation_gate_urls();

void print_sample_navigation_gate_decisions(std::ostream& output,
                                              const ActionGateSummary& gate_summary);

bool navigation_gate_decision_permits_placeholder_navigation(
    const NavigationGateDecision& decision);

}  // namespace ltor_desktop
