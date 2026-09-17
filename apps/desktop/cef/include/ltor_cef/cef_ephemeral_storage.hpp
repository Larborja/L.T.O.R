#pragma once

#include <iosfwd>
#include <string>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#endif

namespace ltor_cef {

struct CefEphemeralStoragePaths {
  std::string root_cache_path;
  std::string profile_path;
  std::string profile_path_label;
  std::string cache_path_label;
  std::string session_dir;  // Lethe-owned unique session root when set
  bool ephemeral_profile_enabled = true;
  bool persistent_browser_storage_disabled = true;
  bool keychain_integration_used_by_ltor = false;
  bool paths_applied_to_cef_settings = false;
  bool unique_per_launch = false;
};

/// Resolve local ephemeral CEF profile/cache paths from environment or defaults.
CefEphemeralStoragePaths resolve_ephemeral_cef_storage_paths();

/// Create profile/cache directories when opt-in CEF window attempt is active.
bool ensure_ephemeral_cef_storage_directories(const CefEphemeralStoragePaths& paths);

void print_ephemeral_cef_storage_diagnostics(std::ostream& output,
                                             const CefEphemeralStoragePaths& paths);

/// True when path is a Lethe-owned Path A session directory under TMPDIR
/// (`…/lethe-browser-v011-path-a/session.<unique>`). Refuses shared base and
/// arbitrary paths (no recursive wipe of parent trees).
bool is_safe_lethe_path_a_session_dir_for_cleanup(const std::string& path);

/// Best-effort removal of the current Lethe session directory after CEF has
/// released file handles. Not secure erasure. Refuses out-of-scope paths.
bool best_effort_remove_lethe_session_dir(const std::string& session_dir);

#ifdef LTOR_CEF_LIBCEF_LINKED
bool apply_ephemeral_paths_to_cef_settings(::CefSettings& settings,
                                           const CefEphemeralStoragePaths& paths);
#endif

}  // namespace ltor_cef
