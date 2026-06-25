#pragma once

#include <string>

namespace ltor_cef {

struct CefBrowserRuntimeConfig;

/// Start page source labels for local CEF demos.
enum class CefStartPageSourceKind {
  AboutBlank,
  GeneratedStatic,
  LocalFile,
  LocalUiDevServer,
};

const char* cef_start_page_source_label(CefStartPageSourceKind source);

/// Local start-page load reporting (not active runtime enforcement).
enum class CefStartPageLoadMode {
  PlaceholderOnly,
  LocalStaticReady,
  LocalLoadAttempted,
  LocalLoadUnavailable,
};

const char* cef_start_page_load_mode_label(CefStartPageLoadMode mode);

struct CefStartPageResolution {
  std::string configured_start_page;
  std::string resolved_target;
  CefStartPageSourceKind source;
  CefStartPageLoadMode load_mode;
  std::string gate_decision;
  std::string gate_reason;
};

/// Resolve configured start-page mode from environment into a safe local target.
CefStartPageResolution resolve_cef_start_page_from_environment();

/// Apply a start-page resolution to the runtime config (updates start_page_url).
void apply_start_page_resolution(CefBrowserRuntimeConfig& config,
                                 const CefStartPageResolution& resolution);

bool is_safe_local_cef_start_page_target(const std::string& url);

}  // namespace ltor_cef
