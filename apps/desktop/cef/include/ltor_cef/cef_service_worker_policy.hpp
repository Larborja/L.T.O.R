#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Service-worker permission decision for CEF scaffolding (not live enforcement).
enum class CefServiceWorkerPermissionDecision {
  Deny,
  Block,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Service-worker operation kind for placeholder evaluation.
enum class CefServiceWorkerOperation {
  ServiceWorkerRegistration,
  ServiceWorkerActivation,
  ServiceWorkerUpdate,
  ServiceWorkerFetchInterception,
  ServiceWorkerScriptLoad,
  ServiceWorkerStorage,
  OfflineCache,
  BackgroundSync,
  PeriodicBackgroundSync,
  PushNotification,
  NotificationDisplay,
  ThirdPartyServiceWorker,
  ServiceWorkerEnumeration,
  ServiceWorkerUnregister,
  ServiceWorkerClear,
  Unknown,
};

const char* cef_service_worker_permission_decision_label(
    CefServiceWorkerPermissionDecision decision);

const char* cef_service_worker_operation_label(CefServiceWorkerOperation operation);

/// Locked service-worker policy diagnostics (not wired to live CEF callbacks).
struct CefServiceWorkerPolicySummary {
  bool cef_service_worker_policy_present = true;
  std::string cef_service_worker_permission_default = "deny";
  std::string cef_service_worker_permission_enforcement_mode = "locked_scaffold";
  bool cef_service_worker_handler_hook_wired = false;
  bool cef_service_worker_registration_allowed = false;
  bool cef_service_worker_activation_allowed = false;
  bool cef_service_worker_update_allowed = false;
  bool cef_service_worker_fetch_interception_allowed = false;
  bool cef_service_worker_script_load_allowed = false;
  bool cef_service_worker_storage_allowed = false;
  bool cef_offline_cache_allowed = false;
  bool cef_background_sync_allowed = false;
  bool cef_periodic_background_sync_allowed = false;
  bool cef_push_notification_allowed = false;
  bool cef_notification_display_allowed = false;
  bool cef_third_party_service_worker_allowed = false;
  bool cef_service_worker_enumeration_allowed = false;
  bool cef_service_worker_unregister_allowed = false;
  bool cef_service_worker_clear_allowed = false;
  bool cef_service_worker_persistence_allowed = false;
  bool cef_service_worker_local_file_read_allowed = false;
  bool cef_service_worker_local_file_write_allowed = false;
  bool cef_service_worker_permission_allows_service_workers = false;
};

/// Result from placeholder service-worker evaluation.
struct CefServiceWorkerPlaceholderResult {
  CefServiceWorkerPermissionDecision decision = CefServiceWorkerPermissionDecision::Block;
  CefServiceWorkerOperation operation = CefServiceWorkerOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool blocked = true;
  bool service_worker_allowed = false;
  bool persistence_enabled = false;
  bool local_file_read = false;
  bool local_file_write = false;
};

CefServiceWorkerPolicySummary build_cef_service_worker_policy_summary();

CefServiceWorkerPolicySummary apply_cef_service_worker_scaffold_defaults(
    CefServiceWorkerPolicySummary summary);

void print_cef_service_worker_policy_report(std::ostream& output,
                                            const CefServiceWorkerPolicySummary& summary);

/// Documents future service-worker wiring without registration or persistence.
class CefServiceWorkerPolicyScaffold {
 public:
  static CefServiceWorkerPolicySummary locked_defaults();

  /// Returns true when default policy blocks service-worker access and persistence.
  static bool blocks_service_workers_by_default(const CefServiceWorkerPolicySummary& summary);

  /// Placeholder service-worker registration check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_service_worker_registration_placeholder(
      const std::string& origin_label = "");

  /// Placeholder service-worker script load check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_service_worker_script_load_placeholder(
      const std::string& origin_label = "");

  /// Placeholder service-worker fetch interception check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_service_worker_fetch_interception_placeholder(
      const std::string& origin_label = "");

  /// Placeholder background sync check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_background_sync_placeholder(
      const std::string& origin_label = "");

  /// Placeholder push notification check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_push_notification_placeholder(
      const std::string& origin_label = "");

  /// Placeholder service-worker storage check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_service_worker_storage_placeholder(
      const std::string& origin_label = "");

  /// Placeholder generic service-worker operation check (always block under locked defaults).
  static CefServiceWorkerPlaceholderResult evaluate_service_worker_operation_placeholder(
      CefServiceWorkerOperation operation,
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
