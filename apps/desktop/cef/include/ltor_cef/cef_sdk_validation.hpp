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
  bool macos_framework_dir;
  bool macos_framework_resources_dir;
  bool layout_valid;
  bool link_prerequisites_met;
  const char* layout_kind;
  std::string resources_resolved_path;
};

CefSdkLayoutSummary inspect_cef_sdk_layout(const std::string& cef_root);

/// Resolves the CEF resources directory for generic or macOS framework layouts.
std::string resolve_cef_resources_path(const std::string& cef_root);

bool cef_first_window_attempt_available(const CefSdkLayoutSummary& layout, bool libcef_linked);

}  // namespace ltor_cef
