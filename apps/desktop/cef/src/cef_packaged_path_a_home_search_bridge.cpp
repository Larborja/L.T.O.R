#include "ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"

#include "ltor_cef/cef_packaged_path_a_runtime.hpp"

#include <iostream>

#ifdef LTOR_CEF_LIBCEF_LINKED

#include "include/cef_frame.h"
#include "include/cef_process_message.h"
#include "include/cef_v8.h"

namespace ltor_cef {

namespace {

inline constexpr const char* kPackagedPathAHomeSearchBridgeReadyMessageName =
    "ltor_home_search_bridge_ready";

class PackagedPathAHomeSearchV8Handler : public CefV8Handler {
 public:
  explicit PackagedPathAHomeSearchV8Handler(CefRefPtr<CefFrame> frame) : frame_(frame) {}

  bool Execute(const CefString& name,
               CefRefPtr<CefV8Value> object,
               const CefV8ValueList& arguments,
               CefRefPtr<CefV8Value>& retval,
               CefString& exception) override {
    (void)object;
    std::cout << "home_search_v8_handler_called: true\n";
    std::cout << "home_search_v8_handler_name: " << name.ToString() << "\n";
    std::cout.flush();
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
    std::cout << "home_search_js_target_raw: " << target.ToString() << "\n";
    std::cout.flush();
    CefRefPtr<CefProcessMessage> message =
        CefProcessMessage::Create(kPackagedPathAHomeSearchProcessMessageName);
    if (!message) {
      exception = "Lethe search bridge message unavailable.";
      return true;
    }
    message->GetArgumentList()->SetString(0, target);
    frame_->SendProcessMessage(PID_BROWSER, message);
    std::cout << "home_search_ipc_send_attempted: true\n";
    std::cout.flush();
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

    CefRefPtr<CefProcessMessage> ready_message =
        CefProcessMessage::Create(kPackagedPathAHomeSearchBridgeReadyMessageName);
    if (ready_message) {
      frame->SendProcessMessage(PID_BROWSER, ready_message);
    }
  }
};

}  // namespace

bool dispatch_packaged_path_a_home_search(CefRefPtr<CefBrowser> browser,
                                          const std::string& raw_query) {
  return dispatch_private_alpha_navigation(browser, browser ? browser->GetMainFrame() : nullptr,
                                           raw_query, "home_search");
}

bool handle_packaged_path_a_home_search_process_message(CefRefPtr<CefBrowser> browser,
                                                        CefRefPtr<CefProcessMessage> message) {
  if (!message) {
    return false;
  }

  if (message->GetName() == kPackagedPathAHomeSearchBridgeReadyMessageName) {
    std::cout << "home_search_v8_binding_registered: true\n";
    if (browser) {
      std::cout << "home_search_v8_binding_browser_id: " << browser->GetIdentifier() << '\n';
    }
    std::cout.flush();
    return true;
  }

  if (message->GetName() != kPackagedPathAHomeSearchProcessMessageName) {
    return false;
  }

  std::cout << "home_search_process_message_received: true\n";
  if (browser) {
    std::cout << "home_search_process_message_browser_id: " << browser->GetIdentifier() << "\n";
  }
  std::cout.flush();
  CefRefPtr<CefListValue> args = message->GetArgumentList();
  if (!args || args->GetSize() < 1) {
    return false;
  }
  const std::string raw = args->GetString(0).ToString();
  std::cout << "home_search_js_target_raw: " << raw << "\n";
  std::cout.flush();
  bool dispatched = dispatch_packaged_path_a_home_search(browser, raw);
  if (dispatched) {
    std::cout << "home_search_navigation_dispatched: true\n";
    std::cout.flush();
  }
  return dispatched;
}

CefRefPtr<CefRenderProcessHandler> create_packaged_path_a_home_search_render_handler() {
  return new PackagedPathAHomeSearchRenderHandler();
}

}  // namespace ltor_cef

#endif
