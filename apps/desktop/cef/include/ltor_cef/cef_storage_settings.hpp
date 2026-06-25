#pragma once

#include <iosfwd>
#include <string>
#include <vector>

namespace ltor_cef {

enum class CefStorageIsolationMode {
  EphemeralSession,
  PersistentDisabled,
  CleanupPending,
  CleanupComplete,
  CleanupFailed,
};

const char* cef_storage_isolation_mode_label(CefStorageIsolationMode mode);

struct CefStorageSettingsSummary {
  CefStorageIsolationMode storage_mode = CefStorageIsolationMode::EphemeralSession;
  std::string profile_root_path_label = "build/local-cef-demo/sessions/ltor-session-placeholder/profile";
  std::string cache_path_label = "build/local-cef-demo/sessions/ltor-session-placeholder/cache";
  std::string user_data_path_label;
  std::string cookies_storage_policy = "session_only_not_persisted";
  std::string local_storage_policy = "ephemeral_not_persisted";
  std::string history_policy = "not_persisted";
  std::string download_metadata_policy = "not_persisted";
  std::string session_resume_policy = "session_only_disabled";
  bool persist_session_cookies = false;
  bool persist_user_preferences = false;
  bool download_metadata_persistence = false;
  bool new_identity_cleanup_available = true;
  std::string cleanup_method = "best_effort_remove_dir";
  bool secure_deletion_claimed = false;
  bool session_wipe_in_progress = false;
  bool placeholder_only = true;
  std::string intended_user_data_dir_flag;
  std::string intended_cache_path_flag;
};

struct CefStorageBuildInput {
  std::string session_label = "ltor-session-placeholder";
  bool session_wipe_in_progress = false;
};

CefStorageSettingsSummary build_storage_settings_summary(const CefStorageBuildInput& input);

void print_storage_settings_report(std::ostream& output,
                                   const CefStorageSettingsSummary& summary);

}  // namespace ltor_cef
