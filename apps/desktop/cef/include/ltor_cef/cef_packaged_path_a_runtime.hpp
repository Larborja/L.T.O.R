#pragma once

#include <iosfwd>
#include <string>

#ifdef LTOR_CEF_LIBCEF_LINKED
#include "include/cef_command_line.h"
#include "include/cef_frame.h"
#include "include/cef_browser.h"
#endif

namespace ltor_cef {

struct PackagedTorStatusSnapshot {
  bool valid = false;
  std::string tor_status;
  bool socks_ready = false;
  bool can_browse = false;
  bool cef_proxy_applied = false;
  bool cef_proxy_apply_after_socks_ready = false;
  std::string cef_proxy_status;
  bool browsing_unlock_allowed = false;
  int bootstrap_percent = 0;
};

bool packaged_path_a_mode_from_environment();
bool packaged_path_a_proxy_apply_gated_from_environment();
bool packaged_path_a_external_browsing_unlock_gated_from_environment();

PackagedTorStatusSnapshot read_packaged_tor_status_snapshot();
bool packaged_path_a_tor_proxy_applied_to_command_line();
bool packaged_path_a_external_browsing_is_unlocked();
bool packaged_path_a_external_browsing_allowed();

#ifdef LTOR_CEF_LIBCEF_LINKED
void apply_packaged_path_a_tor_proxy_to_command_line(
    CefRefPtr<CefCommandLine> command_line,
    const CefString& process_type = CefString());
#endif

bool probe_packaged_path_a_local_socks_reachable();
bool finalize_packaged_path_a_proxy_unlock_if_ready();
void mark_packaged_path_a_proxy_connection_failed(const std::string& failed_url);
bool poll_packaged_path_a_proxy_unlock_cycle();
void write_packaged_path_a_cef_proxy_applied_flag();
bool packaged_path_a_proxy_unlock_should_continue_polling();
void print_packaged_path_a_proxy_diagnostics(std::ostream& output);

std::string packaged_path_a_generated_start_page_path();
std::string packaged_path_a_start_page_file_url();
/// Internal identity for Lethe home in packaged Path A (no visible file:// path).
std::string packaged_path_a_home_url();
bool is_packaged_path_a_new_tab_target(const std::string& url);
std::string packaged_path_a_normalize_user_navigation_target(const std::string& raw);
bool is_lethe_nav_submit_url(const std::string& url);
std::string extract_lethe_nav_target(const std::string& url);
bool is_start_page_nav_query_url(const std::string& url);
std::string extract_start_page_nav_query_target(const std::string& url);
/// If Chromium omnibox rewrote a typed lethe:// URL into Google/DDG search, recover it.
std::string extract_lethe_scheme_from_omnibox_search_fallback(const std::string& url);

#ifdef LTOR_CEF_LIBCEF_LINKED
bool handle_packaged_path_a_home_search_navigation(CefRefPtr<CefFrame> frame, const std::string& url);
bool handle_start_page_file_nav_query(CefRefPtr<CefFrame> frame, const std::string& url);
void packaged_path_a_load_local_status_page(CefRefPtr<CefFrame> frame);
bool dispatch_private_alpha_navigation(CefRefPtr<CefBrowser> browser,
                                       CefRefPtr<CefFrame> frame,
                                       const std::string& raw_target,
                                       const char* source);
bool evaluate_private_alpha_external_navigation(CefRefPtr<CefBrowser> browser,
                                                CefRefPtr<CefFrame> frame,
                                                const std::string& url,
                                                bool user_gesture,
                                                const char* source);
#endif

}  // namespace ltor_cef
