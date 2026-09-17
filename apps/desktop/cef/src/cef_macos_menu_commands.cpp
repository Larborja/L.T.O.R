#include "ltor_cef/cef_macos_menu_commands.hpp"

#include <iterator>

namespace ltor_cef {

namespace {

const MacosMenuCommandInfo kCatalog[] = {
    {MacosMenuCommandId::AboutLetheBrowser, MacosMenuTopLevel::Application, "About Lethe Browser",
     false, false},
    {MacosMenuCommandId::HideLetheBrowser, MacosMenuTopLevel::Application, "Hide Lethe Browser",
     false, false},
    {MacosMenuCommandId::HideOthers, MacosMenuTopLevel::Application, "Hide Others", false, false},
    {MacosMenuCommandId::ShowAll, MacosMenuTopLevel::Application, "Show All", false, false},
    {MacosMenuCommandId::QuitLetheBrowser, MacosMenuTopLevel::Application, "Quit Lethe Browser",
     false, false},
    {MacosMenuCommandId::NewTab, MacosMenuTopLevel::File, "New Tab", false, false},
    {MacosMenuCommandId::CloseTab, MacosMenuTopLevel::File, "Close Tab", false, false},
    {MacosMenuCommandId::Undo, MacosMenuTopLevel::Edit, "Undo", true, false},
    {MacosMenuCommandId::Redo, MacosMenuTopLevel::Edit, "Redo", true, false},
    {MacosMenuCommandId::Cut, MacosMenuTopLevel::Edit, "Cut", true, false},
    {MacosMenuCommandId::Copy, MacosMenuTopLevel::Edit, "Copy", true, false},
    {MacosMenuCommandId::Paste, MacosMenuTopLevel::Edit, "Paste", true, false},
    {MacosMenuCommandId::Delete, MacosMenuTopLevel::Edit, "Delete", true, false},
    {MacosMenuCommandId::SelectAll, MacosMenuTopLevel::Edit, "Select All", true, false},
    {MacosMenuCommandId::Reload, MacosMenuTopLevel::View, "Reload", false, false},
    {MacosMenuCommandId::Stop, MacosMenuTopLevel::View, "Stop", false, false},
    {MacosMenuCommandId::ActualSize, MacosMenuTopLevel::View, "Actual Size", false, false},
    {MacosMenuCommandId::ZoomIn, MacosMenuTopLevel::View, "Zoom In", false, false},
    {MacosMenuCommandId::ZoomOut, MacosMenuTopLevel::View, "Zoom Out", false, false},
    {MacosMenuCommandId::EnterFullScreen, MacosMenuTopLevel::View, "Enter Full Screen", false,
     false},
    {MacosMenuCommandId::Back, MacosMenuTopLevel::History, "Back", false, false},
    {MacosMenuCommandId::Forward, MacosMenuTopLevel::History, "Forward", false, false},
    {MacosMenuCommandId::Minimize, MacosMenuTopLevel::Window, "Minimize", false, false},
    {MacosMenuCommandId::ZoomWindow, MacosMenuTopLevel::Window, "Zoom", false, false},
    {MacosMenuCommandId::BringAllToFront, MacosMenuTopLevel::Window, "Bring All to Front", false,
     false},
    {MacosMenuCommandId::HelpPrivacySafety, MacosMenuTopLevel::Help, "Privacy & Safety Information…",
     false, false},
    {MacosMenuCommandId::HelpLetheHome, MacosMenuTopLevel::Help, "Lethe Browser Home", false, false},
};

}  // namespace

std::vector<MacosMenuCommandInfo> macos_menu_command_catalog() {
  return std::vector<MacosMenuCommandInfo>(std::begin(kCatalog), std::end(kCatalog));
}

std::vector<MacosMenuCommandInfo> macos_menu_live_commands() {
  std::vector<MacosMenuCommandInfo> live;
  for (const auto& entry : kCatalog) {
    if (!entry.deferred) {
      live.push_back(entry);
    }
  }
  return live;
}

bool macos_menu_includes_settings_item() {
  return false;
}

bool macos_menu_includes_bookmarks_menu() {
  return false;
}

bool macos_menu_includes_profiles_menu() {
  return false;
}

bool macos_menu_includes_new_window_item() {
  // Deferred: Lethe has no proven multi-window ownership path with identical
  // Tor/SOCKS/CEF proxy inheritance beyond secondary-browser "new tab" creation.
  return false;
}

bool macos_menu_introduces_persistent_history() {
  return false;
}

const char* macos_menu_new_tab_target_url() {
  return "lethe://home";
}

const char* macos_menu_top_level_title(MacosMenuTopLevel top_level) {
  switch (top_level) {
    case MacosMenuTopLevel::Application:
      return "Lethe Browser";
    case MacosMenuTopLevel::File:
      return "File";
    case MacosMenuTopLevel::Edit:
      return "Edit";
    case MacosMenuTopLevel::View:
      return "View";
    case MacosMenuTopLevel::History:
      return "History";
    case MacosMenuTopLevel::Window:
      return "Window";
    case MacosMenuTopLevel::Help:
      return "Help";
  }
  return "";
}

const char* macos_menu_command_id_name(MacosMenuCommandId id) {
  switch (id) {
    case MacosMenuCommandId::AboutLetheBrowser:
      return "AboutLetheBrowser";
    case MacosMenuCommandId::HideLetheBrowser:
      return "HideLetheBrowser";
    case MacosMenuCommandId::HideOthers:
      return "HideOthers";
    case MacosMenuCommandId::ShowAll:
      return "ShowAll";
    case MacosMenuCommandId::QuitLetheBrowser:
      return "QuitLetheBrowser";
    case MacosMenuCommandId::NewTab:
      return "NewTab";
    case MacosMenuCommandId::CloseTab:
      return "CloseTab";
    case MacosMenuCommandId::Undo:
      return "Undo";
    case MacosMenuCommandId::Redo:
      return "Redo";
    case MacosMenuCommandId::Cut:
      return "Cut";
    case MacosMenuCommandId::Copy:
      return "Copy";
    case MacosMenuCommandId::Paste:
      return "Paste";
    case MacosMenuCommandId::Delete:
      return "Delete";
    case MacosMenuCommandId::SelectAll:
      return "SelectAll";
    case MacosMenuCommandId::Reload:
      return "Reload";
    case MacosMenuCommandId::Stop:
      return "Stop";
    case MacosMenuCommandId::ActualSize:
      return "ActualSize";
    case MacosMenuCommandId::ZoomIn:
      return "ZoomIn";
    case MacosMenuCommandId::ZoomOut:
      return "ZoomOut";
    case MacosMenuCommandId::EnterFullScreen:
      return "EnterFullScreen";
    case MacosMenuCommandId::Back:
      return "Back";
    case MacosMenuCommandId::Forward:
      return "Forward";
    case MacosMenuCommandId::Minimize:
      return "Minimize";
    case MacosMenuCommandId::ZoomWindow:
      return "ZoomWindow";
    case MacosMenuCommandId::BringAllToFront:
      return "BringAllToFront";
    case MacosMenuCommandId::HelpPrivacySafety:
      return "HelpPrivacySafety";
    case MacosMenuCommandId::HelpLetheHome:
      return "HelpLetheHome";
  }
  return "Unknown";
}

std::size_t macos_menu_live_command_count() {
  return macos_menu_live_commands().size();
}

}  // namespace ltor_cef
