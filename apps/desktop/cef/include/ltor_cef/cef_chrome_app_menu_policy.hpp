#pragma once

#include <cstddef>
#include <string>
#include <vector>

namespace ltor_cef {

/// Stock Chromium three-dot / app-menu privacy policy for Path A Chrome style.
/// Native macOS menus remain the supported Lethe surface; the Chromium app menu
/// is reduced to a small allowlist of already-validated local tab actions.

enum class ChromeAppMenuPolicyAction {
  AllowDefault,  // visible + Chromium default execution
  HideAndBlock,  // not visible; OnChromeCommand returns true (blocks)
};

struct ChromeAppMenuCommandPolicy {
  const char* idc_name;
  ChromeAppMenuPolicyAction action;
  const char* reason;
};

/// Commands explicitly retained in the Chromium app menu (same-window New Tab,
/// Find, Zoom, basic Edit). Everything else is hidden and blocked.
const std::vector<ChromeAppMenuCommandPolicy>& chrome_app_menu_allowlist();

/// High-priority commands that must never remain exposed even if Chromium adds
/// them under a submenu we did not list individually.
const std::vector<const char*>& chrome_app_menu_always_block_idc_names();

bool chrome_app_menu_command_name_is_allowed(const std::string& idc_name);
bool chrome_app_menu_command_name_is_blocked(const std::string& idc_name);

/// Documentation / CI helpers (no CEF runtime required).
bool chrome_app_menu_blocks_new_window();
bool chrome_app_menu_blocks_new_incognito_window();
bool chrome_app_menu_blocks_settings();
bool chrome_app_menu_blocks_extensions();
bool chrome_app_menu_blocks_bookmarks();
bool chrome_app_menu_blocks_history_page();
bool chrome_app_menu_blocks_passwords_autofill();
bool chrome_app_menu_blocks_about_chromium();
bool chrome_app_menu_blocks_cast_share();
bool chrome_app_menu_retains_new_tab();
bool chrome_app_menu_retains_zoom();
bool chrome_app_menu_retains_find();

std::size_t chrome_app_menu_allowlist_size();
std::size_t chrome_app_menu_always_block_count();

}  // namespace ltor_cef
