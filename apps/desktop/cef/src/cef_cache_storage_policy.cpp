#include "ltor_cef/cef_cache_storage_policy.hpp"

#include <ostream>

namespace ltor_cef {

const char* cef_cache_storage_permission_decision_label(
    CefCacheStoragePermissionDecision decision) {
  switch (decision) {
    case CefCacheStoragePermissionDecision::Deny:
      return "deny";
    case CefCacheStoragePermissionDecision::Block:
      return "block";
    case CefCacheStoragePermissionDecision::AllowPrivateAlphaManualOverride:
      return "allow_private_alpha_manual_override";
  }
  return "unknown";
}

const char* cef_cache_storage_operation_label(CefCacheStorageOperation operation) {
  switch (operation) {
    case CefCacheStorageOperation::HttpCache:
      return "http_cache";
    case CefCacheStorageOperation::DiskCache:
      return "disk_cache";
    case CefCacheStorageOperation::MemoryCachePersistence:
      return "memory_cache_persistence";
    case CefCacheStorageOperation::LocalStorage:
      return "local_storage";
    case CefCacheStorageOperation::SessionStorage:
      return "session_storage";
    case CefCacheStorageOperation::IndexedDb:
      return "indexed_db";
    case CefCacheStorageOperation::CacheStorageApi:
      return "cache_storage_api";
    case CefCacheStorageOperation::WebSql:
      return "web_sql";
    case CefCacheStorageOperation::DomStorage:
      return "dom_storage";
    case CefCacheStorageOperation::QuotaPersistentStorage:
      return "quota_persistent_storage";
    case CefCacheStorageOperation::StorageBucket:
      return "storage_bucket";
    case CefCacheStorageOperation::FilesystemApi:
      return "filesystem_api";
    case CefCacheStorageOperation::OriginStorage:
      return "origin_storage";
    case CefCacheStorageOperation::ThirdPartyStorage:
      return "third_party_storage";
    case CefCacheStorageOperation::StorageEnumeration:
      return "storage_enumeration";
    case CefCacheStorageOperation::StorageClear:
      return "storage_clear";
    case CefCacheStorageOperation::Unknown:
      return "unknown";
  }
  return "unknown";
}

CefCacheStoragePolicySummary build_cef_cache_storage_policy_summary() {
  return apply_cef_cache_storage_scaffold_defaults(
      CefCacheStoragePolicyScaffold::locked_defaults());
}

CefCacheStoragePolicySummary apply_cef_cache_storage_scaffold_defaults(
    CefCacheStoragePolicySummary summary) {
  summary.cef_cache_storage_policy_present = true;
  summary.cef_cache_storage_permission_default = "deny";
  summary.cef_cache_storage_permission_enforcement_mode = "locked_scaffold";
  summary.cef_cache_storage_handler_hook_wired = false;
  summary.cef_http_cache_allowed = false;
  summary.cef_disk_cache_allowed = false;
  summary.cef_memory_cache_persistence_allowed = false;
  summary.cef_local_storage_allowed = false;
  summary.cef_session_storage_allowed = false;
  summary.cef_indexed_db_allowed = false;
  summary.cef_cache_storage_api_allowed = false;
  summary.cef_web_sql_allowed = false;
  summary.cef_dom_storage_allowed = false;
  summary.cef_quota_persistent_storage_allowed = false;
  summary.cef_storage_bucket_allowed = false;
  summary.cef_filesystem_api_allowed = false;
  summary.cef_origin_storage_allowed = false;
  summary.cef_third_party_storage_allowed = false;
  summary.cef_storage_enumeration_allowed = false;
  summary.cef_storage_clear_allowed = false;
  summary.cef_storage_persistence_allowed = false;
  summary.cef_storage_local_file_read_allowed = false;
  summary.cef_storage_local_file_write_allowed = false;
  summary.cef_cache_storage_permission_allows_storage = false;
  return summary;
}

void print_cef_cache_storage_policy_report(std::ostream& output,
                                           const CefCacheStoragePolicySummary& summary) {
  output << "\n== CEF cache/storage policy (locked scaffold) ==\n";
  output << "  cef_cache_storage_policy_present: "
         << (summary.cef_cache_storage_policy_present ? "true" : "false") << '\n';
  output << "  cef_cache_storage_permission_default: "
         << summary.cef_cache_storage_permission_default << '\n';
  output << "  cef_cache_storage_permission_enforcement_mode: "
         << summary.cef_cache_storage_permission_enforcement_mode << '\n';
  output << "  cef_cache_storage_handler_hook_wired: "
         << (summary.cef_cache_storage_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_http_cache_allowed: "
         << (summary.cef_http_cache_allowed ? "true" : "false") << '\n';
  output << "  cef_disk_cache_allowed: "
         << (summary.cef_disk_cache_allowed ? "true" : "false") << '\n';
  output << "  cef_memory_cache_persistence_allowed: "
         << (summary.cef_memory_cache_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_local_storage_allowed: "
         << (summary.cef_local_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_session_storage_allowed: "
         << (summary.cef_session_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_indexed_db_allowed: "
         << (summary.cef_indexed_db_allowed ? "true" : "false") << '\n';
  output << "  cef_cache_storage_api_allowed: "
         << (summary.cef_cache_storage_api_allowed ? "true" : "false") << '\n';
  output << "  cef_web_sql_allowed: "
         << (summary.cef_web_sql_allowed ? "true" : "false") << '\n';
  output << "  cef_dom_storage_allowed: "
         << (summary.cef_dom_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_quota_persistent_storage_allowed: "
         << (summary.cef_quota_persistent_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_bucket_allowed: "
         << (summary.cef_storage_bucket_allowed ? "true" : "false") << '\n';
  output << "  cef_filesystem_api_allowed: "
         << (summary.cef_filesystem_api_allowed ? "true" : "false") << '\n';
  output << "  cef_origin_storage_allowed: "
         << (summary.cef_origin_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_third_party_storage_allowed: "
         << (summary.cef_third_party_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_enumeration_allowed: "
         << (summary.cef_storage_enumeration_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_clear_allowed: "
         << (summary.cef_storage_clear_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_persistence_allowed: "
         << (summary.cef_storage_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_local_file_read_allowed: "
         << (summary.cef_storage_local_file_read_allowed ? "true" : "false") << '\n';
  output << "  cef_storage_local_file_write_allowed: "
         << (summary.cef_storage_local_file_write_allowed ? "true" : "false") << '\n';
  output << "  cef_cache_storage_permission_allows_storage: "
         << (summary.cef_cache_storage_permission_allows_storage ? "true" : "false") << '\n';
  output << "  Note: cache/storage policy is scaffolded only; live storage callbacks are not "
            "wired.\n";
  output << "  Note: persistent disk cache, localStorage, IndexedDB, and Cache Storage API "
            "persistence are blocked by default.\n";
  output << "  Note: filesystem API, origin storage, and third-party storage remain blocked.\n";
  output << "  Note: no storage allowlists or storage persistence paths in private alpha.\n";
  output << "  Note: no local file reads/writes from storage paths.\n";
  output << "  Note: ephemeral profile/cache diagnostics may exist; persistence is not broadened.\n";
  output << "  Note: external browsing remains disabled/deferred; Tor routing is not active.\n";
  output << "  Note: does not guarantee anonymity; manual validation required.\n";
}

CefCacheStoragePolicySummary CefCacheStoragePolicyScaffold::locked_defaults() {
  CefCacheStoragePolicySummary summary;
  summary.cef_cache_storage_policy_present = true;
  return apply_cef_cache_storage_scaffold_defaults(std::move(summary));
}

bool CefCacheStoragePolicyScaffold::blocks_cache_storage_by_default(
    const CefCacheStoragePolicySummary& summary) {
  return summary.cef_cache_storage_policy_present
         && summary.cef_cache_storage_permission_default == "deny"
         && summary.cef_cache_storage_permission_enforcement_mode == "locked_scaffold"
         && !summary.cef_cache_storage_handler_hook_wired
         && !summary.cef_http_cache_allowed
         && !summary.cef_disk_cache_allowed
         && !summary.cef_memory_cache_persistence_allowed
         && !summary.cef_local_storage_allowed
         && !summary.cef_session_storage_allowed
         && !summary.cef_indexed_db_allowed
         && !summary.cef_cache_storage_api_allowed
         && !summary.cef_web_sql_allowed
         && !summary.cef_dom_storage_allowed
         && !summary.cef_quota_persistent_storage_allowed
         && !summary.cef_storage_bucket_allowed
         && !summary.cef_filesystem_api_allowed
         && !summary.cef_origin_storage_allowed
         && !summary.cef_third_party_storage_allowed
         && !summary.cef_storage_enumeration_allowed
         && !summary.cef_storage_clear_allowed
         && !summary.cef_storage_persistence_allowed
         && !summary.cef_storage_local_file_read_allowed
         && !summary.cef_storage_local_file_write_allowed
         && !summary.cef_cache_storage_permission_allows_storage;
}

namespace {

CefCacheStoragePlaceholderResult make_block_result(CefCacheStorageOperation operation,
                                                   const std::string& reason_code,
                                                   const std::string& user_safe_message) {
  return CefCacheStoragePlaceholderResult{
      CefCacheStoragePermissionDecision::Block,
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

const char* storage_block_message(CefCacheStorageOperation operation) {
  switch (operation) {
    case CefCacheStorageOperation::HttpCache:
      return "HTTP cache persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::DiskCache:
      return "Persistent disk cache is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::MemoryCachePersistence:
      return "Memory cache persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::LocalStorage:
      return "localStorage persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::SessionStorage:
      return "sessionStorage persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::IndexedDb:
      return "IndexedDB persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::CacheStorageApi:
      return "Cache Storage API persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::WebSql:
      return "WebSQL storage is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::DomStorage:
      return "DOM storage persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::QuotaPersistentStorage:
      return "Quota/persistent storage is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::StorageBucket:
      return "Storage bucket persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::FilesystemApi:
      return "Filesystem API persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::OriginStorage:
      return "Origin storage persistence is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::ThirdPartyStorage:
      return "Third-party storage is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::StorageEnumeration:
      return "Storage enumeration is blocked by default in the private alpha scaffold.";
    case CefCacheStorageOperation::StorageClear:
      return "Live storage clearing via storage manager is blocked by default in the private alpha "
             "scaffold.";
    case CefCacheStorageOperation::Unknown:
      return "Cache/storage access is blocked by default in the private alpha scaffold.";
  }
  return "Cache/storage access is blocked by default in the private alpha scaffold.";
}

std::string storage_reason_code(CefCacheStorageOperation operation) {
  return std::string("cache_storage_") + cef_cache_storage_operation_label(operation)
         + "_blocked_default";
}

}  // namespace

CefCacheStoragePlaceholderResult CefCacheStoragePolicyScaffold::evaluate_cache_operation_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCacheStorageOperation::DiskCache,
      "cache_storage_disk_cache_blocked_default",
      "Persistent disk cache is blocked by default in the private alpha scaffold.");
}

CefCacheStoragePlaceholderResult CefCacheStoragePolicyScaffold::evaluate_local_storage_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCacheStorageOperation::LocalStorage,
      "cache_storage_local_storage_blocked_default",
      "localStorage persistence is blocked by default in the private alpha scaffold.");
}

CefCacheStoragePlaceholderResult CefCacheStoragePolicyScaffold::evaluate_indexed_db_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCacheStorageOperation::IndexedDb,
      "cache_storage_indexed_db_blocked_default",
      "IndexedDB persistence is blocked by default in the private alpha scaffold.");
}

CefCacheStoragePlaceholderResult
CefCacheStoragePolicyScaffold::evaluate_cache_storage_api_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCacheStorageOperation::CacheStorageApi,
      "cache_storage_cache_storage_api_blocked_default",
      "Cache Storage API persistence is blocked by default in the private alpha scaffold.");
}

CefCacheStoragePlaceholderResult
CefCacheStoragePolicyScaffold::evaluate_persistent_storage_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCacheStorageOperation::QuotaPersistentStorage,
      "cache_storage_quota_persistent_storage_blocked_default",
      "Quota/persistent storage is blocked by default in the private alpha scaffold.");
}

CefCacheStoragePlaceholderResult
CefCacheStoragePolicyScaffold::evaluate_storage_enumeration_placeholder(
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      CefCacheStorageOperation::StorageEnumeration,
      "cache_storage_storage_enumeration_blocked_default",
      "Storage enumeration is blocked by default in the private alpha scaffold.");
}

CefCacheStoragePlaceholderResult CefCacheStoragePolicyScaffold::evaluate_storage_operation_placeholder(
    CefCacheStorageOperation operation,
    const std::string& origin_label) {
  (void)origin_label;
  return make_block_result(
      operation,
      storage_reason_code(operation),
      storage_block_message(operation));
}

}  // namespace ltor_cef
