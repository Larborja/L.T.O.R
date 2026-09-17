#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.4 native macOS menu bar.
# No app launch, Tor/CEF launch, GUI automation, network, upload, or release.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/v0.1.4-macos-native-menu-bar.md"
MENU_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_macos_menu_commands.hpp"
MENU_CPP="$ROOT/apps/desktop/cef/src/cef_macos_menu_commands.cpp"
DISPATCH_HPP="$ROOT/apps/desktop/cef/include/ltor_cef/cef_macos_menu_dispatch.hpp"
WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
WINDOW_MM="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window_mac.mm"
CMAKE="$ROOT/apps/desktop/cef/CMakeLists.txt"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: missing $label: $pattern" >&2
    exit 1
  fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then
    echo "error: forbidden $label: $pattern" >&2
    exit 1
  fi
}

echo "==> Lethe Browser v0.1.4 native macOS menu bar check"
echo "Repository: $ROOT"
echo

require_file "$DOC" "v0.1.4 menu doc"
require_file "$MENU_HPP" "menu commands header"
require_file "$MENU_CPP" "menu commands source"
require_file "$DISPATCH_HPP" "menu dispatch header"
require_file "$WINDOW_CPP" "runtime window"
require_file "$WINDOW_MM" "mac menu implementation"
require_file "$CMAKE" "cef cmake"
require_file "$PROTOTYPE" "prototype script"

doc="$(cat "$DOC")"
menu_hpp="$(cat "$MENU_HPP")"
menu_cpp="$(cat "$MENU_CPP")"
dispatch_hpp="$(cat "$DISPATCH_HPP")"
window_cpp="$(cat "$WINDOW_CPP")"
window_mm="$(cat "$WINDOW_MM")"
cmake="$(cat "$CMAKE")"
prototype="$(cat "$PROTOTYPE")"

require_pattern_in "$doc" "Lethe Browser" "doc app menu"
require_pattern_in "$doc" "File" "doc File"
require_pattern_in "$doc" "Edit" "doc Edit"
require_pattern_in "$doc" "View" "doc View"
require_pattern_in "$doc" "History" "doc History"
require_pattern_in "$doc" "Window" "doc Window"
require_pattern_in "$doc" "Help" "doc Help"
require_pattern_in "$doc" "lethe://home" "doc new tab target"
require_pattern_in "$doc" "Settings" "doc settings omission"
require_pattern_in "$doc" "New Window" "doc new window deferral"
require_pattern_in "$doc" "persistent" "doc no persistent history"
require_pattern_in "$doc" "does not guarantee anonymity" "doc anonymity disclaimer"

require_pattern_in "$menu_hpp" "MacosMenuCommandId" "command id enum"
require_pattern_in "$menu_hpp" "macos_menu_includes_settings_item" "settings query"
require_pattern_in "$menu_hpp" "macos_menu_includes_new_window_item" "new window query"
require_pattern_in "$menu_hpp" "macos_menu_new_tab_target_url" "new tab target helper"
require_pattern_in "$menu_cpp" 'return "lethe://home"' "new tab target value"
require_pattern_in "$menu_cpp" "macos_menu_includes_settings_item" "settings impl"
require_pattern_in "$menu_cpp" "return false" "settings false"
require_pattern_in "$menu_cpp" "macos_menu_includes_new_window_item" "new window impl"
require_pattern_in "$menu_cpp" "macos_menu_introduces_persistent_history" "history persistence query"

require_pattern_in "$dispatch_hpp" "dispatch_macos_menu_command" "dispatch API"
require_pattern_in "$dispatch_hpp" "request_macos_menu_new_tab" "new tab API"

require_pattern_in "$window_cpp" "request_macos_menu_new_tab" "window new tab"
require_pattern_in "$window_cpp" "ExecuteChromeCommand" "Chrome command tab path"
require_pattern_in "$window_cpp" "IDC_NEW_TAB" "IDC_NEW_TAB command"
require_pattern_in "$window_cpp" "IDC_CLOSE_TAB" "IDC_CLOSE_TAB command"
require_pattern_in "$window_cpp" "CEF_RUNTIME_STYLE_CHROME" "Chrome runtime style"
require_pattern_in "$window_cpp" "macos_menu_new_tab_same_window" "same-window new tab marker"
require_pattern_in "$window_cpp" "macos_menu_new_tab_path: ExecuteChromeCommand_IDC_NEW_TAB" "new tab chrome path marker"
require_pattern_in "$window_cpp" "macos_menu_new_tab_create_browser: false" "new tab does not CreateBrowser"
require_pattern_in "$window_cpp" "macos_menu_new_tab_top_level_window: false" "new tab not top-level window"
require_pattern_in "$window_cpp" "macos_menu_close_tab_path: ExecuteChromeCommand_IDC_CLOSE_TAB" "close tab chrome path"
require_pattern_in "$window_cpp" "macos_menu_close_tab_targets_active" "close targets active"
require_pattern_in "$window_cpp" "macos_menu_close_tab_window_kept" "multi-tab keeps window"
require_pattern_in "$window_cpp" "macos_menu_last_tab_closed_window" "last tab closes window"
require_pattern_in "$window_cpp" "macos_menu_focused_browser_id" "focused browser tracking log"
require_pattern_in "$window_cpp" "packaged_path_a_home_url" "home url for new tab"
require_pattern_in "$window_cpp" "dispatch_macos_menu_command" "dispatch impl"
require_pattern_in "$window_cpp" "CanGoBack" "back enable"
require_pattern_in "$window_cpp" "CanGoForward" "forward enable"
require_pattern_in "$window_cpp" "SetZoomLevel" "zoom API"
require_pattern_in "$window_cpp" "focused_browser" "focus tracking"
require_pattern_in "$window_cpp" "note_browser_got_focus" "focus helper"
require_pattern_in "$window_cpp" "OnGotFocus" "OnGotFocus handler"

# New Tab must not open a second top-level window via CreateBrowser.
if printf '%s\n' "$window_cpp" | awk '
  /bool request_macos_menu_new_tab\(/ {in_fn=1}
  in_fn && /CefBrowserHost::CreateBrowser/ {found=1}
  in_fn && /^}/ {exit}
  END { exit found ? 0 : 1 }
'; then
  echo "error: request_macos_menu_new_tab must not call CefBrowserHost::CreateBrowser" >&2
  exit 1
fi
# First-window bootstrap CreateBrowser remains required.
require_pattern_in "$window_cpp" "CefBrowserHost::CreateBrowser" "first-window CreateBrowser retained"

require_pattern_in "$window_mm" 'initWithTitle:@"File"' "File menu"
require_pattern_in "$window_mm" 'initWithTitle:@"Edit"' "Edit menu"
require_pattern_in "$window_mm" 'initWithTitle:@"View"' "View menu"
require_pattern_in "$window_mm" 'initWithTitle:@"History"' "History menu"
require_pattern_in "$window_mm" 'initWithTitle:@"Window"' "Window menu"
require_pattern_in "$window_mm" 'initWithTitle:@"Help"' "Help menu"
require_pattern_in "$window_mm" "About Lethe Browser" "About item"
require_pattern_in "$window_mm" "New Tab" "New Tab item"
require_pattern_in "$window_mm" "Close Tab" "Close Tab item"
require_pattern_in "$window_mm" "Privacy & Safety Information" "Help privacy"
require_pattern_in "$window_mm" "Lethe Browser Home" "Help home"
require_pattern_in "$window_mm" "orderFrontStandardAboutPanel" "native about"
require_pattern_in "$window_mm" "setServicesMenu" "Services menu"
require_pattern_in "$window_mm" "macos_native_menu_bar_installed" "install marker"
require_pattern_in "$window_mm" "macos_menu_settings_item: omitted" "settings omitted marker"
require_pattern_in "$window_mm" "macos_menu_new_window_item: deferred" "new window deferred marker"
require_pattern_in "$window_mm" '@selector(cut:)' "cut first responder"
require_pattern_in "$window_mm" '@selector(copy:)' "copy first responder"
require_pattern_in "$window_mm" '@selector(paste:)' "paste first responder"
require_pattern_in "$window_mm" '@selector(selectAll:)' "select all first responder"
require_pattern_in "$window_mm" "StripOsEditMenuInjections" "OS Edit injection stripper"
require_pattern_in "$window_mm" "NSDisabledDictationMenuItem" "dictation disable default"
require_pattern_in "$window_mm" "automaticallyInsertsWritingToolsItems" "writing tools auto-insert off"
require_pattern_in "$window_mm" "orderFrontCharacterPalette" "emoji retained via palette selector"
require_pattern_in "$window_mm" "macos_edit_os_writing_tools: suppressed" "writing tools suppressed marker"
require_pattern_in "$window_mm" "macos_edit_os_autofill: suppressed" "autofill suppressed marker"
require_pattern_in "$window_mm" "macos_edit_os_dictation: suppressed" "dictation suppressed marker"
require_pattern_in "$window_mm" "macos_edit_os_emoji_symbols: retained" "emoji retained marker"

require_pattern_absent "$window_mm" 'initWithTitle:@"Bookmarks"' "no Bookmarks menu"
require_pattern_absent "$window_mm" '@"Profiles"' "no Profiles menu"
require_pattern_absent "$window_mm" "Password Manager" "no Password Manager"
require_pattern_absent "$window_mm" '@"New Window"' "no New Window item"
require_pattern_absent "$window_mm" "Settings…" "no Settings item"
require_pattern_absent "$window_mm" "Settings..." "no Settings item alt"
require_pattern_absent "$window_mm" "Show Full History" "no full history"
require_pattern_absent "$window_mm" "Developer Tools" "no DevTools menu"

require_pattern_in "$cmake" "cef_macos_menu_commands.cpp" "cmake menu commands"

require_pattern_in "$prototype" "v0.1.4-macos-native-menu-bar-check" "prototype check command"

# Ensure settings helper remains false in source
if ! printf '%s\n' "$menu_cpp" | awk '
  /bool macos_menu_includes_settings_item/,/^}/ {
    if ($0 ~ /return false/) found=1
  }
  END { exit found ? 0 : 1 }
'; then
  echo "error: macos_menu_includes_settings_item must return false" >&2
  exit 1
fi

if ! printf '%s\n' "$menu_cpp" | awk '
  /bool macos_menu_includes_new_window_item/,/^}/ {
    if ($0 ~ /return false/) found=1
  }
  END { exit found ? 0 : 1 }
'; then
  echo "error: macos_menu_includes_new_window_item must return false" >&2
  exit 1
fi

echo "OK: v0.1.4 native macOS menu bar docs/sources (check-only; no GUI automation)."
