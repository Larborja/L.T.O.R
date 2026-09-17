#include "ltor_cef/cef_chrome_app_menu_policy.hpp"

#include <algorithm>

namespace ltor_cef {
namespace {

const std::vector<ChromeAppMenuCommandPolicy>& allowlist_storage() {
  static const std::vector<ChromeAppMenuCommandPolicy> kAllow = {
      {"IDC_NEW_TAB", ChromeAppMenuPolicyAction::AllowDefault,
       "same-window Chromium tab; lethe://home enforced"},
      {"IDC_CLOSE_TAB", ChromeAppMenuPolicyAction::AllowDefault,
       "active-tab close; multi-tab keeps window"},
      {"IDC_ZOOM_MENU", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab zoom"},
      {"IDC_ZOOM_PLUS", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab zoom"},
      {"IDC_ZOOM_NORMAL", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab zoom"},
      {"IDC_ZOOM_MINUS", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab zoom"},
      {"IDC_FIND", ChromeAppMenuPolicyAction::AllowDefault, "page-local find"},
      {"IDC_FIND_NEXT", ChromeAppMenuPolicyAction::AllowDefault, "page-local find"},
      {"IDC_FIND_PREVIOUS", ChromeAppMenuPolicyAction::AllowDefault, "page-local find"},
      {"IDC_FIND_MENU", ChromeAppMenuPolicyAction::AllowDefault, "page-local find"},
      {"IDC_FIND_AND_EDIT_MENU", ChromeAppMenuPolicyAction::AllowDefault,
       "find + edit container"},
      {"IDC_EDIT_MENU", ChromeAppMenuPolicyAction::AllowDefault, "local edit"},
      {"IDC_CUT", ChromeAppMenuPolicyAction::AllowDefault, "local edit"},
      {"IDC_COPY", ChromeAppMenuPolicyAction::AllowDefault, "local edit"},
      {"IDC_PASTE", ChromeAppMenuPolicyAction::AllowDefault, "local edit"},
      {"IDC_FULLSCREEN", ChromeAppMenuPolicyAction::AllowDefault, "local window chrome"},
      {"IDC_STOP", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab navigation"},
      {"IDC_RELOAD", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab navigation"},
      {"IDC_RELOAD_BYPASSING_CACHE", ChromeAppMenuPolicyAction::AllowDefault,
       "focused-tab navigation"},
      {"IDC_BACK", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab history stack"},
      {"IDC_FORWARD", ChromeAppMenuPolicyAction::AllowDefault, "focused-tab history stack"},
  };
  return kAllow;
}

const std::vector<const char*>& always_block_storage() {
  static const std::vector<const char*> kBlock = {
      "IDC_NEW_WINDOW",
      "IDC_NEW_INCOGNITO_WINDOW",
      "IDC_OPTIONS",
      "IDC_ABOUT",
      "IDC_SHOW_HISTORY",
      "IDC_SHOW_HISTORY_SIDE_PANEL",
      "IDC_SHOW_HISTORY_CLUSTERS_SIDE_PANEL",
      "IDC_HISTORY_MENU",
      "IDC_RECENT_TABS_MENU",
      "IDC_RECENT_TABS_NO_DEVICE_TABS",
      "IDC_RECENT_TABS_LOGIN_FOR_DEVICE_TABS",
      "IDC_RECENT_TABS_SEE_DEVICE_TABS",
      "IDC_BOOKMARKS_MENU",
      "IDC_SHOW_BOOKMARK_MANAGER",
      "IDC_SHOW_BOOKMARK_BAR",
      "IDC_SHOW_BOOKMARK_SIDE_PANEL",
      "IDC_BOOKMARK_THIS_TAB",
      "IDC_BOOKMARK_ALL_TABS",
      "IDC_SAVED_TAB_GROUPS_MENU",
      "IDC_CREATE_NEW_TAB_GROUP",
      "IDC_CREATE_NEW_TAB_GROUP_TOP_LEVEL",
      "IDC_ADD_NEW_TAB_TO_GROUP",
      "IDC_CLOSE_TAB_GROUP",
      "IDC_FOCUS_NEXT_TAB_GROUP",
      "IDC_FOCUS_PREV_TAB_GROUP",
      "IDC_UNFOCUS_TAB_GROUP",
      "IDC_MANAGE_EXTENSIONS",
      "IDC_EXTENSIONS_SUBMENU",
      "IDC_EXTENSIONS_SUBMENU_MANAGE_EXTENSIONS",
      "IDC_EXTENSIONS_SUBMENU_VISIT_CHROME_WEB_STORE",
      "IDC_FIND_EXTENSIONS",
      "IDC_PASSWORDS_AND_AUTOFILL_MENU",
      "IDC_PROFILE_MENU_IN_APP_MENU",
      "IDC_PROFILE_MAIN_MENU",
      "IDC_SHOW_DOWNLOADS",
      "IDC_CLEAR_BROWSING_DATA",
      "IDC_SHOW_TRANSLATE",
      "IDC_SAVE_AND_SHARE_MENU",
      "IDC_SHARING_HUB",
      "IDC_SHARING_HUB_MENU",
      "IDC_SHARING_HUB_SCREENSHOT",
      "IDC_SEND_TAB_TO_SELF",
      "IDC_QRCODE_GENERATOR",
      "IDC_ROUTE_MEDIA",
      "IDC_SAVE_PAGE",
      "IDC_PRINT",
      "IDC_MORE_TOOLS_MENU",
      "IDC_DEV_TOOLS",
      "IDC_DEV_TOOLS_CONSOLE",
      "IDC_DEV_TOOLS_DEVICES",
      "IDC_DEV_TOOLS_INSPECT",
      "IDC_DEV_TOOLS_TOGGLE",
      "IDC_TASK_MANAGER",
      "IDC_TASK_MANAGER_APP_MENU",
      "IDC_PERFORMANCE",
      "IDC_HELP_PAGE_VIA_MENU",
      "IDC_HELP_PAGE_VIA_KEYBOARD",
  };
  return kBlock;
}

bool name_in_list(const std::vector<const char*>& list, const std::string& name) {
  return std::any_of(list.begin(), list.end(), [&](const char* item) {
    return item && name == item;
  });
}

}  // namespace

const std::vector<ChromeAppMenuCommandPolicy>& chrome_app_menu_allowlist() {
  return allowlist_storage();
}

const std::vector<const char*>& chrome_app_menu_always_block_idc_names() {
  return always_block_storage();
}

bool chrome_app_menu_command_name_is_allowed(const std::string& idc_name) {
  for (const auto& entry : allowlist_storage()) {
    if (idc_name == entry.idc_name &&
        entry.action == ChromeAppMenuPolicyAction::AllowDefault) {
      return true;
    }
  }
  return false;
}

bool chrome_app_menu_command_name_is_blocked(const std::string& idc_name) {
  if (chrome_app_menu_command_name_is_allowed(idc_name)) {
    return false;
  }
  if (name_in_list(always_block_storage(), idc_name)) {
    return true;
  }
  // Default-deny for unknown Chromium app-menu commands.
  return true;
}

bool chrome_app_menu_blocks_new_window() {
  return chrome_app_menu_command_name_is_blocked("IDC_NEW_WINDOW");
}
bool chrome_app_menu_blocks_new_incognito_window() {
  return chrome_app_menu_command_name_is_blocked("IDC_NEW_INCOGNITO_WINDOW");
}
bool chrome_app_menu_blocks_settings() {
  return chrome_app_menu_command_name_is_blocked("IDC_OPTIONS");
}
bool chrome_app_menu_blocks_extensions() {
  return chrome_app_menu_command_name_is_blocked("IDC_MANAGE_EXTENSIONS");
}
bool chrome_app_menu_blocks_bookmarks() {
  return chrome_app_menu_command_name_is_blocked("IDC_BOOKMARKS_MENU");
}
bool chrome_app_menu_blocks_history_page() {
  return chrome_app_menu_command_name_is_blocked("IDC_SHOW_HISTORY");
}
bool chrome_app_menu_blocks_passwords_autofill() {
  return chrome_app_menu_command_name_is_blocked("IDC_PASSWORDS_AND_AUTOFILL_MENU");
}
bool chrome_app_menu_blocks_about_chromium() {
  return chrome_app_menu_command_name_is_blocked("IDC_ABOUT");
}
bool chrome_app_menu_blocks_cast_share() {
  return chrome_app_menu_command_name_is_blocked("IDC_SAVE_AND_SHARE_MENU") &&
         chrome_app_menu_command_name_is_blocked("IDC_SHARING_HUB") &&
         chrome_app_menu_command_name_is_blocked("IDC_ROUTE_MEDIA");
}
bool chrome_app_menu_retains_new_tab() {
  return chrome_app_menu_command_name_is_allowed("IDC_NEW_TAB");
}
bool chrome_app_menu_retains_zoom() {
  return chrome_app_menu_command_name_is_allowed("IDC_ZOOM_MENU");
}
bool chrome_app_menu_retains_find() {
  return chrome_app_menu_command_name_is_allowed("IDC_FIND");
}

std::size_t chrome_app_menu_allowlist_size() {
  return allowlist_storage().size();
}
std::size_t chrome_app_menu_always_block_count() {
  return always_block_storage().size();
}

}  // namespace ltor_cef
