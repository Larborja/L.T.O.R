#pragma once

#include <iosfwd>
#include <string>
#include <vector>

#include "ltor_desktop/action_gate_bridge.hpp"

namespace ltor_desktop {

struct AppConfig;

/// Action gate decision exposed to future CEF hook boundaries (no CEF headers).
enum class CefHookDecision {
  Allow,
  Block,
  Defer,
  RequireUserConfirmation,
};

const char* cef_hook_decision_label(CefHookDecision decision);

/// Planned CEF callback boundaries mapped to the native action gate.
enum class CefHookKind {
  BeforeNavigation,
  BeforeResourceRequest,
  BeforeDownload,
  BeforePopup,
  BeforePermissionRequest,
  BeforeExternalProtocol,
  OnBrowserShutdown,
  OnNewIdentityRequest,
};

const char* cef_hook_kind_label(CefHookKind kind);

/// Result returned by placeholder CEF hook interfaces.
struct CefHookDecisionResult {
  CefHookDecision decision;
  std::string internal_reason;
  std::string user_safe_message;
  bool can_retry;
  bool tor_readiness_required;
  bool session_wipe_blocks_action;
  bool requires_user_confirmation;
  bool placeholder_only;
};

/// Metadata for a planned hook interface (documentation / startup summary).
struct PlannedCefHookInterface {
  CefHookKind kind;
  std::string hook_name;
  std::string future_cef_callback;
  std::string action_gate_source;
  bool wired;
};

std::vector<PlannedCefHookInterface> planned_cef_hook_interfaces();

/// Shared request fields for hook evaluation (no browsing history).
struct CefHookRequestContext {
  std::string enforcement_state;
  bool policy_loaded;
  bool policy_failed;
  std::string tor_status;
  bool tor_can_browse;
  bool session_wipe_in_progress;
};

CefHookRequestContext make_hook_request_context(const ActionGateSummary& gate_summary);

struct CefBeforeNavigationRequest {
  std::string requested_url;
  bool user_initiated;
  CefHookRequestContext context;
};

struct CefBeforeResourceRequest {
  std::string requested_url;
  std::string resource_type;
  bool is_main_frame;
  CefHookRequestContext context;
};

struct CefBeforeDownloadRequest {
  std::string requested_url;
  bool user_initiated;
  std::string suggested_filename;
  std::string mime_type;
  long long content_length = -1;
  bool is_main_frame_initiated = true;
  std::string tor_readiness_state = "not_configured";
  bool is_internal_local_asset = false;
  bool same_session_resume = false;
  std::string target_directory_policy_label = "user_chosen_destination";
  CefHookRequestContext context;
};

struct CefBeforePopupRequest {
  std::string target_url;
  std::string opener_url;
  bool user_gesture = true;
  std::string tor_readiness_state = "not_configured";
  bool local_dev_mode_enabled = false;
  bool is_internal_target = false;
  CefHookRequestContext context;
};

struct CefBeforePermissionRequest {
  std::string origin_url;
  std::string permission_name;
  bool is_main_frame = true;
  bool user_gesture = true;
  std::string tor_readiness_state = "not_configured";
  bool local_dev_mode_enabled = false;
  bool is_internal_origin = false;
  CefHookRequestContext context;
};

struct CefBeforeExternalProtocolRequest {
  std::string requested_url;
  std::string protocol_scheme;
  std::string source_url;
  bool user_gesture = true;
  std::string tor_readiness_state = "not_configured";
  bool local_dev_mode_enabled = false;
  bool is_internal_source = false;
  CefHookRequestContext context;
};

struct CefOnBrowserShutdownRequest {
  bool wipe_on_close_requested;
  CefHookRequestContext context;
};

struct CefOnNewIdentityRequest {
  bool user_confirmed;
  CefHookRequestContext context;
};

/// Placeholder adapter mapping hook requests to action gate summary decisions.
///
/// Does not require Rust FFI or CEF SDK. Future CEF handlers should call this
/// adapter (or a thin FFI wrapper around the Rust action gate) at runtime.
class CefActionGateHookAdapter {
 public:
  explicit CefActionGateHookAdapter(ActionGateSummary gate_summary);

  const ActionGateSummary& gate_summary() const;

  CefHookDecisionResult before_navigation(
      const CefBeforeNavigationRequest& request) const;
  CefHookDecisionResult before_resource_request(
      const CefBeforeResourceRequest& request) const;
  CefHookDecisionResult before_download(const CefBeforeDownloadRequest& request) const;
  CefHookDecisionResult before_popup(const CefBeforePopupRequest& request) const;
  CefHookDecisionResult before_permission_request(
      const CefBeforePermissionRequest& request) const;
  CefHookDecisionResult before_external_protocol(
      const CefBeforeExternalProtocolRequest& request) const;
  CefHookDecisionResult on_browser_shutdown(
      const CefOnBrowserShutdownRequest& request) const;
  CefHookDecisionResult on_new_identity_request(
      const CefOnNewIdentityRequest& request) const;

 private:
  ActionGateSummary gate_summary_;

  CefHookDecisionResult from_gate_strings(const std::string& decision,
                                          const std::string& reason) const;
  CefHookDecisionResult navigation_style_result(const std::string& url) const;
};

/// Compile-safe placeholder hook handler delegating to CefActionGateHookAdapter.
class CefPlaceholderHookHandler {
 public:
  explicit CefPlaceholderHookHandler(ActionGateSummary gate_summary);

  CefHookDecisionResult handle(CefHookKind kind,
                               const CefBeforeNavigationRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefBeforeResourceRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefBeforeDownloadRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefBeforePopupRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefBeforePermissionRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefBeforeExternalProtocolRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefOnBrowserShutdownRequest& request) const;
  CefHookDecisionResult handle(CefHookKind kind,
                               const CefOnNewIdentityRequest& request) const;

  const CefActionGateHookAdapter& adapter() const;

 private:
  CefActionGateHookAdapter adapter_;
};

void print_cef_hook_interface_summary(std::ostream& output,
                                      const ActionGateSummary& gate_summary);

}  // namespace ltor_desktop
