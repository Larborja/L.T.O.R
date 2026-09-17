#include "ltor_cef/cef_ephemeral_storage.hpp"

#include <cstdlib>
#include <iostream>
#include <string>
#include <sys/stat.h>

#if defined(__APPLE__) || defined(__linux__)
#include <unistd.h>
#include <dirent.h>
#endif

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#endif

namespace ltor_cef {

namespace {

constexpr const char* kDefaultProfileLabel = "build/local-cef-demo/profile";
constexpr const char* kDefaultCacheLabel = "build/local-cef-demo/cache";
constexpr const char* kDefaultRootLabel = "build/local-cef-demo";
constexpr const char* kPathATempProductMarker = "/lethe-browser-v011-path-a/session.";

std::string environment_value_or_empty(const char* name) {
  if (const char* value = std::getenv(name)) {
    if (value[0] != '\0') {
      return value;
    }
  }
  return {};
}

bool path_is_absolute(const std::string& path) {
  return !path.empty() && path[0] == '/';
}

std::string parent_directory_label(const std::string& child_label) {
  const auto pos = child_label.rfind('/');
  if (pos == std::string::npos) {
    return child_label;
  }
  return child_label.substr(0, pos);
}

std::string join_path(const std::string& left, const std::string& right) {
  if (left.empty()) {
    return right;
  }
  if (right.empty()) {
    return left;
  }
  if (left.back() == '/') {
    return left + right;
  }
  return left + '/' + right;
}

bool mkdir_one(const std::string& path) {
  if (path.empty()) {
    return false;
  }
  struct stat st {};
  if (stat(path.c_str(), &st) == 0) {
    return S_ISDIR(st.st_mode);
  }
  return mkdir(path.c_str(), 0700) == 0;
}

bool mkdir_p(const std::string& path) {
  if (path.empty()) {
    return false;
  }
  if (mkdir_one(path)) {
    return true;
  }
  const auto pos = path.rfind('/');
  if (pos == std::string::npos) {
    return false;
  }
  if (!mkdir_p(path.substr(0, pos))) {
    return false;
  }
  return mkdir_one(path);
}

std::string absolute_path_from_label(const std::string& label) {
  if (path_is_absolute(label)) {
    return label;
  }
  const std::string cwd = environment_value_or_empty("LTOR_CEF_STORAGE_CWD");
  if (!cwd.empty()) {
    return join_path(cwd, label);
  }
  return label;
}

std::string basename_of(const std::string& path) {
  const auto pos = path.rfind('/');
  if (pos == std::string::npos) {
    return path;
  }
  return path.substr(pos + 1);
}

bool looks_like_macos_or_unix_temp_root(const std::string& path) {
  if (path.rfind("/tmp/", 0) == 0 || path == "/tmp") {
    return true;
  }
  if (path.find("/var/folders/") != std::string::npos && path.find("/T/") != std::string::npos) {
    return true;
  }
  const std::string tmp = environment_value_or_empty("TMPDIR");
  if (!tmp.empty() && path.rfind(tmp, 0) == 0) {
    return true;
  }
  return false;
}

bool remove_tree_recursive(const std::string& path) {
#if defined(__APPLE__) || defined(__linux__)
  struct stat st {};
  if (lstat(path.c_str(), &st) != 0) {
    return true;  // already gone
  }
  if (S_ISDIR(st.st_mode) && !S_ISLNK(st.st_mode)) {
    DIR* dir = opendir(path.c_str());
    if (!dir) {
      return false;
    }
    while (dirent* ent = readdir(dir)) {
      const std::string name = ent->d_name;
      if (name == "." || name == "..") {
        continue;
      }
      if (!remove_tree_recursive(join_path(path, name))) {
        closedir(dir);
        return false;
      }
    }
    closedir(dir);
    return rmdir(path.c_str()) == 0;
  }
  return unlink(path.c_str()) == 0;
#else
  (void)path;
  return false;
#endif
}

}  // namespace

bool is_safe_lethe_path_a_session_dir_for_cleanup(const std::string& path) {
  if (path.empty() || !path_is_absolute(path)) {
    return false;
  }
  if (path.find("..") != std::string::npos) {
    return false;
  }
  if (!looks_like_macos_or_unix_temp_root(path)) {
    return false;
  }
  const auto marker_pos = path.find(kPathATempProductMarker);
  if (marker_pos == std::string::npos) {
    return false;
  }
  // Remainder after ".../session." must be a non-empty unique suffix with no '/'.
  const std::string suffix = path.substr(marker_pos + std::string(kPathATempProductMarker).size());
  if (suffix.empty() || suffix.find('/') != std::string::npos) {
    return false;
  }
  // Refuse the shared historical path .../ephemeral (no session. marker match above).
  return true;
}

bool best_effort_remove_lethe_session_dir(const std::string& session_dir) {
  if (!is_safe_lethe_path_a_session_dir_for_cleanup(session_dir)) {
    std::cout << "ephemeral_session_cleanup_refused: out_of_scope_path\n";
    std::cout << "ephemeral_session_secure_erasure_claimed: false\n";
    std::cout.flush();
    return false;
  }
  std::cout << "ephemeral_session_cleanup_started: true\n";
  std::cout.flush();
  const bool ok = remove_tree_recursive(session_dir);
  std::cout << "ephemeral_session_cleanup_completed: " << (ok ? "true" : "false") << '\n';
  std::cout << "ephemeral_session_cleanup_method: best_effort_remove_dir\n";
  std::cout << "ephemeral_session_secure_erasure_claimed: false\n";
  std::cout.flush();
  return ok;
}

CefEphemeralStoragePaths resolve_ephemeral_cef_storage_paths() {
  CefEphemeralStoragePaths paths;

  std::string profile_label = environment_value_or_empty("LTOR_CEF_EPHEMERAL_PROFILE_PATH");
  std::string cache_label = environment_value_or_empty("LTOR_CEF_EPHEMERAL_CACHE_PATH");
  std::string root_label = environment_value_or_empty("LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH");
  std::string session_dir = environment_value_or_empty("LTOR_LETHE_SESSION_DIR");

  if (profile_label.empty()) {
    profile_label = kDefaultProfileLabel;
  }
  if (cache_label.empty()) {
    cache_label = kDefaultCacheLabel;
  }
  if (root_label.empty()) {
    root_label = parent_directory_label(profile_label);
    if (root_label == profile_label) {
      root_label = kDefaultRootLabel;
    }
  }

  paths.profile_path_label = profile_label;
  paths.cache_path_label = cache_label;
  paths.profile_path = absolute_path_from_label(profile_label);
  paths.root_cache_path = absolute_path_from_label(root_label);
  paths.session_dir = session_dir.empty() ? paths.root_cache_path : session_dir;
  paths.ephemeral_profile_enabled = true;
  paths.persistent_browser_storage_disabled = true;
  paths.keychain_integration_used_by_ltor = false;
  paths.unique_per_launch =
      !session_dir.empty() && basename_of(session_dir).rfind("session.", 0) == 0;
  return paths;
}

bool ensure_ephemeral_cef_storage_directories(const CefEphemeralStoragePaths& paths) {
  if (!mkdir_p(paths.root_cache_path)) {
    return false;
  }
  if (!mkdir_p(paths.profile_path)) {
    return false;
  }
  const std::string cache_abs = absolute_path_from_label(paths.cache_path_label);
  return mkdir_p(cache_abs);
}

void print_ephemeral_cef_storage_diagnostics(std::ostream& output,
                                             const CefEphemeralStoragePaths& paths) {
  output << "  cef_profile_path_label: " << paths.profile_path_label << '\n';
  output << "  cef_cache_path_label: " << paths.cache_path_label << '\n';
  output << "  cef_root_cache_path: " << paths.root_cache_path << '\n';
  output << "  ephemeral_session_dir: " << paths.session_dir << '\n';
  output << "  ephemeral_profile_enabled: "
         << (paths.ephemeral_profile_enabled ? "true" : "false") << '\n';
  output << "  ephemeral_profile_unique_per_launch: "
         << (paths.unique_per_launch ? "true" : "false") << '\n';
  output << "  ephemeral_profile_reused_across_launches: "
         << (paths.unique_per_launch ? "false" : "possible") << '\n';
  output << "  persistent_browser_storage: disabled_deferred\n";
  output << "  keychain_integration_used_by_ltor: "
         << (paths.keychain_integration_used_by_ltor ? "true" : "false") << '\n';
  output << "  chromium_safe_storage_note: deny_if_prompted_private_alpha_testing\n";
  output << "  ephemeral_session_secure_erasure_claimed: false\n";
  if (paths.paths_applied_to_cef_settings) {
    output << "  ephemeral_paths_applied_to_cef_settings: true\n";
  }
}

#ifdef LTOR_CEF_LIBCEF_LINKED
bool apply_ephemeral_paths_to_cef_settings(::CefSettings& settings,
                                           const CefEphemeralStoragePaths& paths) {
  CefString(&settings.root_cache_path).FromASCII(paths.root_cache_path.c_str());
  CefString(&settings.cache_path).FromASCII(paths.profile_path.c_str());
  return true;
}
#endif

}  // namespace ltor_cef
