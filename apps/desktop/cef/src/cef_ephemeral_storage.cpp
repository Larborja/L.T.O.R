#include "ltor_cef/cef_ephemeral_storage.hpp"

#include <cstdlib>
#include <iostream>
#include <string>
#include <sys/stat.h>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#endif

namespace ltor_cef {

namespace {

constexpr const char* kDefaultProfileLabel = "build/local-cef-demo/profile";
constexpr const char* kDefaultCacheLabel = "build/local-cef-demo/cache";
constexpr const char* kDefaultRootLabel = "build/local-cef-demo";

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

}  // namespace

CefEphemeralStoragePaths resolve_ephemeral_cef_storage_paths() {
  CefEphemeralStoragePaths paths;

  std::string profile_label = environment_value_or_empty("LTOR_CEF_EPHEMERAL_PROFILE_PATH");
  std::string cache_label = environment_value_or_empty("LTOR_CEF_EPHEMERAL_CACHE_PATH");
  std::string root_label = environment_value_or_empty("LTOR_CEF_EPHEMERAL_ROOT_CACHE_PATH");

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
  paths.ephemeral_profile_enabled = true;
  paths.persistent_browser_storage_disabled = true;
  paths.keychain_integration_used_by_ltor = false;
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
  output << "  ephemeral_profile_enabled: "
         << (paths.ephemeral_profile_enabled ? "true" : "false") << '\n';
  output << "  persistent_browser_storage: disabled_deferred\n";
  output << "  keychain_integration_used_by_ltor: "
         << (paths.keychain_integration_used_by_ltor ? "true" : "false") << '\n';
  output << "  chromium_safe_storage_note: deny_if_prompted_private_alpha_testing\n";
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
