#include "ltor_cef/cef_sdk_validation.hpp"

#include <sys/stat.h>

namespace ltor_cef {

namespace {

constexpr const char* kLayoutGeneric = "generic";
constexpr const char* kLayoutMacosFramework = "macos_framework";
constexpr const char* kLayoutUnknown = "unknown";

bool path_is_directory(const std::string& path) {
  if (path.empty()) {
    return false;
  }

  struct stat info {};
  if (stat(path.c_str(), &info) != 0) {
    return false;
  }

  return S_ISDIR(info.st_mode);
}

bool path_exists(const std::string& path) {
  if (path.empty()) {
    return false;
  }

  struct stat info {};
  return stat(path.c_str(), &info) == 0;
}

std::string find_macos_framework_resources_path(const std::string& cef_root) {
  const std::string framework =
      cef_root + "/Release/Chromium Embedded Framework.framework";
  if (!path_is_directory(framework)) {
    return {};
  }

  const char* suffixes[] = {
      "/Resources",
      "/Versions/A/Resources",
      "/Versions/Current/Resources",
  };

  for (const char* suffix : suffixes) {
    const std::string candidate = framework + suffix;
    if (path_is_directory(candidate)) {
      return candidate;
    }
  }

  return {};
}

}  // namespace

std::string resolve_cef_resources_path(const std::string& cef_root) {
  if (cef_root.empty()) {
    return {};
  }

  const std::string top_level = cef_root + "/Resources";
  if (path_is_directory(top_level)) {
    return top_level;
  }

  return find_macos_framework_resources_path(cef_root);
}

CefSdkLayoutSummary inspect_cef_sdk_layout(const std::string& cef_root) {
  CefSdkLayoutSummary summary{};
  summary.layout_kind = kLayoutUnknown;
  summary.root_configured = !cef_root.empty();

  if (!summary.root_configured || !path_is_directory(cef_root)) {
    return summary;
  }

  summary.include_dir = path_is_directory(cef_root + "/include");
  summary.resources_dir = path_is_directory(cef_root + "/Resources");
  summary.release_dir = path_is_directory(cef_root + "/Release");
  summary.libcef_dll_dir = path_is_directory(cef_root + "/libcef_dll");
  summary.cmake_dir = path_is_directory(cef_root + "/cmake");

  const std::string release = cef_root + "/Release";
  summary.macos_framework_dir =
      path_is_directory(release + "/Chromium Embedded Framework.framework");
  summary.libcef_binary = path_exists(release + "/libcef.so")
                          || path_exists(release + "/libcef.dll")
                          || path_exists(release + "/libcef.lib")
                          || summary.macos_framework_dir;

  summary.resources_resolved_path = resolve_cef_resources_path(cef_root);
  summary.macos_framework_resources_dir =
      !summary.resources_dir && !summary.resources_resolved_path.empty()
      && summary.macos_framework_dir;

  const bool generic_layout_valid =
      summary.include_dir && summary.resources_dir && summary.release_dir;
  const bool macos_framework_layout_valid =
      summary.include_dir && summary.release_dir && summary.libcef_dll_dir
      && summary.cmake_dir && summary.macos_framework_dir
      && summary.macos_framework_resources_dir;

  if (generic_layout_valid) {
    summary.layout_valid = true;
    summary.layout_kind = kLayoutGeneric;
  } else if (macos_framework_layout_valid) {
    summary.layout_valid = true;
    summary.layout_kind = kLayoutMacosFramework;
  } else if (summary.macos_framework_dir) {
    summary.layout_kind = kLayoutMacosFramework;
  }

  summary.link_prerequisites_met = summary.layout_valid && summary.libcef_dll_dir
                                   && summary.cmake_dir && summary.libcef_binary;
  return summary;
}

bool cef_first_window_attempt_available(const CefSdkLayoutSummary& layout,
                                        bool libcef_linked) {
  if (libcef_linked) {
    return layout.layout_valid;
  }

  return layout.link_prerequisites_met;
}

}  // namespace ltor_cef
