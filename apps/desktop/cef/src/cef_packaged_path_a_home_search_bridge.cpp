#include "ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"

#include "ltor_cef/cef_packaged_path_a_runtime.hpp"

#include <iostream>

#ifdef LTOR_CEF_LIBCEF_LINKED

#include "include/cef_frame.h"
#include "include/cef_process_message.h"
#include "include/cef_v8.h"

namespace ltor_cef {

namespace {

class PackagedPathAHomeSearchV8Handler : public CefV8Handler {
 public:
  explicit PackagedPathAHomeSearchV8Handler(CefRefPtr<CefFrame> frame) : frame_(frame) {}

  bool Execute(const CefString& name,
               CefRefPtr<CefV8Value> object,
               const CefV8ValueList& arguments,
               CefRefPtr<CefV8Value>& retval,
               CefString& exception) override {
    (void)object;
    if (name != "letheSubmitSearchTarget") {
      exception = "Unknown Lethe search bridge function.";
      return true;
    }
    if (!frame_) {
      exception = "Lethe search bridge frame unavailable.";
      return true;
    }
    if (arguments.size() != 1 || !arguments[0]->IsString()) {
      exception = "Search target must be a string.";
      return true;
    }

    const CefString target = arguments[0]->GetStringValue();
    CefRefPtr<CefProcessMessage> message =
        CefProcessMessage::Create(kPackagedPathAHomeSearchProcessMessageName);
    if (!message) {
      exception = "Lethe search bridge message unavailable.";
      return true;
    }
    message->GetArgumentList()->SetString(0, target);
    frame_->SendProcessMessage(PID_BROWSER, message);
    retval = CefV8Value::CreateBool(true);
    return true;
  }

 private:
  CefRefPtr<CefFrame> frame_;
  IMPLEMENT_REFCOUNTING(PackagedPathAHomeSearchV8Handler);
};

class PackagedPathAHomeSearchRenderHandler : public CefRenderProcessHandler {
 public:
  IMPLEMENT_REFCOUNTING(PackagedPathAHomeSearchRenderHandler);

  void OnContextCreated(CefRefPtr<CefBrowser> browser,
                        CefRefPtr<CefFrame> frame,
                        CefRefPtr<CefV8Context> context) override {
    (void)browser;
    if (!packaged_path_a_mode_from_environment() || !frame || !frame->IsMain() || !context) {
      return;
    }

    CefRefPtr<CefV8Value> global = context->GetGlobal();
    if (!global) {
      return;
    }

    CefRefPtr<CefV8Handler> handler = new PackagedPathAHomeSearchV8Handler(frame);
    CefRefPtr<CefV8Value> function =
        CefV8Value::CreateFunction("letheSubmitSearchTarget", handler);
    global->SetValue("letheSubmitSearchTarget", function, V8_PROPERTY_ATTRIBUTE_NONE);
  }
};

}  // namespace

bool dispatch_packaged_path_a_home_search(CefRefPtr<CefBrowser> browser,
                                          const std::string& raw_query) {
  std::cout << "home_search_submit_received: true\n";
  std::cout << "home_search_submit_raw: " << raw_query << '\n';
  std::cout.flush();

  if (!browser) {
    std::cout << "home_search_navigation_blocked: missing_browser\n";
    std::cout.flush();
    return true;
  }

  CefRefPtr<CefFrame> frame = browser->GetMainFrame();
  if (!frame) {
    std::cout << "home_search_navigation_blocked: missing_main_frame\n";
    std::cout.flush();
    return true;
  }

  const std::string target = packaged_path_a_normalize_user_navigation_target(raw_query);
  std::cout << "home_search_target_normalized: "
            << (target.empty() ? "(empty_or_blocked)" : target) << '\n';
  std::cout.flush();

  if (target.empty()) {
    std::cout << "home_search_navigation_blocked: empty_or_blocked_target\n";
    std::cout.flush();
    return true;
  }

  (void)finalize_packaged_path_a_proxy_unlock_if_ready();
  if (packaged_path_a_external_browsing_allowed()) {
    std::cout << "home_search_navigation_allowed: true\n";
    std::cout << "home_search_navigation_dispatched: true\n";
    std::cout << "home_search_navigation_target: " << target << '\n';
    std::cout.flush();
    frame->LoadURL(target);
    return true;
  }

  std::cout << "home_search_navigation_blocked: tor_proxy_not_ready\n";
  std::cout.flush();
  packaged_path_a_load_local_status_page(frame);
  return true;
}

bool handle_packaged_path_a_home_search_process_message(CefRefPtr<CefBrowser> browser,
                                                        CefRefPtr<CefProcessMessage> message) {
  if (!message || message->GetName() != kPackagedPathAHomeSearchProcessMessageName) {
    return false;
  }

  CefRefPtr<CefListValue> args = message->GetArgumentList();
  if (!args || args->GetSize() < 1) {
    return false;
  }

  return dispatch_packaged_path_a_home_search(browser, args->GetString(0).ToString());
}

CefRefPtr<CefRenderProcessHandler> create_packaged_path_a_home_search_render_handler() {
  return new PackagedPathAHomeSearchRenderHandler();
}

}  // namespace ltor_cef

#endif
