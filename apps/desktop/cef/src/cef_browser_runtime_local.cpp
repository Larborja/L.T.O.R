#include "ltor_cef/cef_browser_runtime.hpp"

namespace ltor_cef {

namespace {

bool cef_sdk_headers_compile_check() {
#ifdef LTOR_CEF_LOCAL_RUNTIME_SCAFFOLD
#ifdef LTOR_CEF_HEADERS_AVAILABLE
  // Compile-time-only include guard: validates local SDK headers without calling CEF APIs.
  return true;
#else
  return false;
#endif
#else
  return false;
#endif
}

}  // namespace

bool CefBrowserRuntime::cef_headers_compiled() const {
  return cef_sdk_headers_compile_check();
}

}  // namespace ltor_cef

#ifdef LTOR_CEF_LOCAL_RUNTIME_SCAFFOLD
#ifdef LTOR_CEF_HEADERS_AVAILABLE
// Local-only compilation unit: CEF headers are included only when LTOR_ENABLE_LOCAL_CEF=ON.
#include "cef_version.h"

namespace ltor_cef {
namespace {

const char* cef_header_smoke_version_string() {
  return CEF_VERSION;
}

}  // namespace

bool local_cef_sdk_header_smoke_compiled() {
  return cef_header_smoke_version_string() != nullptr;
}

}  // namespace ltor_cef
#endif
#endif
