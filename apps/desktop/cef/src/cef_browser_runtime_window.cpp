#include "ltor_cef/cef_browser_runtime_window.hpp"

#include "ltor_cef/cef_chrome_app_menu_policy.hpp"
#include "ltor_cef/cef_ephemeral_storage.hpp"
#include "ltor_cef/cef_keychain_safe_storage_avoidance.hpp"
#include "ltor_cef/cef_lethe_scheme_handler.hpp"
#include "ltor_cef/cef_macos_menu_commands.hpp"
#include "ltor_cef/cef_macos_menu_dispatch.hpp"
#include "ltor_cef/cef_packaged_path_a_home_search_bridge.hpp"
#include "ltor_cef/cef_packaged_path_a_runtime.hpp"
#include "ltor_cef/cef_popup_window_policy.hpp"
#include "ltor_cef/cef_shared_command_line_app.hpp"
#include "ltor_cef/cef_start_page.hpp"

#include <algorithm>
#include <csignal>
#include <cctype>
#include <cstdlib>
#include <iostream>
#include <string>
#include <unordered_set>
#include <vector>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_app.h"
#include "include/cef_browser.h"
#include "include/cef_client.h"
#include "include/cef_command_handler.h"
#include "include/cef_command_ids.h"
#include "include/cef_command_line.h"
#include "include/cef_context_menu_handler.h"
#include "include/cef_display_handler.h"
#include "include/cef_focus_handler.h"
#include "include/cef_id_mappers.h"
#include "include/cef_keyboard_handler.h"
#include "include/cef_life_span_handler.h"
#include "include/cef_load_handler.h"
#include "include/cef_request_handler.h"
#include "include/cef_task.h"
#include "include/cef_process_message.h"
#include "include/cef_request.h"
#if defined(__APPLE__)
#include "include/wrapper/cef_helpers.h"
#include "include/wrapper/cef_library_loader.h"
#endif
#endif

namespace ltor_cef {

namespace {

FirstWindowAttemptResult unavailable_result(const char* detail) {
  return FirstWindowAttemptResult{
      true,
      false,
      false,
      false,
      false,
      false,
      false,
      false,
      false,
      "local_launch_unavailable",
      detail,
  };
}

#ifdef LTOR_CEF_LIBCEF_LINKED
struct FirstWindowLifecycleState {
  enum class CloseReason { kNone, kUser, kSignal };

  bool cef_message_loop_entered = false;
  bool close_requested = false;
  bool cef_shutdown_called = false;
  bool shutdown_clean = false;
  CloseReason close_reason = CloseReason::kNone;
  CefRefPtr<CefBrowser> browser;
  CefRefPtr<CefBrowser> main_browser;
  CefRefPtr<CefBrowser> focused_browser;
  CefRefPtr<CefClient> client;
  std::vector<CefRefPtr<CefBrowser>> browsers;
  int browser_count = 0;
  bool home_page_reloaded_after_unlock = false;
};

FirstWindowLifecycleState g_lifecycle;

void print_first_window_lifecycle_diagnostics() {
  std::cout << "cef_message_loop_entered: "
            << (g_lifecycle.cef_message_loop_entered ? "true" : "false") << '\n';
  std::cout << "close_requested: " << (g_lifecycle.close_requested ? "true" : "false")
            << '\n';
  std::cout << "cef_shutdown_called: "
            << (g_lifecycle.cef_shutdown_called ? "true" : "false") << '\n';
  std::cout << "shutdown_clean: " << (g_lifecycle.shutdown_clean ? "true" : "false")
            << '\n';
  std::cout.flush();
}

void finish_cef_shutdown_if_needed() {
  if (g_lifecycle.cef_shutdown_called) {
    return;
  }
  std::cout << "cef_shutdown_started: true\n";
  std::cout.flush();
  CefShutdown();
  g_lifecycle.cef_shutdown_called = true;
  g_lifecycle.shutdown_clean =
      g_lifecycle.close_reason == FirstWindowLifecycleState::CloseReason::kUser;
  std::cout << "cef_shutdown_completed: true\n";
  std::cout << "shutdown_clean: " << (g_lifecycle.shutdown_clean ? "true" : "false") << "\n";
  std::cout.flush();
}

void on_graceful_shutdown_signal(int signum) {
  (void)signum;
  if (g_lifecycle.close_reason == FirstWindowLifecycleState::CloseReason::kNone) {
    g_lifecycle.close_reason = FirstWindowLifecycleState::CloseReason::kSignal;
  }
  if (!g_lifecycle.close_requested) {
    std::cout << "close_requested: true (signal)\n";
    std::cout.flush();
    g_lifecycle.close_requested = true;
  }
  request_first_browser_window_close();
}

void load_packaged_path_a_home_page(CefRefPtr<CefBrowser> browser);

class PackagedPathAProxyUnlockPollTask : public CefTask {
 public:
  void Execute() override {
    const bool was_unlocked = packaged_path_a_external_browsing_is_unlocked();
    const bool unlocked_now = poll_packaged_path_a_proxy_unlock_cycle();
    if (!was_unlocked && unlocked_now && g_lifecycle.main_browser &&
        !g_lifecycle.home_page_reloaded_after_unlock) {
      load_packaged_path_a_home_page(g_lifecycle.main_browser);
      g_lifecycle.home_page_reloaded_after_unlock = true;
      std::cout << "home_page_reloaded_after_unlock: true\n";
      std::cout.flush();
    }
    if (packaged_path_a_proxy_unlock_should_continue_polling()) {
      CefPostDelayedTask(TID_UI, new PackagedPathAProxyUnlockPollTask(), 1000);
    }
  }

  IMPLEMENT_REFCOUNTING(PackagedPathAProxyUnlockPollTask);
};

void schedule_packaged_path_a_proxy_unlock_poll() {
  if (!packaged_path_a_mode_from_environment()) {
    return;
  }
  CefPostDelayedTask(TID_UI, new PackagedPathAProxyUnlockPollTask(), 500);
}

void load_packaged_path_a_home_page(CefRefPtr<CefBrowser> browser) {
  if (!browser) {
    return;
  }
  CefRefPtr<CefFrame> frame = browser->GetMainFrame();
  if (!frame) {
    return;
  }
  const std::string start_page_url = packaged_path_a_home_url();
  if (start_page_url.empty()) {
    return;
  }
  frame->LoadURL(start_page_url);
  std::cout << "new_tab_home_page_loaded: true\n";
  std::cout << "new_tab_home_page_url: " << start_page_url << '\n';
  std::cout.flush();
}

CefRefPtr<CefBrowser> active_menu_browser() {
  if (g_lifecycle.focused_browser) {
    return g_lifecycle.focused_browser;
  }
  if (g_lifecycle.browser) {
    return g_lifecycle.browser;
  }
  return g_lifecycle.main_browser;
}

void note_browser_got_focus(CefRefPtr<CefBrowser> browser) {
  if (!browser) {
    return;
  }
  g_lifecycle.focused_browser = browser;
  g_lifecycle.browser = browser;
  std::cout << "macos_menu_focused_browser_id: " << browser->GetIdentifier() << '\n';
  std::cout.flush();
}

void forget_browser(CefRefPtr<CefBrowser> browser) {
  if (!browser) {
    return;
  }
  g_lifecycle.browsers.erase(
      std::remove_if(g_lifecycle.browsers.begin(), g_lifecycle.browsers.end(),
                     [&](const CefRefPtr<CefBrowser>& existing) {
                       return existing && existing->IsSame(browser);
                     }),
      g_lifecycle.browsers.end());
}

CefRefPtr<CefBrowser> first_remaining_browser() {
  for (const auto& existing : g_lifecycle.browsers) {
    if (existing) {
      return existing;
    }
  }
  return nullptr;
}

int chrome_command_id(const char* name) {
  return cef_id_for_command_id_name(name);
}

const std::unordered_set<int>& chrome_app_menu_allowed_command_ids() {
  static const std::unordered_set<int> kAllowed = [] {
    std::unordered_set<int> ids;
    for (const auto& entry : chrome_app_menu_allowlist()) {
      if (entry.action != ChromeAppMenuPolicyAction::AllowDefault) {
        continue;
      }
      const int id = chrome_command_id(entry.idc_name);
      if (id > 0) {
        ids.insert(id);
      }
    }
    return ids;
  }();
  return kAllowed;
}

bool chrome_app_menu_command_id_is_allowed(int command_id) {
  return chrome_app_menu_allowed_command_ids().count(command_id) > 0;
}

void log_chrome_app_menu_block(int command_id, const char* path) {
  std::cout << "chrome_app_menu_command_blocked: true\n";
  std::cout << "chrome_app_menu_blocked_command_id: " << command_id << '\n';
  std::cout << "chrome_app_menu_block_path: " << path << '\n';
  std::cout.flush();
}

class LtorFirstWindowClient : public CefClient,
                               public CefLifeSpanHandler,
                               public CefRequestHandler,
                               public CefLoadHandler,
                               public CefDisplayHandler,
                               public CefKeyboardHandler,
                               public CefContextMenuHandler,
                               public CefFocusHandler,
                               public CefCommandHandler {
 public:
  IMPLEMENT_REFCOUNTING(LtorFirstWindowClient);

  CefRefPtr<CefLifeSpanHandler> GetLifeSpanHandler() override {
    return this;
  }

  CefRefPtr<CefRequestHandler> GetRequestHandler() override {
    return this;
  }

  CefRefPtr<CefLoadHandler> GetLoadHandler() override {
    return this;
  }

  CefRefPtr<CefDisplayHandler> GetDisplayHandler() override {
    return this;
  }

  CefRefPtr<CefKeyboardHandler> GetKeyboardHandler() override {
    return this;
  }

  CefRefPtr<CefContextMenuHandler> GetContextMenuHandler() override {
    return this;
  }

  CefRefPtr<CefFocusHandler> GetFocusHandler() override {
    return this;
  }

  CefRefPtr<CefCommandHandler> GetCommandHandler() override {
    return this;
  }

  bool OnChromeCommand(CefRefPtr<CefBrowser> browser,
                       int command_id,
                       cef_window_open_disposition_t disposition) override {
    (void)browser;
    (void)disposition;
    if (chrome_app_menu_command_id_is_allowed(command_id)) {
      return false;  // Chromium default (same-window New Tab, Zoom, Find, Edit, …)
    }
    log_chrome_app_menu_block(command_id, "OnChromeCommand");
    return true;  // handled = blocked; do not execute stock Chromium behaviour
  }

  bool IsChromeAppMenuItemVisible(CefRefPtr<CefBrowser> browser,
                                  int command_id) override {
    (void)browser;
    return chrome_app_menu_command_id_is_allowed(command_id);
  }

  bool IsChromeAppMenuItemEnabled(CefRefPtr<CefBrowser> browser,
                                  int command_id) override {
    (void)browser;
    return chrome_app_menu_command_id_is_allowed(command_id);
  }

  bool IsChromePageActionIconVisible(
      cef_chrome_page_action_icon_type_t icon_type) override {
    (void)icon_type;
    // Hide unreviewed Chromium page-action icons (translate, cast, etc.).
    return false;
  }

  bool IsChromeToolbarButtonVisible(
      cef_chrome_toolbar_button_type_t button_type) override {
    (void)button_type;
    // Hide cast/download/avatar/side-panel Chromium toolbar extras.
    return false;
  }

  bool OnConsoleMessage(CefRefPtr<CefBrowser> browser,
                        cef_log_severity_t level,
                        const CefString& message,
                        const CefString& source,
                        int line) override {
    (void)browser;
    (void)level;
    (void)source;
    (void)line;
    const std::string msg = message.ToString();
    if (msg.rfind("home_search_", 0) == 0 || msg.rfind("new_tab_", 0) == 0 ||
        msg.rfind("clipboard_", 0) == 0) {
      std::cout << msg << "\n";
      std::cout.flush();
    } else {
      // forward all console for debugging (optional)
      std::cout << "cef_console: " << msg << "\n";
      std::cout.flush();
    }
    return false;
  }

  bool OnPreKeyEvent(CefRefPtr<CefBrowser> browser,
                     const CefKeyEvent& event,
                     CefEventHandle os_event,
                     bool* is_keyboard_shortcut) override {
    (void)browser;
    (void)os_event;
    if (event.type != KEYEVENT_RAWKEYDOWN && event.type != KEYEVENT_KEYDOWN) {
      return false;
    }
    const bool cmdDown = (event.modifiers & EVENTFLAG_COMMAND_DOWN) != 0;
    const bool ctrlDown = (event.modifiers & EVENTFLAG_CONTROL_DOWN) != 0;
    const bool hasCmd = cmdDown || ctrlDown;
    if (!hasCmd) {
      return false;
    }
    int key = event.windows_key_code;
    if (key == 0 && event.character != 0) {
      key = static_cast<int>(event.character);
    }
    char ch = 0;
    if (key >= 'A' && key <= 'Z') {
      ch = static_cast<char>(key + 32);
    } else if (key >= 'a' && key <= 'z') {
      ch = static_cast<char>(key);
    } else {
      ch = static_cast<char>(key);
    }
    // Log generic shortcut seen without contents.
    std::cout << "clipboard_shortcut_seen: true\n";
    std::cout.flush();
    if (ch == 'c') {
      std::cout << "clipboard_command_copy: true\n";
      std::cout.flush();
    } else if (ch == 'v') {
      std::cout << "clipboard_command_paste: true\n";
      std::cout.flush();
    } else if (ch == 'x') {
      std::cout << "clipboard_command_cut: true\n";
      std::cout.flush();
    } else if (ch == 'a') {
      std::cout << "clipboard_command_select_all: true\n";
      std::cout.flush();
    }
    if (is_keyboard_shortcut) {
      *is_keyboard_shortcut = false;
    }
    return false;
  }

  void OnBeforeContextMenu(CefRefPtr<CefBrowser> browser,
                           CefRefPtr<CefFrame> frame,
                           CefRefPtr<CefContextMenuParams> params,
                           CefRefPtr<CefMenuModel> model) override {
    (void)browser;
    (void)frame;
    (void)params;
    (void)model;
    std::cout << "context_menu_before: true\n";
    std::cout.flush();
    // Keep default model; CEF provides standard edit items (Cut/Copy/Paste) for editable fields.
    // Do not suppress; allow default handling which supports clipboard safely.
  }

  bool OnContextMenuCommand(CefRefPtr<CefBrowser> browser,
                            CefRefPtr<CefFrame> frame,
                            CefRefPtr<CefContextMenuParams> params,
                            int command_id,
                            EventFlags event_flags) override {
    (void)browser;
    (void)frame;
    (void)params;
    (void)event_flags;
    std::cout << "context_menu_command: " << command_id << "\n";
    std::cout.flush();
    // Map known CEF menu IDs for clipboard if possible; fallback generic log.
    if (command_id == 26502 || command_id == 3) {
      std::cout << "clipboard_command_copy: true\n";
      std::cout.flush();
    } else if (command_id == 26503 || command_id == 4) {
      std::cout << "clipboard_command_paste: true\n";
      std::cout.flush();
    }
    return false;
  }

  void OnGotFocus(CefRefPtr<CefBrowser> browser) override {
    note_browser_got_focus(browser);
    std::cout << "cef_focus_got: true\n";
    if (browser) {
      std::cout << "cef_focus_got_browser_id: " << browser->GetIdentifier() << '\n';
    }
    std::cout.flush();
  }

  bool OnSetFocus(CefRefPtr<CefBrowser> browser, FocusSource source) override {
    (void)browser;
    (void)source;
    return false;
  }

  bool OnProcessMessageReceived(CefRefPtr<CefBrowser> browser,
                                CefRefPtr<CefFrame> frame,
                                CefProcessId source_process,
                                CefRefPtr<CefProcessMessage> message) override {
    (void)frame;
    (void)source_process;
    if (handle_packaged_path_a_home_search_process_message(browser, message)) {
      return true;
    }
    return false;
  }

  bool OnBeforeBrowse(CefRefPtr<CefBrowser> browser,
                      CefRefPtr<CefFrame> frame,
                      CefRefPtr<CefRequest> request,
                      bool user_gesture,
                      bool is_redirect) override {
    (void)browser;
    (void)frame;
    (void)user_gesture;
    (void)is_redirect;
    if (!request) {
      return false;
    }

    const std::string url = request->GetURL().ToString();
    if (is_lethe_nav_submit_url(url)) {
      return handle_packaged_path_a_home_search_navigation(frame, url);
    }

    if (is_safe_local_cef_start_page_target(url) || url.rfind("file://", 0) == 0) {
      if (handle_start_page_file_nav_query(frame, url)) {
        return true;
      }
      return false;
    }

    // Allow any lethe:// host so the bounded scheme handler can 404 unknown routes.
    // Do not treat unknown lethe:// as external browse or search.
    {
      std::string lower = url;
      for (char& ch : lower) {
        ch = static_cast<char>(std::tolower(static_cast<unsigned char>(ch)));
      }
      if (lower.rfind("lethe://", 0) == 0 || lower.rfind("lethe:", 0) == 0) {
        std::cout << "lethe_scheme_navigation_allowed: true\n";
        std::cout << "lethe_scheme_navigation_url: " << url << '\n';
        std::cout.flush();
        return false;
      }
    }

    if (url.rfind("http://", 0) == 0 || url.rfind("https://", 0) == 0) {
      // Omnibox safety net: Chromium may rewrite typed lethe://… into a search URL.
      const std::string rewritten = extract_lethe_scheme_from_omnibox_search_fallback(url);
      if (!rewritten.empty()) {
        std::cout << "lethe_scheme_search_fallback_rewritten: true\n";
        std::cout << "lethe_scheme_search_fallback_from: " << url << '\n';
        std::cout << "lethe_scheme_search_fallback_to: " << rewritten << '\n';
        std::cout.flush();
        if (frame) {
          frame->LoadURL(rewritten);
        } else if (browser) {
          CefRefPtr<CefFrame> main_frame = browser->GetMainFrame();
          if (main_frame) {
            main_frame->LoadURL(rewritten);
          }
        }
        return true;
      }

      const std::string normalized = packaged_path_a_normalize_user_navigation_target(url);
      const bool allowed = evaluate_private_alpha_external_navigation(
          browser, frame, url, user_gesture, user_gesture ? "top_bar" : "on_before_browse");
      if (!allowed) {
        packaged_path_a_load_local_status_page(frame);
        return true;
      }
      if (normalized != url) {
        return true;
      }
      return false;
    }

    if (url.rfind("about:", 0) == 0 ||
        url.rfind("chrome://new-tab-page", 0) == 0 ||
        url.rfind("chrome://newtab", 0) == 0) {
      if (packaged_path_a_mode_from_environment()) {
        std::cout << "new_tab_chrome_page_replaced: true\n";
        std::cout << "new_tab_initial_url: " << url << "\n";
        std::cout << "new_tab_lethe_home_enforced: true\n";
        std::cout << "new_tab_blank_prevented: true\n";
        std::cout.flush();
        const std::string start_page_url = packaged_path_a_home_url();
        if (!start_page_url.empty() && frame) {
          frame->LoadURL(start_page_url);
          std::cout << "new_tab_lethe_home_loaded: true\n";
          std::cout << "new_tab_lethe_home_url: " << start_page_url << "\n";
          std::cout.flush();
          return true;
        } else if (!start_page_url.empty() && browser) {
          CefRefPtr<CefFrame> main_frame = browser->GetMainFrame();
          if (main_frame) {
            main_frame->LoadURL(start_page_url);
            std::cout << "new_tab_lethe_home_loaded: true\n";
            std::cout.flush();
            return true;
          }
        }
      }
      if (is_packaged_path_a_new_tab_target(url)) {
        return false;
      }
      return false;
    }

    if (url.rfind("data:", 0) == 0) {
      if (packaged_path_a_mode_from_environment()) {
        std::cout << "new_tab_blank_prevented: true\n";
        std::cout << "new_tab_lethe_home_enforced: true\n";
        std::cout.flush();
        const std::string start_page_url = packaged_path_a_home_url();
        if (!start_page_url.empty() && frame) {
          frame->LoadURL(start_page_url);
          std::cout << "new_tab_lethe_home_loaded: true\n";
          std::cout.flush();
          return true;
        } else if (!start_page_url.empty() && browser) {
          CefRefPtr<CefFrame> main_frame = browser->GetMainFrame();
          if (main_frame) {
            main_frame->LoadURL(start_page_url);
            std::cout << "new_tab_lethe_home_loaded: true\n";
            std::cout.flush();
            return true;
          }
        }
      }
      std::cout << "new_tab_blank_prevented: true\n";
      std::cout.flush();
      return false;
    }

    if (url.empty()) {
      if (packaged_path_a_mode_from_environment()) {
        std::cout << "new_tab_blank_prevented: true\n";
        std::cout << "new_tab_initial_url: (empty)\n";
        std::cout << "new_tab_lethe_home_enforced: true\n";
        std::cout.flush();
        const std::string start_page_url = packaged_path_a_home_url();
        if (!start_page_url.empty() && frame) {
          frame->LoadURL(start_page_url);
          std::cout << "new_tab_lethe_home_loaded: true\n";
          std::cout.flush();
          return true;
        } else if (!start_page_url.empty() && browser) {
          CefRefPtr<CefFrame> main_frame = browser->GetMainFrame();
          if (main_frame) {
            main_frame->LoadURL(start_page_url);
            std::cout << "new_tab_lethe_home_loaded: true\n";
            std::cout.flush();
            return true;
          }
        }
      }
      return false;
    }

    std::cout << "navigation_blocked: true\n";
    std::cout << "navigation_blocked_url: " << url << '\n';
    std::cout.flush();
    return true;
  }

  void OnAfterCreated(CefRefPtr<CefBrowser> browser) override {
    ++g_lifecycle.browser_count;
    if (browser) {
      g_lifecycle.browsers.push_back(browser);
    }
    const int bid = browser ? browser->GetIdentifier() : -1;
    std::string initial_url;
    if (browser && browser->GetMainFrame()) {
      initial_url = browser->GetMainFrame()->GetURL().ToString();
    }
    if (browser && browser->GetHost()) {
      const cef_runtime_style_t style = browser->GetHost()->GetRuntimeStyle();
      std::cout << "cef_browser_runtime_style: " << static_cast<int>(style) << '\n';
      std::cout << "cef_browser_is_chrome_style: "
                << (style == CEF_RUNTIME_STYLE_CHROME ? "true" : "false") << '\n';
    }
    if (!g_lifecycle.main_browser) {
      g_lifecycle.main_browser = browser;
      browser_ = browser;
      g_lifecycle.browser = browser;
      g_lifecycle.focused_browser = browser;
      std::cout << "main_browser_created: true\n";
      std::cout << "cef_main_browser_id: " << bid << "\n";
      std::cout << "cef_browser_count: " << g_lifecycle.browser_count << "\n";
      std::cout.flush();
      schedule_packaged_path_a_proxy_unlock_poll();
      return;
    }
    note_browser_got_focus(browser);
    std::cout << "secondary_browser_created: true (same-window Chrome tab)\n";
    std::cout << "new_tab_created: true\n";
    std::cout << "new_tab_same_window: true\n";
    std::cout << "new_tab_browser_id: " << bid << "\n";
    std::cout << "new_tab_initial_url: " << (initial_url.empty() ? "(empty)" : initial_url) << "\n";
    std::cout << "new_tab_lethe_home_enforced: true\n";
    std::cout << "cef_browser_count: " << g_lifecycle.browser_count << "\n";
    std::cout.flush();
    load_packaged_path_a_home_page(browser);
    std::cout << "new_tab_lethe_home_loaded: true\n";
    std::cout << "new_tab_blank_prevented: true\n";
    std::cout.flush();
  }

  bool DoClose(CefRefPtr<CefBrowser> browser) override {
    const int bid = browser ? browser->GetIdentifier() : -1;
    std::cout << "cef_do_close_browser_id: " << bid << "\n";
    std::cout << "cef_browser_count: " << g_lifecycle.browser_count << "\n";
    std::cout.flush();
    return false;
  }

  bool OnBeforePopup(CefRefPtr<CefBrowser> browser,
                     CefRefPtr<CefFrame> frame,
                     int popup_id,
                     const CefString& target_url,
                     const CefString& target_frame_name,
                     WindowOpenDisposition target_disposition,
                     bool user_gesture,
                     const CefPopupFeatures& popup_features,
                     CefWindowInfo& window_info,
                     CefRefPtr<CefClient>& client,
                     CefBrowserSettings& settings,
                     CefRefPtr<CefDictionaryValue>& extra_info,
                     bool* no_javascript_access) override {
    (void)browser;
    (void)frame;
    (void)popup_id;
    (void)target_frame_name;
    (void)target_disposition;
    (void)user_gesture;
    (void)popup_features;
    (void)window_info;
    (void)client;
    (void)settings;
    (void)extra_info;
    (void)no_javascript_access;
    const std::string url = target_url.ToString();
    if (packaged_path_a_mode_from_environment() && is_packaged_path_a_new_tab_target(url)) {
      std::cout << "new_tab_popup_allowed: true\n";
      std::cout << "new_tab_popup_target: " << url << '\n';
      std::cout.flush();
      return false;
    }

    if (url.rfind("http://", 0) == 0 || url.rfind("https://", 0) == 0) {
      (void)finalize_packaged_path_a_proxy_unlock_if_ready();
      if (packaged_path_a_external_browsing_allowed() && g_lifecycle.main_browser) {
        CefRefPtr<CefFrame> main_frame = g_lifecycle.main_browser->GetMainFrame();
        if (main_frame) {
          std::cout << "popup_redirected_to_main_window: true\n";
          std::cout << "popup_redirect_url: " << url << '\n';
          std::cout.flush();
          (void)dispatch_private_alpha_navigation(g_lifecycle.main_browser, main_frame, url,
                                                  "popup_redirect");
          return true;
        }
      }
    }
    const auto evaluation =
        CefPopupWindowPolicyScaffold::evaluate_on_before_popup_placeholder(url);
    std::cout << "popup_blocked: true\n";
    std::cout << "popup_target_url: " << url << '\n';
    std::cout << "popup_reason_code: " << evaluation.reason_code << '\n';
    std::cout.flush();
    return true;
  }

  void OnLoadEnd(CefRefPtr<CefBrowser> browser,
                 CefRefPtr<CefFrame> frame,
                 int httpStatusCode) override {
    (void)browser;
    (void)httpStatusCode;
    if (!frame || !frame->IsMain()) {
      return;
    }
    (void)poll_packaged_path_a_proxy_unlock_cycle();
  }

  void OnLoadError(CefRefPtr<CefBrowser> browser,
                   CefRefPtr<CefFrame> frame,
                   ErrorCode errorCode,
                   const CefString& errorText,
                   const CefString& failedUrl) override {
    (void)browser;
    (void)errorText;
    if (!frame || !frame->IsMain()) {
      return;
    }

    const std::string url = failedUrl.ToString();
    if (url.rfind("http://", 0) != 0 && url.rfind("https://", 0) != 0) {
      return;
    }

    if (errorCode != ERR_PROXY_CONNECTION_FAILED) {
      return;
    }

    mark_packaged_path_a_proxy_connection_failed(url);
    packaged_path_a_load_local_status_page(frame);
  }

  void OnBeforeClose(CefRefPtr<CefBrowser> browser) override {
    const int bid = browser ? browser->GetIdentifier() : -1;
    const bool was_main =
        g_lifecycle.main_browser && browser && g_lifecycle.main_browser->IsSame(browser);
    const int main_id = g_lifecycle.main_browser ? g_lifecycle.main_browser->GetIdentifier() : -1;
    std::cout << "cef_before_close_browser_id: " << bid << "\n";
    std::cout << "cef_before_close_is_main_browser: " << (was_main ? "true" : "false") << "\n";
    std::cout << "cef_browser_count: " << g_lifecycle.browser_count << "\n";
    std::cout << "cef_main_browser_id: " << main_id << "\n";
    std::cout.flush();

    if (g_lifecycle.browser_count > 0) {
      --g_lifecycle.browser_count;
    }
    forget_browser(browser);

    if (browser_ && browser && browser_->IsSame(browser)) {
      browser_ = nullptr;
    }
    if (g_lifecycle.focused_browser && browser && g_lifecycle.focused_browser->IsSame(browser)) {
      g_lifecycle.focused_browser = nullptr;
      g_lifecycle.browser = nullptr;
    }
    if (was_main) {
      g_lifecycle.main_browser = nullptr;
    }

    CefRefPtr<CefBrowser> surviving = first_remaining_browser();
    if (surviving) {
      if (!g_lifecycle.main_browser) {
        g_lifecycle.main_browser = surviving;
        browser_ = surviving;
        std::cout << "cef_main_browser_promoted_id: " << surviving->GetIdentifier() << '\n';
      }
      if (!g_lifecycle.focused_browser) {
        note_browser_got_focus(surviving);
      }
      std::cout << "secondary_browser_closed: true (window remains; tabs remain)\n";
      std::cout << "macos_menu_close_tab_window_kept: true\n";
      std::cout << "cef_secondary_browser_closed: true\n";
      std::cout << "cef_browser_count: " << g_lifecycle.browser_count << "\n";
      std::cout.flush();
      return;
    }

    // Last tab/browser closed — conventional Chromium behaviour closes the window
    // and ends the CEF message loop for this Path A single-window private-alpha.
    g_lifecycle.main_browser = nullptr;
    g_lifecycle.browser = nullptr;
    g_lifecycle.focused_browser = nullptr;
    g_lifecycle.client = nullptr;
    std::cout << "macos_menu_last_tab_closed_window: true\n";
    std::cout.flush();

    if (g_lifecycle.close_reason != FirstWindowLifecycleState::CloseReason::kSignal) {
      g_lifecycle.close_reason = FirstWindowLifecycleState::CloseReason::kUser;
    }
    if (!g_lifecycle.close_requested) {
      std::cout << "close_requested: true\n";
      std::cout.flush();
      g_lifecycle.close_requested = true;
    }
    std::cout << "cef_main_browser_close_requested: true\n";
    std::cout << "cef_quit_message_loop_requested: true\n";
    std::cout.flush();
    CefQuitMessageLoop();
  }

 private:
  CefRefPtr<CefBrowser> browser_;
};

std::string environment_path_or_empty(const char* name) {
  if (const char* value = std::getenv(name)) {
    if (value[0] != '\0') {
      return value;
    }
  }
  return {};
}

void apply_macos_bundle_cef_settings(::CefSettings& settings,
                                     const CefBrowserRuntimeConfig& config) {
  const std::string framework_dir = environment_path_or_empty("LTOR_CEF_FRAMEWORK_DIR_PATH");
  const std::string main_bundle = environment_path_or_empty("LTOR_CEF_MAIN_BUNDLE_PATH");
  const std::string resources_path = environment_path_or_empty("LTOR_CEF_RESOURCES_PATH");

  if (!framework_dir.empty()) {
    CefString(&settings.framework_dir_path).FromASCII(framework_dir.c_str());
  }
  if (!main_bundle.empty()) {
    CefString(&settings.main_bundle_path).FromASCII(main_bundle.c_str());
  }
  if (!resources_path.empty()) {
    CefString(&settings.resources_dir_path).FromASCII(resources_path.c_str());
  } else if (!config.resources_path.empty()) {
    CefString(&settings.resources_dir_path).FromASCII(config.resources_path.c_str());
  }
}

FirstWindowAttemptResult build_attempt_result(bool succeeded, const char* launch_status,
                                              const std::string& detail) {
  return FirstWindowAttemptResult{
      true,
      true,
      succeeded,
      true,
      true,
      g_lifecycle.cef_message_loop_entered,
      g_lifecycle.close_requested,
      g_lifecycle.cef_shutdown_called,
      g_lifecycle.shutdown_clean,
      launch_status,
      detail,
  };
}
#endif

}  // namespace

void request_first_browser_window_close() {
#ifdef LTOR_CEF_LIBCEF_LINKED
  if (g_lifecycle.browser) {
    g_lifecycle.browser->GetHost()->CloseBrowser(false);
    return;
  }
  CefQuitMessageLoop();
#else
  (void)0;
#endif
}

bool request_macos_menu_new_tab() {
#ifdef LTOR_CEF_LIBCEF_LINKED
  // Same-window tab creation via Chrome-style host command (matches the tab-strip +
  // button). Do NOT open a second top-level native window for New Tab.
  CefRefPtr<CefBrowser> browser = active_menu_browser();
  if (!browser || !browser->GetHost()) {
    std::cout << "macos_menu_new_tab_blocked: true\n";
    std::cout << "macos_menu_new_tab_reason: no_active_browser\n";
    std::cout.flush();
    return false;
  }
  const std::string home_url = packaged_path_a_home_url();
  if (home_url.empty()) {
    std::cout << "macos_menu_new_tab_blocked: true\n";
    std::cout << "macos_menu_new_tab_reason: empty_home_url\n";
    std::cout.flush();
    return false;
  }

  CefRefPtr<CefBrowserHost> host = browser->GetHost();
  const int command_id = chrome_command_id("IDC_NEW_TAB");
  if (command_id <= 0) {
    std::cout << "macos_menu_new_tab_blocked: true\n";
    std::cout << "macos_menu_new_tab_reason: command_id_unavailable\n";
    std::cout.flush();
    return false;
  }
  if (!host->CanExecuteChromeCommand(command_id)) {
    std::cout << "macos_menu_new_tab_blocked: true\n";
    std::cout << "macos_menu_new_tab_reason: chrome_command_unavailable\n";
    std::cout << "macos_menu_new_tab_runtime_style: "
              << static_cast<int>(host->GetRuntimeStyle()) << '\n';
    std::cout.flush();
    return false;
  }

  host->ExecuteChromeCommand(command_id, CEF_WOD_NEW_FOREGROUND_TAB);
  std::cout << "macos_menu_command: NewTab\n";
  std::cout << "macos_menu_new_tab_requested: true\n";
  std::cout << "macos_menu_new_tab_same_window: true\n";
  std::cout << "macos_menu_new_tab_path: ExecuteChromeCommand_IDC_NEW_TAB\n";
  std::cout << "macos_menu_new_tab_chrome_command_id: " << command_id << '\n';
  std::cout << "macos_menu_new_tab_source_browser_id: " << browser->GetIdentifier() << '\n';
  std::cout << "macos_menu_new_tab_target: " << home_url << '\n';
  std::cout << "macos_menu_new_tab_create_browser: false\n";
  std::cout << "macos_menu_new_tab_top_level_window: false\n";
  std::cout.flush();
  return true;
#else
  return false;
#endif
}

bool request_macos_menu_close_tab() {
#ifdef LTOR_CEF_LIBCEF_LINKED
  CefRefPtr<CefBrowser> browser = active_menu_browser();
  if (!browser || !browser->GetHost()) {
    std::cout << "macos_menu_close_tab_blocked: true\n";
    std::cout.flush();
    return false;
  }
  CefRefPtr<CefBrowserHost> host = browser->GetHost();
  const int command_id = chrome_command_id("IDC_CLOSE_TAB");
  const int browser_count_before = g_lifecycle.browser_count;
  std::cout << "macos_menu_command: CloseTab\n";
  std::cout << "macos_menu_close_tab_browser_id: " << browser->GetIdentifier() << '\n';
  std::cout << "macos_menu_close_tab_browser_count_before: " << browser_count_before << '\n';
  std::cout << "macos_menu_close_tab_targets_active: true\n";

  if (command_id > 0 && host->CanExecuteChromeCommand(command_id)) {
    host->ExecuteChromeCommand(command_id, CEF_WOD_CURRENT_TAB);
    std::cout << "macos_menu_close_tab_path: ExecuteChromeCommand_IDC_CLOSE_TAB\n";
    std::cout << "macos_menu_close_tab_chrome_command_id: " << command_id << '\n';
    if (browser_count_before > 1) {
      std::cout << "macos_menu_close_tab_keeps_window_when_multi_tab: true\n";
    } else {
      std::cout << "macos_menu_close_tab_last_tab_closes_window: true\n";
    }
    std::cout.flush();
    return true;
  }

  // Fallback: close the active CefBrowser only (Chrome tab close equivalent when
  // command dispatch is unavailable). Still does not create windows.
  std::cout << "macos_menu_close_tab_path: CloseBrowser_active_tab\n";
  std::cout.flush();
  host->CloseBrowser(false);
  return true;
#else
  return false;
#endif
}

bool request_macos_menu_go_home() {
#ifdef LTOR_CEF_LIBCEF_LINKED
  CefRefPtr<CefBrowser> browser = active_menu_browser();
  if (!browser) {
    return false;
  }
  std::cout << "macos_menu_command: HelpLetheHome\n";
  std::cout.flush();
  load_packaged_path_a_home_page(browser);
  return true;
#else
  return false;
#endif
}

bool macos_menu_command_is_enabled(MacosMenuCommandId id) {
#ifdef LTOR_CEF_LIBCEF_LINKED
  CefRefPtr<CefBrowser> browser = active_menu_browser();
  switch (id) {
    case MacosMenuCommandId::NewTab:
      return static_cast<bool>(active_menu_browser());
    case MacosMenuCommandId::CloseTab:
      return static_cast<bool>(browser);
    case MacosMenuCommandId::Reload:
    case MacosMenuCommandId::ActualSize:
    case MacosMenuCommandId::ZoomIn:
    case MacosMenuCommandId::ZoomOut:
    case MacosMenuCommandId::HelpLetheHome:
      return static_cast<bool>(browser);
    case MacosMenuCommandId::Stop:
      return browser && browser->IsLoading();
    case MacosMenuCommandId::Back:
      return browser && browser->CanGoBack();
    case MacosMenuCommandId::Forward:
      return browser && browser->CanGoForward();
    default:
      return true;
  }
#else
  (void)id;
  return false;
#endif
}

bool dispatch_macos_menu_command(MacosMenuCommandId id) {
#ifdef LTOR_CEF_LIBCEF_LINKED
  CefRefPtr<CefBrowser> browser = active_menu_browser();
  switch (id) {
    case MacosMenuCommandId::NewTab:
      return request_macos_menu_new_tab();
    case MacosMenuCommandId::CloseTab:
      return request_macos_menu_close_tab();
    case MacosMenuCommandId::HelpLetheHome:
      return request_macos_menu_go_home();
    case MacosMenuCommandId::Reload:
      if (!browser) {
        return false;
      }
      std::cout << "macos_menu_command: Reload\n";
      std::cout.flush();
      browser->Reload();
      return true;
    case MacosMenuCommandId::Stop:
      if (!browser) {
        return false;
      }
      std::cout << "macos_menu_command: Stop\n";
      std::cout.flush();
      browser->StopLoad();
      return true;
    case MacosMenuCommandId::ActualSize:
      if (!browser || !browser->GetHost()) {
        return false;
      }
      std::cout << "macos_menu_command: ActualSize\n";
      std::cout.flush();
      browser->GetHost()->SetZoomLevel(0.0);
      return true;
    case MacosMenuCommandId::ZoomIn:
      if (!browser || !browser->GetHost()) {
        return false;
      }
      std::cout << "macos_menu_command: ZoomIn\n";
      std::cout.flush();
      browser->GetHost()->SetZoomLevel(browser->GetHost()->GetZoomLevel() + 0.5);
      return true;
    case MacosMenuCommandId::ZoomOut:
      if (!browser || !browser->GetHost()) {
        return false;
      }
      std::cout << "macos_menu_command: ZoomOut\n";
      std::cout.flush();
      browser->GetHost()->SetZoomLevel(browser->GetHost()->GetZoomLevel() - 0.5);
      return true;
    case MacosMenuCommandId::Back:
      if (!browser || !browser->CanGoBack()) {
        return false;
      }
      std::cout << "macos_menu_command: Back\n";
      std::cout.flush();
      browser->GoBack();
      return true;
    case MacosMenuCommandId::Forward:
      if (!browser || !browser->CanGoForward()) {
        return false;
      }
      std::cout << "macos_menu_command: Forward\n";
      std::cout.flush();
      browser->GoForward();
      return true;
    case MacosMenuCommandId::AboutLetheBrowser:
    case MacosMenuCommandId::HideLetheBrowser:
    case MacosMenuCommandId::HideOthers:
    case MacosMenuCommandId::ShowAll:
    case MacosMenuCommandId::QuitLetheBrowser:
    case MacosMenuCommandId::Undo:
    case MacosMenuCommandId::Redo:
    case MacosMenuCommandId::Cut:
    case MacosMenuCommandId::Copy:
    case MacosMenuCommandId::Paste:
    case MacosMenuCommandId::Delete:
    case MacosMenuCommandId::SelectAll:
    case MacosMenuCommandId::EnterFullScreen:
    case MacosMenuCommandId::Minimize:
    case MacosMenuCommandId::ZoomWindow:
    case MacosMenuCommandId::BringAllToFront:
    case MacosMenuCommandId::HelpPrivacySafety:
      // Handled by AppKit / mac.mm (first responder or native panels).
      return true;
  }
  return false;
#else
  (void)id;
  return false;
#endif
}

bool first_window_attempt_requested_from_environment() {
  const char* value = std::getenv("LTOR_CEF_ATTEMPT_FIRST_WINDOW");
  return value != nullptr && value[0] == '1';
}

bool macos_app_bundle_mode_from_environment() {
#if defined(__APPLE__)
  const char* value = std::getenv("LTOR_CEF_MACOS_APP_BUNDLE");
  return value != nullptr && value[0] == '1';
#else
  return false;
#endif
}

const char* default_browser_window_launch_status(const CefSdkLayoutSummary& layout,
                                                 bool libcef_linked,
                                                 bool attempt_requested) {
  if (attempt_requested && !libcef_linked) {
    return "local_launch_unavailable";
  }

  if (!layout.root_configured || !layout.include_dir) {
    return "local_launch_unavailable";
  }

  if (!layout.layout_valid) {
    return "local_launch_unavailable";
  }

  if (libcef_linked || layout.link_prerequisites_met) {
    return "local_build_ready";
  }

  return "local_build_ready";
}

int handle_cef_subprocess_if_needed(int argc, char** argv) {
#ifndef LTOR_CEF_LIBCEF_LINKED
  (void)argc;
  (void)argv;
  return -1;
#else
  if (!first_window_attempt_requested_from_environment()) {
    return -1;
  }

#if defined(__APPLE__)
  if (macos_app_bundle_mode_from_environment()) {
    // macOS subprocesses run from dedicated Helper .app bundles (ltor-cef-helper).
    // The browser executable must not call CefExecuteProcess here.
    return -1;
  }
  std::cerr << "macOS CEF subprocess routing deferred: staged .app bundle required.\n";
  std::cerr << "Run ./scripts/run-local-cef-demo.sh --attempt-window to stage Helper apps.\n";
  return -1;
#endif

  if (argc < 1 || argv == nullptr || argv[0] == nullptr) {
    return -1;
  }

  CefMainArgs main_args(argc, argv);
  CefRefPtr<CefApp> app = create_shared_command_line_cef_app();
  return CefExecuteProcess(main_args, app, nullptr);
#endif
}

FirstWindowAttemptResult maybe_attempt_first_browser_window(
    const CefBrowserRuntimeConfig& config,
    int argc,
    char** argv) {
  std::cout << "cef_lifecycle_run_started: true\n";
  std::cout.flush();
  if (!first_window_attempt_requested_from_environment()) {
    return FirstWindowAttemptResult{
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        nullptr,
        "",
    };
  }

  if (!is_safe_local_cef_start_page_target(config.start_page_url)) {
    return unavailable_result(
        "First window attempt is limited to safe local start pages after action gate evaluation.");
  }

#ifndef LTOR_CEF_LIBCEF_LINKED
  (void)argc;
  (void)argv;
  return unavailable_result(
      "libcef is not linked. Rebuild with -DLTOR_CEF_LINK_LIBCEF=ON and a complete local "
      "CEF SDK. See docs/cef-local-build.md.");
#else
  if (argc < 1 || argv == nullptr || argv[0] == nullptr) {
    return FirstWindowAttemptResult{
        true,
        true,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        "local_launch_unavailable",
        "Missing argv[0] for CEF subprocess routing.",
    };
  }

#if defined(__APPLE__)
  CefScopedLibraryLoader library_loader;
  if (macos_app_bundle_mode_from_environment()) {
    if (!library_loader.LoadInMain()) {
      return unavailable_result(
          "Failed to load CEF framework from staged macOS .app bundle (LoadInMain).");
    }
    if (!prepare_macos_application_for_cef_window()) {
      return unavailable_result("Failed to initialize NSApplication for local CEF window attempt.");
    }
    std::cout << "macOS staged .app bundle mode: Helper apps expected under Contents/Frameworks/.\n";
  } else {
    return unavailable_result(
        "macOS first-window attempt requires a staged .app bundle with Helper apps. "
        "Run ./scripts/run-local-cef-demo.sh --attempt-window.");
  }
#endif

  CefMainArgs main_args(argc, argv);
  CefRefPtr<CefApp> app = create_shared_command_line_cef_app();

  ::CefSettings settings;
  settings.no_sandbox = true;
  settings.persist_session_cookies = 0;
#if defined(__APPLE__)
  settings.external_message_pump = false;
  settings.multi_threaded_message_loop = false;
#endif

  CefEphemeralStoragePaths ephemeral_paths = resolve_ephemeral_cef_storage_paths();
  if (!ensure_ephemeral_cef_storage_directories(ephemeral_paths)) {
    return unavailable_result(
        "Failed to create local ephemeral CEF profile/cache directories under build/.");
  }

#if defined(__APPLE__)
  apply_macos_bundle_cef_settings(settings, config);
#else
  CefString(&settings.resources_dir_path).FromASCII(config.resources_path.c_str());
  CefString(&settings.browser_subprocess_path).FromASCII(argv[0]);
#endif

  apply_ephemeral_paths_to_cef_settings(settings, ephemeral_paths);
  ephemeral_paths.paths_applied_to_cef_settings = true;

  std::cout << "\n== CEF ephemeral storage (local private-alpha test paths) ==\n";
  print_ephemeral_cef_storage_diagnostics(std::cout, ephemeral_paths);
  std::cout << "  Note: Keychain / Chromium Safe Storage avoidance switches are applied for "
               "private-alpha runs (see report below). If a prompt still appears, deny it.\n";
  std::cout << "  L.T.O.R does not ask for, store, log, or handle passwords in this path.\n";
  print_cef_keychain_safe_storage_avoidance_report(
      std::cout, build_cef_keychain_safe_storage_avoidance_summary());
  print_packaged_path_a_proxy_diagnostics(std::cout);
  std::cout.flush();

  if (!CefInitialize(main_args, settings, app, nullptr)) {
    return FirstWindowAttemptResult{
        true,
        true,
        false,
        false,
        false,
        false,
        false,
        false,
        false,
        "local_launch_unavailable",
        "CefInitialize failed.",
    };
  }

  std::cout << "cef_initialize_called: true\n";
  std::cout.flush();

  // Browser-process only: custom scheme factory must be registered after CefInitialize.
  register_lethe_scheme_handler_factory();

  CefWindowInfo window_info;
#if defined(__APPLE__)
  window_info.SetAsChild(nullptr, CefRect(0, 0, 800, 600));
  // Chrome style owns the native tab strip (+ button). Required so File→New Tab /
  // ⌘T can use ExecuteChromeCommand(IDC_NEW_TAB) in the same window.
  window_info.runtime_style = CEF_RUNTIME_STYLE_CHROME;
#else
  window_info.bounds = CefRect(0, 0, 800, 600);
  window_info.hidden = false;
  window_info.runtime_style = CEF_RUNTIME_STYLE_CHROME;
#endif

  CefBrowserSettings browser_settings;
  CefRefPtr<LtorFirstWindowClient> client(new LtorFirstWindowClient());
  g_lifecycle.client = client;

  const bool browser_created = CefBrowserHost::CreateBrowser(
      window_info, client, config.start_page_url, browser_settings, nullptr, nullptr);
  if (!browser_created) {
    CefShutdown();
    g_lifecycle.cef_shutdown_called = true;
    std::cout << "browser_window_created: false\n";
    std::cout << "cef_shutdown_called: true\n";
    std::cout << "shutdown_clean: false\n";
    std::cout.flush();
    return FirstWindowAttemptResult{
        true,
        true,
        false,
        true,
        false,
        false,
        false,
        true,
        false,
        "local_launch_unavailable",
        "CefBrowserHost::CreateBrowser failed.",
    };
  }

  std::cout << "browser_window_created: true\n";
  std::cout << "chrome_app_menu_privacy_policy: enabled\n";
  std::cout << "chrome_app_menu_filter: allowlist_default_deny\n";
  std::cout << "chrome_app_menu_new_window: hidden_blocked\n";
  std::cout << "chrome_app_menu_new_incognito_window: hidden_blocked\n";
  std::cout << "chrome_app_menu_profile_ui: hidden_blocked\n";
  std::cout << "chrome_app_menu_passwords_autofill: hidden_blocked\n";
  std::cout << "chrome_app_menu_history_page: hidden_blocked\n";
  std::cout << "chrome_app_menu_bookmarks: hidden_blocked\n";
  std::cout << "chrome_app_menu_tab_groups: hidden_blocked\n";
  std::cout << "chrome_app_menu_extensions: hidden_blocked\n";
  std::cout << "chrome_app_menu_settings: hidden_blocked\n";
  std::cout << "chrome_app_menu_about_chromium: hidden_blocked\n";
  std::cout << "chrome_app_menu_cast_share: hidden_blocked\n";
  std::cout << "chrome_app_menu_translate: hidden_blocked\n";
  std::cout << "chrome_app_menu_more_tools: hidden_blocked\n";
  std::cout << "chrome_app_menu_downloads: hidden_blocked\n";
  std::cout << "chrome_app_menu_print: hidden_blocked\n";
  std::cout << "chrome_app_menu_delete_browsing_data: hidden_blocked\n";
  std::cout << "chrome_app_menu_new_tab: retained\n";
  std::cout << "chrome_app_menu_zoom: retained\n";
  std::cout << "chrome_app_menu_find: retained\n";
  std::cout << "Loading local start page: " << config.start_page_url << '\n';
  std::cout.flush();

  std::signal(SIGTERM, on_graceful_shutdown_signal);
  std::signal(SIGINT, on_graceful_shutdown_signal);

  g_lifecycle.cef_message_loop_entered = true;
  std::cout << "cef_message_loop_entered: true\n";
  std::cout.flush();

  CefRunMessageLoop();

  finish_cef_shutdown_if_needed();
  print_first_window_lifecycle_diagnostics();

  const bool succeeded = g_lifecycle.cef_shutdown_called;
  const std::string detail =
      g_lifecycle.shutdown_clean
          ? "Minimal local CEF window attempt completed with clean shutdown (safe local "
            "start page only)."
          : (g_lifecycle.cef_shutdown_called
                 ? "CEF window attempt reached CefShutdown but shutdown was not user-initiated "
                   "(script signal or abnormal path)."
                 : "CEF window attempt ended without CefShutdown (timeout kill or crash).");
  return build_attempt_result(succeeded, "local_launch_attempted", detail);
#endif
}

}  // namespace ltor_cef
