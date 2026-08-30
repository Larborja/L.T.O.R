#pragma once

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#endif

namespace ltor_cef {

#ifdef LTOR_CEF_LIBCEF_LINKED
CefRefPtr<CefApp> create_shared_command_line_cef_app();
#endif

}  // namespace ltor_cef
