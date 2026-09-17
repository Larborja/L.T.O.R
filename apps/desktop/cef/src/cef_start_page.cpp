#include "ltor_cef/cef_start_page.hpp"

#include "ltor_cef/cef_browser_runtime.hpp"
#include "ltor_cef/cef_lethe_scheme_handler.hpp"

#include <cctype>
#include <cstdlib>
#include <sys/stat.h>

namespace ltor_cef {

namespace {

bool path_exists(const std::string& path) {
  if (path.empty()) {
    return false;
  }

  struct stat info {};
  return stat(path.c_str(), &info) == 0;
}

std::string path_to_file_url(const std::string& path) {
  std::string escaped;
  escaped.reserve(path.size() + 8);
  for (char ch : path) {
    if (ch == ' ') {
      escaped += "%20";
    } else {
      escaped.push_back(ch);
    }
  }

  return "file://" + escaped;
}

CefStartPageSourceKind parse_source_kind(const char* value) {
  if (value == nullptr || value[0] == '\0') {
    return CefStartPageSourceKind::AboutBlank;
  }

  const std::string mode(value);
  if (mode == "generated_static" || mode == "generated-static" || mode == "generated") {
    return CefStartPageSourceKind::GeneratedStatic;
  }
  if (mode == "local_file" || mode == "local-file" || mode == "file") {
    return CefStartPageSourceKind::LocalFile;
  }
  if (mode == "local_ui_dev_server" || mode == "local-ui-dev-server" ||
      mode == "ui_dev_server") {
    return CefStartPageSourceKind::LocalUiDevServer;
  }
  return CefStartPageSourceKind::AboutBlank;
}

CefStartPageLoadMode load_mode_for_source(CefStartPageSourceKind source) {
  switch (source) {
    case CefStartPageSourceKind::AboutBlank:
      return CefStartPageLoadMode::PlaceholderOnly;
    case CefStartPageSourceKind::GeneratedStatic:
    case CefStartPageSourceKind::LocalFile:
    case CefStartPageSourceKind::LocalUiDevServer:
      return CefStartPageLoadMode::LocalStaticReady;
  }
  return CefStartPageLoadMode::PlaceholderOnly;
}

}  // namespace

const char* cef_start_page_source_label(CefStartPageSourceKind source) {
  switch (source) {
    case CefStartPageSourceKind::AboutBlank:
      return "about_blank";
    case CefStartPageSourceKind::GeneratedStatic:
      return "generated_static";
    case CefStartPageSourceKind::LocalFile:
      return "local_file";
    case CefStartPageSourceKind::LocalUiDevServer:
      return "local_ui_dev_server";
  }
  return "about_blank";
}

const char* cef_start_page_load_mode_label(CefStartPageLoadMode mode) {
  switch (mode) {
    case CefStartPageLoadMode::PlaceholderOnly:
      return "placeholder_only";
    case CefStartPageLoadMode::LocalStaticReady:
      return "local_static_ready";
    case CefStartPageLoadMode::LocalLoadAttempted:
      return "local_load_attempted";
    case CefStartPageLoadMode::LocalLoadUnavailable:
      return "local_load_unavailable";
  }
  return "placeholder_only";
}

bool is_safe_local_cef_start_page_target(const std::string& url) {
  if (url == "about:blank") {
    return true;
  }

  if (is_lethe_home_url(url)) {
    return true;
  }

  const std::string lower = [&url]() {
    std::string copy = url;
    for (char& ch : copy) {
      ch = static_cast<char>(std::tolower(static_cast<unsigned char>(ch)));
    }
    return copy;
  }();

  if (lower.rfind("file://", 0) == 0) {
    return lower.find("ltor-start-page") != std::string::npos ||
           lower.find("/generated/ltor-start-page") != std::string::npos ||
           lower.find("/generated/start_page") != std::string::npos;
  }

  if (lower.rfind("http://127.0.0.1", 0) == 0 || lower.rfind("http://localhost", 0) == 0 ||
      lower.rfind("http://[::1]", 0) == 0) {
    return lower.find("example.com") == std::string::npos;
  }

  return false;
}

CefStartPageResolution resolve_cef_start_page_from_environment() {
  CefStartPageResolution resolution{};
  resolution.source = CefStartPageSourceKind::AboutBlank;
  resolution.configured_start_page = "about:blank";
  resolution.resolved_target = "about:blank";
  resolution.load_mode = CefStartPageLoadMode::PlaceholderOnly;
  resolution.gate_decision = "allow";
  resolution.gate_reason = "internal_start_page";

  if (const char* explicit_page = std::getenv("LTOR_CEF_START_PAGE")) {
    if (explicit_page[0] != '\0') {
      resolution.configured_start_page = explicit_page;
      resolution.resolved_target = explicit_page;
    }
  }

  const CefStartPageSourceKind source =
      parse_source_kind(std::getenv("LTOR_CEF_START_PAGE_MODE"));
  resolution.source = source;
  resolution.load_mode = load_mode_for_source(source);

  if (source == CefStartPageSourceKind::GeneratedStatic) {
    const char* generated_path = std::getenv("LTOR_CEF_GENERATED_START_PAGE_PATH");
    if (generated_path == nullptr || generated_path[0] == '\0') {
      resolution.load_mode = CefStartPageLoadMode::LocalLoadUnavailable;
      resolution.gate_decision = "block";
      resolution.gate_reason = "generated_start_page_missing";
      resolution.configured_start_page = "generated_static";
      resolution.resolved_target = "about:blank";
      return resolution;
    }

    if (!path_exists(generated_path)) {
      resolution.load_mode = CefStartPageLoadMode::LocalLoadUnavailable;
      resolution.gate_decision = "block";
      resolution.gate_reason = "generated_start_page_not_found";
      resolution.configured_start_page = generated_path;
      resolution.resolved_target = "about:blank";
      return resolution;
    }

    resolution.configured_start_page = "generated_static";
    resolution.resolved_target = path_to_file_url(generated_path);
    resolution.gate_decision = "allow";
    resolution.gate_reason = "local_start_page";
    return resolution;
  }

  if (source == CefStartPageSourceKind::LocalFile) {
    const char* file_path = std::getenv("LTOR_CEF_LOCAL_START_PAGE_PATH");
    if (file_path == nullptr || file_path[0] == '\0' || !path_exists(file_path)) {
      resolution.load_mode = CefStartPageLoadMode::LocalLoadUnavailable;
      resolution.gate_decision = "block";
      resolution.gate_reason = "local_start_page_not_found";
      resolution.resolved_target = "about:blank";
      return resolution;
    }

    resolution.configured_start_page = file_path;
    resolution.resolved_target = path_to_file_url(file_path);
    resolution.gate_decision = "allow";
    resolution.gate_reason = "local_start_page";
    return resolution;
  }

  if (source == CefStartPageSourceKind::LocalUiDevServer) {
    const char* dev_url = std::getenv("LTOR_CEF_UI_DEV_SERVER_URL");
    if (dev_url == nullptr || dev_url[0] == '\0') {
      resolution.load_mode = CefStartPageLoadMode::LocalLoadUnavailable;
      resolution.gate_decision = "block";
      resolution.gate_reason = "ui_dev_server_url_missing";
      resolution.resolved_target = "about:blank";
      return resolution;
    }

    resolution.configured_start_page = dev_url;
    resolution.resolved_target = dev_url;
    if (!is_safe_local_cef_start_page_target(dev_url)) {
      resolution.load_mode = CefStartPageLoadMode::LocalLoadUnavailable;
      resolution.gate_decision = "block";
      resolution.gate_reason = "unsafe_ui_dev_server_url";
      resolution.resolved_target = "about:blank";
      return resolution;
    }

    resolution.gate_decision = "allow";
    resolution.gate_reason = "local_ui_dev_server";
    return resolution;
  }

  return resolution;
}

void apply_start_page_resolution(CefBrowserRuntimeConfig& config,
                                 const CefStartPageResolution& resolution) {
  config.configured_start_page = resolution.configured_start_page;
  config.resolved_start_page_target = resolution.resolved_target;
  config.start_page_source = cef_start_page_source_label(resolution.source);
  config.start_page_load_mode = cef_start_page_load_mode_label(resolution.load_mode);
  config.start_page_gate_decision = resolution.gate_decision;
  config.start_page_gate_reason = resolution.gate_reason;
  config.start_page_url = resolution.resolved_target;
}

}  // namespace ltor_cef
