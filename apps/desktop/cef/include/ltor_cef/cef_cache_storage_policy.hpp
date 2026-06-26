#pragma once

#include <iosfwd>
#include <string>

namespace ltor_cef {

/// Cache/storage permission decision for CEF scaffolding (not live enforcement).
enum class CefCacheStoragePermissionDecision {
  Deny,
  Block,
  /// Reserved for future manual private-alpha override flows; inactive in locked scaffold.
  AllowPrivateAlphaManualOverride,
};

/// Cache/storage operation kind for placeholder evaluation.
enum class CefCacheStorageOperation {
  HttpCache,
  DiskCache,
  MemoryCachePersistence,
  LocalStorage,
  SessionStorage,
  IndexedDb,
  CacheStorageApi,
  WebSql,
  DomStorage,
  QuotaPersistentStorage,
  StorageBucket,
  FilesystemApi,
  OriginStorage,
  ThirdPartyStorage,
  StorageEnumeration,
  StorageClear,
  Unknown,
};

const char* cef_cache_storage_permission_decision_label(CefCacheStoragePermissionDecision decision);

const char* cef_cache_storage_operation_label(CefCacheStorageOperation operation);

/// Locked cache/storage policy diagnostics (not wired to live CEF callbacks).
struct CefCacheStoragePolicySummary {
  bool cef_cache_storage_policy_present = true;
  std::string cef_cache_storage_permission_default = "deny";
  std::string cef_cache_storage_permission_enforcement_mode = "locked_scaffold";
  bool cef_cache_storage_handler_hook_wired = false;
  bool cef_http_cache_allowed = false;
  bool cef_disk_cache_allowed = false;
  bool cef_memory_cache_persistence_allowed = false;
  bool cef_local_storage_allowed = false;
  bool cef_session_storage_allowed = false;
  bool cef_indexed_db_allowed = false;
  bool cef_cache_storage_api_allowed = false;
  bool cef_web_sql_allowed = false;
  bool cef_dom_storage_allowed = false;
  bool cef_quota_persistent_storage_allowed = false;
  bool cef_storage_bucket_allowed = false;
  bool cef_filesystem_api_allowed = false;
  bool cef_origin_storage_allowed = false;
  bool cef_third_party_storage_allowed = false;
  bool cef_storage_enumeration_allowed = false;
  bool cef_storage_clear_allowed = false;
  bool cef_storage_persistence_allowed = false;
  bool cef_storage_local_file_read_allowed = false;
  bool cef_storage_local_file_write_allowed = false;
  bool cef_cache_storage_permission_allows_storage = false;
};

/// Result from placeholder cache/storage evaluation.
struct CefCacheStoragePlaceholderResult {
  CefCacheStoragePermissionDecision decision = CefCacheStoragePermissionDecision::Block;
  CefCacheStorageOperation operation = CefCacheStorageOperation::Unknown;
  std::string reason_code;
  std::string user_safe_message;
  bool placeholder_only = true;
  bool blocked = true;
  bool storage_allowed = false;
  bool persistence_enabled = false;
  bool local_file_read = false;
  bool local_file_write = false;
};

CefCacheStoragePolicySummary build_cef_cache_storage_policy_summary();

CefCacheStoragePolicySummary apply_cef_cache_storage_scaffold_defaults(
    CefCacheStoragePolicySummary summary);

void print_cef_cache_storage_policy_report(std::ostream& output,
                                           const CefCacheStoragePolicySummary& summary);

/// Documents future cache/storage wiring without persistence or allowlists.
class CefCacheStoragePolicyScaffold {
 public:
  static CefCacheStoragePolicySummary locked_defaults();

  /// Returns true when default policy blocks cache/storage access and persistence.
  static bool blocks_cache_storage_by_default(const CefCacheStoragePolicySummary& summary);

  /// Placeholder HTTP/disk cache check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_cache_operation_placeholder(
      const std::string& origin_label = "");

  /// Placeholder localStorage check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_local_storage_placeholder(
      const std::string& origin_label = "");

  /// Placeholder IndexedDB check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_indexed_db_placeholder(
      const std::string& origin_label = "");

  /// Placeholder Cache Storage API check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_cache_storage_api_placeholder(
      const std::string& origin_label = "");

  /// Placeholder persistent/quota storage check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_persistent_storage_placeholder(
      const std::string& origin_label = "");

  /// Placeholder storage enumeration check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_storage_enumeration_placeholder(
      const std::string& origin_label = "");

  /// Placeholder generic cache/storage operation check (always block under locked defaults).
  static CefCacheStoragePlaceholderResult evaluate_storage_operation_placeholder(
      CefCacheStorageOperation operation,
      const std::string& origin_label = "");
};

}  // namespace ltor_cef
