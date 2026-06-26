#include "ltor_cef/cef_storage_settings.hpp"

#include <sstream>

namespace ltor_cef {

namespace {

constexpr const char* kCefStorageProfileLabel = "build/local-cef-demo/profile";
constexpr const char* kCefStorageCacheLabel = "build/local-cef-demo/cache";

}  // namespace

const char* cef_storage_isolation_mode_label(CefStorageIsolationMode mode) {
  switch (mode) {
    case CefStorageIsolationMode::EphemeralSession:
      return "ephemeral_session";
    case CefStorageIsolationMode::PersistentDisabled:
      return "persistent_disabled";
    case CefStorageIsolationMode::CleanupPending:
      return "cleanup_pending";
    case CefStorageIsolationMode::CleanupComplete:
      return "cleanup_complete";
    case CefStorageIsolationMode::CleanupFailed:
      return "cleanup_failed";
  }
  return "unknown";
}

CefStorageSettingsSummary build_storage_settings_summary(const CefStorageBuildInput& input) {
  CefStorageSettingsSummary summary;
  const std::string session = input.session_label.empty() ? "ltor-session-placeholder"
                                                          : input.session_label;
  summary.profile_root_path_label = kCefStorageProfileLabel;
  summary.cache_path_label = kCefStorageCacheLabel;
  summary.user_data_path_label = summary.profile_root_path_label;
  summary.session_wipe_in_progress = input.session_wipe_in_progress;
  summary.storage_mode = input.session_wipe_in_progress
                             ? CefStorageIsolationMode::CleanupPending
                             : CefStorageIsolationMode::EphemeralSession;

  std::ostringstream user_data_flag;
  user_data_flag << "--user-data-dir=" << summary.profile_root_path_label;
  summary.intended_user_data_dir_flag = user_data_flag.str();

  std::ostringstream cache_flag;
  cache_flag << "--disk-cache-dir=" << summary.cache_path_label;
  summary.intended_cache_path_flag = cache_flag.str();

  return summary;
}

void print_storage_settings_report(std::ostream& output,
                                   const CefStorageSettingsSummary& summary) {
  output << "\n== CEF storage isolation settings (scaffold) ==\n";
  output << "  storage_mode: " << cef_storage_isolation_mode_label(summary.storage_mode)
         << '\n';
  output << "  profile_root_path_label: " << summary.profile_root_path_label << '\n';
  output << "  cache_path_label: " << summary.cache_path_label << '\n';
  output << "  user_data_path_label: " << summary.user_data_path_label << '\n';
  output << "  cookies_storage_policy: " << summary.cookies_storage_policy << '\n';
  output << "  local_storage_policy: " << summary.local_storage_policy << '\n';
  output << "  history_policy: " << summary.history_policy << '\n';
  output << "  download_metadata_policy: " << summary.download_metadata_policy << '\n';
  output << "  session_resume_policy: " << summary.session_resume_policy << '\n';
  output << "  persist_session_cookies: "
         << (summary.persist_session_cookies ? "true" : "false") << '\n';
  output << "  persist_user_preferences: "
         << (summary.persist_user_preferences ? "true" : "false") << '\n';
  output << "  download_metadata_persistence: "
         << (summary.download_metadata_persistence ? "true" : "false") << '\n';
  output << "  new_identity_cleanup_available: "
         << (summary.new_identity_cleanup_available ? "true" : "false") << '\n';
  output << "  cleanup_method: " << summary.cleanup_method << '\n';
  output << "  secure_deletion_claimed: "
         << (summary.secure_deletion_claimed ? "true" : "false") << '\n';
  output << "  session_wipe_in_progress: "
         << (summary.session_wipe_in_progress ? "true" : "false") << '\n';
  output << "  intended_user_data_dir_flag: " << summary.intended_user_data_dir_flag << '\n';
  output << "  intended_cache_path_flag: " << summary.intended_cache_path_flag << '\n';
  output << "  ephemeral_profile_enabled: true\n";
  output << "  persistent_browser_storage: disabled_deferred\n";
  output << "  keychain_integration_used_by_ltor: false\n";
  output << "  chromium_safe_storage_note: deny_if_prompted_private_alpha_testing\n";
  if (summary.placeholder_only) {
    output << "  Note: CefInitialize applies ephemeral paths only on opt-in window attempts.\n";
  }
  output << "  Note: cleanup is best-effort temporary profile removal only.\n";
}

}  // namespace ltor_cef
