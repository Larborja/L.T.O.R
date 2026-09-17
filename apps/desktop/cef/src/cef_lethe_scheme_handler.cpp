#include "ltor_cef/cef_lethe_scheme_handler.hpp"

#include "ltor_cef/cef_packaged_path_a_runtime.hpp"

#include <cctype>
#include <fstream>
#include <iostream>
#include <string>

#ifdef LTOR_CEF_LIBCEF_LINKED

#include "include/cef_scheme.h"
#include "include/wrapper/cef_stream_resource_handler.h"

#endif

namespace ltor_cef {

namespace {

std::string ascii_lower(std::string value) {
  for (char& ch : value) {
    ch = static_cast<char>(std::tolower(static_cast<unsigned char>(ch)));
  }
  return value;
}

// Parse lethe:// URL into host + path (path excludes query/fragment).
// Returns false if the URL is not a lethe:// URL or is malformed.
bool parse_lethe_host_path(const std::string& url, std::string& host, std::string& path) {
  host.clear();
  path.clear();

  const std::string lower = ascii_lower(url);
  static constexpr const char* kScheme = "lethe://";
  if (lower.rfind(kScheme, 0) != 0) {
    return false;
  }

  std::string rest = url.substr(8);  // after "lethe://"
  // Strip userinfo if present (reject — no credentials on internal scheme).
  if (rest.find('@') != std::string::npos) {
    return false;
  }

  const auto query = rest.find('?');
  const auto fragment = rest.find('#');
  std::size_t cut = rest.size();
  if (query != std::string::npos) {
    cut = query;
  }
  if (fragment != std::string::npos && fragment < cut) {
    cut = fragment;
  }
  rest = rest.substr(0, cut);

  const auto slash = rest.find('/');
  if (slash == std::string::npos) {
    host = ascii_lower(rest);
    path.clear();
    return !host.empty();
  }

  host = ascii_lower(rest.substr(0, slash));
  path = rest.substr(slash);
  return !host.empty();
}

bool path_is_home_only(const std::string& path) {
  return path.empty() || path == "/";
}

bool generated_start_page_path_is_safe(const std::string& path) {
  if (path.empty()) {
    return false;
  }
  // Fail closed on traversal markers; no URL-path mapping to filesystem.
  if (path.find("..") != std::string::npos) {
    return false;
  }
  std::ifstream probe(path, std::ios::in | std::ios::binary);
  return static_cast<bool>(probe);
}

#ifdef LTOR_CEF_LIBCEF_LINKED

CefRefPtr<CefResourceHandler> make_not_found_handler() {
  static char kEmpty[] = "";
  CefRefPtr<CefStreamReader> stream = CefStreamReader::CreateForData(kEmpty, 0);
  if (!stream) {
    return nullptr;
  }
  CefResponse::HeaderMap headers;
  headers.insert(std::make_pair("Content-Type", "text/html; charset=utf-8"));
  headers.insert(std::make_pair("Cache-Control", "no-store"));
  return new CefStreamResourceHandler(404, "Not Found", "text/html", headers, stream);
}

CefRefPtr<CefResourceHandler> make_home_file_handler(const std::string& file_path) {
  CefRefPtr<CefStreamReader> stream = CefStreamReader::CreateForFile(file_path);
  if (!stream) {
    return make_not_found_handler();
  }
  CefResponse::HeaderMap headers;
  headers.insert(std::make_pair("Content-Type", "text/html; charset=utf-8"));
  headers.insert(std::make_pair("Cache-Control", "no-store"));
  return new CefStreamResourceHandler(200, "OK", "text/html", headers, stream);
}

class LetheSchemeHandlerFactory : public CefSchemeHandlerFactory {
 public:
  CefRefPtr<CefResourceHandler> Create(CefRefPtr<CefBrowser> browser,
                                       CefRefPtr<CefFrame> frame,
                                       const CefString& scheme_name,
                                       CefRefPtr<CefRequest> request) override {
    (void)browser;
    (void)frame;
    (void)scheme_name;

    if (!request) {
      return make_not_found_handler();
    }

    const std::string url = request->GetURL().ToString();
    std::string host;
    std::string path;
    if (!parse_lethe_host_path(url, host, path) || host != "home" || !path_is_home_only(path)) {
      std::cout << "lethe_scheme_rejected: true\n";
      std::cout << "lethe_scheme_rejected_url: " << url << '\n';
      std::cout.flush();
      return make_not_found_handler();
    }

    const std::string file_path = packaged_path_a_generated_start_page_path();
    if (!generated_start_page_path_is_safe(file_path)) {
      std::cout << "lethe_scheme_home_missing: true\n";
      std::cout.flush();
      return make_not_found_handler();
    }

    std::cout << "lethe_scheme_home_served: true\n";
    std::cout.flush();
    return make_home_file_handler(file_path);
  }

  IMPLEMENT_REFCOUNTING(LetheSchemeHandlerFactory);
};

#endif  // LTOR_CEF_LIBCEF_LINKED

}  // namespace

bool is_lethe_home_url(const std::string& url) {
  std::string host;
  std::string path;
  if (!parse_lethe_host_path(url, host, path)) {
    return false;
  }
  return host == "home" && path_is_home_only(path);
}

void register_lethe_scheme_handler_factory() {
#ifdef LTOR_CEF_LIBCEF_LINKED
  const bool ok =
      CefRegisterSchemeHandlerFactory("lethe", CefString(), new LetheSchemeHandlerFactory());
  std::cout << "lethe_scheme_handler_registered: " << (ok ? "true" : "false") << '\n';
  std::cout.flush();
#else
  std::cout << "lethe_scheme_handler_registered: false\n";
  std::cout << "lethe_scheme_handler_skipped: libcef_not_linked\n";
  std::cout.flush();
#endif
}

}  // namespace ltor_cef
