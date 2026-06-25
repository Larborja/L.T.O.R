#include "ltor_cef/cef_sdk_validation.hpp"

#include <sys/stat.h>

namespace ltor_cef {

namespace {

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

}  // namespace

CefSdkLayoutSummary inspect_cef_sdk_layout(const std::string& cef_root) {
  CefSdkLayoutSummary summary{};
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
  summary.libcef_binary = path_exists(release + "/libcef.so")
                          || path_exists(release + "/libcef.dll")
                          || path_exists(release + "/libcef.lib")
                          || path_is_directory(release + "/Chromium Embedded Framework.framework");

  summary.layout_valid =
      summary.include_dir && summary.resources_dir && summary.release_dir;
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
