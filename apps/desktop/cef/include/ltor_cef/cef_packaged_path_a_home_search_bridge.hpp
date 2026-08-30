#pragma once

#include <string>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#include "include/cef_browser.h"
#include "include/cef_process_message.h"
#include "include/cef_render_process_handler.h"
#endif

namespace ltor_cef {

inline constexpr const char* kPackagedPathAHomeSearchProcessMessageName =
    "ltor_home_search_submit";

#ifdef LTOR_CEF_LIBCEF_LINKED
bool dispatch_packaged_path_a_home_search(CefRefPtr<CefBrowser> browser,
                                          const std::string& raw_query);
bool handle_packaged_path_a_home_search_process_message(CefRefPtr<CefBrowser> browser,
                                                        CefRefPtr<CefProcessMessage> message);
CefRefPtr<CefRenderProcessHandler> create_packaged_path_a_home_search_render_handler();
#endif

}  // namespace ltor_cef
