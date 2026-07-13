#include "ltor_cef/cef_service_worker_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_service_worker_permission_decision_label(
    CefServiceWorkerPermissionDecision decision) {
  switch (decision) {
    case CefServiceWorkerPermissionDecision::Deny:
      return "deny";
    case CefServiceWorkerPermissionDecision::Block:
      return "block";
    case CefServiceWorkerPermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_service_worker_operation_label(CefServiceWorkerOperation operation) {
  switch (operation) {
    case CefServiceWorkerOperation::ServiceWorkerRegistration:
      return "service_worker_registration";
    case CefServiceWorkerOperation::ServiceWorkerActivation:
      return "service_worker_activation";
    case CefServiceWorkerOperation::ServiceWorkerUpdate:
      return "service_worker_update";
    case CefServiceWorkerOperation::ServiceWorkerFetchInterception:
      return "service_worker_fetch_interception";
    case CefServiceWorkerOperation::ServiceWorkerScriptLoad:
      return "service_worker_script_load";
    case CefServiceWorkerOperation::ServiceWorkerStorage:
      return "service_worker_storage";
    case CefServiceWorkerOperation::OfflineCache:
      return "offline_cache";
    case CefServiceWorkerOperation::BackgroundSync:
      return "background_sync";
    case CefServiceWorkerOperation::PeriodicBackgroundSync:
      return "periodic_background_sync";
    case CefServiceWorkerOperation::PushNotification:
      return "push_notification";
    case CefServiceWorkerOperation::NotificationDisplay:
      return "notification_display";
    case CefServiceWorkerOperation::ThirdPartyServiceWorker:
      return "third_party_service_worker";
    case CefServiceWorkerOperation::ServiceWorkerEnumeration:
      return "service_worker_enumeration";
    case CefServiceWorkerOperation::ServiceWorkerUnregister:
      return "service_worker_unregister";
    case CefServiceWorkerOperation::ServiceWorkerClear:
      return "service_worker_clear";
    case CefServiceWorkerOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefServiceWorkerPolicySummary build_cef_service_worker_policy_summary() {
  return apply_cef_service_worker_scaffold_defaults(
      CefServiceWorkerPolicyScaffold::locked_defaults());
}

CefServiceWorkerPolicySummary apply_cef_service_worker_scaffold_defaults(
    CefServiceWorkerPolicySummary summary) {
  summary.cef_service_worker_policy_present = true;
  summary.cef_service_worker_permission_default = "deny";
  summary.cef_service_worker_permission_enforcement_mode = "locked_scaffold";
  summary.cef_service_worker_handler_hook_wired = false;
  summary.cef_service_worker_registration_allowed = false;
  summary.cef_service_worker_activation_allowed = false;
  summary.cef_service_worker_update_allowed = false;
  summary.cef_service_worker_fetch_interception_allowed = false;
  summary.cef_service_worker_script_load_allowed = false;
  summary.cef_service_worker_storage_allowed = false;
  summary.cef_offline_cache_allowed = false;
  summary.cef_background_sync_allowed = false;
  summary.cef_periodic_background_sync_allowed = false;
  summary.cef_push_notification_allowed = false;
  summary.cef_notification_display_allowed = false;
  summary.cef_third_party_service_worker_allowed = false;
  summary.cef_service_worker_enumeration_allowed = false;
  summary.cef_service_worker_unregister_allowed = false;
  summary.cef_service_worker_clear_allowed = false;
  summary.cef_service_worker_persistence_allowed = false;
  summary.cef_service_worker_local_file_read_allowed = false;
  summary.cef_service_worker_local_file_write_allowed = false;
  summary.cef_service_worker_permission_allows_service_workers = false;
  return summary;
}

void print_cef_service_worker_policy_report(std::ostream& output,
                                            const CefServiceWorkerPolicySummary& summary) {
  output << "\n== CEF service-worker policy (locked scaffold) ==\n";
  output << "  cef_service_worker_policy_present: "
         << (summary.cef_service_worker_policy_present ? "true" : "false") << '\n';
  output << "  cef_service_worker_permission_default: "
         << summary.cef_service_worker_permission_default << '\n';
  output << "  cef_service_worker_permission_enforcement_mode: "
         << summary.cef_service_worker_permission_enforcement_mode << '\n';
  output << "  cef_service_worker_handler_hook_wired: "
         << (summary.cef_service_worker_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_service_worker_registration_allowed: "
         << (summary.cef_service_worker_registration_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_activation_allowed: "
         << (summary.cef_service_worker_activation_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_update_allowed: "
         << (summary.cef_service_worker_update_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_fetch_interception_allowed: "
         << (summary.cef_service_worker_fetch_interception_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_script_load_allowed: "
         << (summary.cef_service_worker_script_load_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_storage_allowed: "
         << (summary.cef_service_worker_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_offline_cache_allowed: "
         << (summary.cef_offline_cache_allowed ? "true" : "false") << '\n';
  output << "  cef_background_sync_allowed: "
         << (summary.cef_background_sync_allowed ? "true" : "false") << '\n';
  output << "  cef_periodic_background_sync_allowed: "
         << (summary.cef_periodic_background_sync_allowed ? "true" : "false") << '\n';
  output << "  cef_push_notification_allowed: "
         << (summary.cef_push_notification_allowed ? "true" : "false") << '\n';
  output << "  cef_notification_display_allowed: "
         << (summary.cef_notification_display_allowed ? "true" : "false") << '\n';
  output << "  cef_third_party_service_worker_allowed: "
         << (summary.cef_third_party_service_worker_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_enumeration_allowed: "
         << (summary.cef_service_worker_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_unregister_allowed: "
         << (summary.cef_service_worker_unregister_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_clear_allowed: "
         << (summary.cef_service_worker_clear_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_persistence_allowed: "
         << (summary.cef_service_worker_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_local_file_read_allowed: "
         << (summary.cef_service_worker_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_local_file_write_allowed: "
         << (summary.cef_service_worker_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_service_worker_permission_allows_service_workers: "
         << (summary.cef_service_worker_permission_allows_service_workers ? "true" : "false")
         << '\n';
  output << "  Note: service-worker policy is scaffolded only; live service-worker callbacks "
            "are not wired.\n";
  output << "  Note: service-worker registration, fetch interception, and script loading are "
            "blocked by default.\n";
  output << "  Note: offline cache, background sync, and push notifications remain blocked.\n";
  output << "  Note: no service-worker allowlists or service-worker persistence paths in private "
            "alpha.\n";
  output << "  Note: no local file reads/writes from service-worker paths.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefServiceWorkerPolicySummary CefServiceWorkerPolicyScaffold::locked_defaults() {
  CefServiceWorkerPolicySummary summary;
  summary.cef_service_worker_policy_present = true;
  return apply_cef_service_worker_scaffold_defaults(std::move(summary));
}

bool CefServiceWorkerPolicyScaffold::blocks_service_workers_by_default(
    const CefServiceWorkerPolicySummary& summary) {
  return summary.cef_service_worker_policy_present
         && summary.cef_service_worker_permission_default == "deny"
         && summary.cef_service_worker_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_service_worker_handler_hook_wired
         && !summary.cef_service_worker_registration_allowed
         && !summary.cef_service_worker_activation_allowed
         && !summary.cef_service_worker_update_allowed
         && !summary.cef_service_worker_fetch_interception_allowed
         && !summary.cef_service_worker_script_load_allowed
         && !summary.cef_service_worker_storage_allowed
         && !summary.cef_offline_cache_allowed
         && !summary.cef_background_sync_allowed
         && !summary.cef_periodic_background_sync_allowed
         && !summary.cef_push_notification_allowed
         && !summary.cef_notification_display_allowed
         && !summary.cef_third_party_service_worker_allowed
         && !summary.cef_service_worker_enumeration_allowed
         && !summary.cef_service_worker_unregister_allowed
         && !summary.cef_service_worker_clear_allowed
         && !summary.cef_service_worker_persistence_allowed
         && !summary.cef_service_worker_local_file_read_allowed
         && !summary.cef_service_worker_local_file_write_allowed
         && !summary.cef_service_worker_permission_allows_service_workers;
}

namespace {

CefServiceWorkerPlaceholderResult make_block_result(CefServiceWorkerOperation operation,
                                                   const std::string& reason_code,
                                                   const std::string& user_safe_message) {
  return CefServiceWorkerPlaceholderResult{
      CefServiceWorkerPermissionDecision::Block,
      operation,
      reason_code,
      user_safe_message,
      true,
      true,
      false,
      false,
      false,
      false,
  };
}

const char* service_worker_block_message(CefServiceWorkerOperation operation) {
  switch (operation) {
    case CefServiceWorkerOperation::ServiceWorkerRegistration:
      return "Service-worker registration is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerActivation:
      return "Service-worker activation is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerUpdate:
      return "Service-worker updates are blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerFetchInterception:
      return "Service-worker fetch interception is blocked by default in the private alpha "
             "scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerScriptLoad:
      return "Service-worker script loading is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerStorage:
      return "Service-worker storage is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::OfflineCache:
      return "Offline cache via service workers is blocked by default in the private alpha "
             "scaffold.";
    case CefServiceWorkerOperation::BackgroundSync:
      return "Background sync is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::PeriodicBackgroundSync:
      return "Periodic background sync is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::PushNotification:
      return "Push notifications are blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::NotificationDisplay:
      return "Notification display is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ThirdPartyServiceWorker:
      return "Third-party service workers are blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerEnumeration:
      return "Service-worker enumeration is blocked by default in the private alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerUnregister:
      return "Live service-worker unregister via manager is blocked by default in the private "
             "alpha scaffold.";
    case CefServiceWorkerOperation::ServiceWorkerClear:
      return "Live service-worker clear via manager is blocked by default in the private alpha "
             "scaffold.";
    case CefServiceWorkerOperation::Unknown:
      return "Service-worker access is blocked by default in the private alpha scaffold.";
  }
  return "Service-worker access is blocked by default in the private alpha scaffold.";
}

std::string service_worker_reason_code(CefServiceWorkerOperation operation) {
  return std::string("service_worker_") + cef_service_worker_operation_label(operation)
         + "_blocked_default";
}

}  // namespace

CefServiceWorkerPlaceholderResult
CefServiceWorkerPolicyScaffold::evaluate_service_worker_registration_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefServiceWorkerOperation::ServiceWorkerRegistration,
      "service_worker_registration_blocked_default",
      "Service-worker registration is blocked by default in the private alpha scaffold.");
}

CefServiceWorkerPlaceholderResult
CefServiceWorkerPolicyScaffold::evaluate_service_worker_script_load_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefServiceWorkerOperation::ServiceWorkerScriptLoad,
      "service_worker_script_load_blocked_default",
      "Service-worker script loading is blocked by default in the private alpha scaffold.");
}

CefServiceWorkerPlaceholderResult
CefServiceWorkerPolicyScaffold::evaluate_service_worker_fetch_interception_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefServiceWorkerOperation::ServiceWorkerFetchInterception,
      "service_worker_fetch_interception_blocked_default",
      "Service-worker fetch interception is blocked by default in the private alpha scaffold.");
}

CefServiceWorkerPlaceholderResult CefServiceWorkerPolicyScaffold::evaluate_background_sync_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefServiceWorkerOperation::BackgroundSync,
      "service_worker_background_sync_blocked_default",
      "Background sync is blocked by default in the private alpha scaffold.");
}

CefServiceWorkerPlaceholderResult CefServiceWorkerPolicyScaffold::evaluate_push_notification_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefServiceWorkerOperation::PushNotification,
      "service_worker_push_notification_blocked_default",
      "Push notifications are blocked by default in the private alpha scaffold.");
}

CefServiceWorkerPlaceholderResult
CefServiceWorkerPolicyScaffold::evaluate_service_worker_storage_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefServiceWorkerOperation::ServiceWorkerStorage,
      "service_worker_storage_blocked_default",
      "Service-worker storage is blocked by default in the private alpha scaffold.");
}

CefServiceWorkerPlaceholderResult
CefServiceWorkerPolicyScaffold::evaluate_service_worker_operation_placeholder(
    CefServiceWorkerOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      operation,
      service_worker_reason_code(operation),
      service_worker_block_message(operation));
}

}  // namespace ltor_cef
