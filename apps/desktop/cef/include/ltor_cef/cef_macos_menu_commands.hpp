#pragma once

#include <cstddef>
#include <string>
#include <vector>

namespace ltor_cef {

/// Auditable command IDs for the native macOS menu bar (v0.1.4).
/// Only commands with real Lethe/CEF/AppKit backing are listed.
enum class MacosMenuCommandId {
  AboutLetheBrowser,
  HideLetheBrowser,
  HideOthers,
  ShowAll,
  QuitLetheBrowser,
  NewTab,
  CloseTab,
  Undo,
  Redo,
  Cut,
  Copy,
  Paste,
  Delete,
  SelectAll,
  Reload,
  Stop,
  ActualSize,
  ZoomIn,
  ZoomOut,
  EnterFullScreen,
  Back,
  Forward,
  Minimize,
  ZoomWindow,
  BringAllToFront,
  HelpPrivacySafety,
  HelpLetheHome,
};

enum class MacosMenuTopLevel {
  Application,
  File,
  Edit,
  View,
  History,
  Window,
  Help,
};

struct MacosMenuCommandInfo {
  MacosMenuCommandId id;
  MacosMenuTopLevel top_level;
  const char* title;
  /// When true, AppKit first-responder selectors handle the action (Edit menu).
  bool uses_appkit_first_responder;
  /// When true, command is intentionally deferred and must not appear in the menu.
  bool deferred;
};

/// Static catalog of v0.1.4 menu commands (deferred entries included for audits).
std::vector<MacosMenuCommandInfo> macos_menu_command_catalog();

/// Commands that must appear in the live menu (deferred=false).
std::vector<MacosMenuCommandInfo> macos_menu_live_commands();

bool macos_menu_includes_settings_item();
bool macos_menu_includes_bookmarks_menu();
bool macos_menu_includes_profiles_menu();
bool macos_menu_includes_new_window_item();
bool macos_menu_introduces_persistent_history();

/// Expected New Tab navigation target (bounded internal home).
const char* macos_menu_new_tab_target_url();

const char* macos_menu_top_level_title(MacosMenuTopLevel top_level);
const char* macos_menu_command_id_name(MacosMenuCommandId id);

/// Unique live command count (for tests).
std::size_t macos_menu_live_command_count();

}  // namespace ltor_cef
