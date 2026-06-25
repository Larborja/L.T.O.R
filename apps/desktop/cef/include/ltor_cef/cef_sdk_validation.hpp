#pragma once

#include <string>

namespace ltor_cef {

/// Expected CEF SDK directory layout (local developer unpack only).
struct CefSdkLayoutSummary {
  bool root_configured;
  bool include_dir;
  bool resources_dir;
  bool release_dir;
  bool libcef_dll_dir;
  bool cmake_dir;
  bool libcef_binary;
  bool layout_valid;
  bool link_prerequisites_met;
};

CefSdkLayoutSummary inspect_cef_sdk_layout(const std::string& cef_root);

bool cef_first_window_attempt_available(const CefSdkLayoutSummary& layout, bool libcef_linked);

}  // namespace ltor_cef
