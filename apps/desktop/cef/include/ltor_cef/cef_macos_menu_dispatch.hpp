#pragma once

#include "ltor_cef/cef_macos_menu_commands.hpp"

namespace ltor_cef {

/// Dispatch a browser-backed menu command on the UI thread path.
/// Returns false when the command cannot be applied safely (no browser, deferred, etc.).
bool dispatch_macos_menu_command(MacosMenuCommandId id);

/// Query whether a browser-backed command should currently be enabled.
bool macos_menu_command_is_enabled(MacosMenuCommandId id);

/// Create a new tab via the existing first-window client + home URL path.
bool request_macos_menu_new_tab();

/// Close the focused (or main) browser tab/window using existing CloseBrowser semantics.
bool request_macos_menu_close_tab();

/// Navigate the focused browser to lethe://home via the existing home loader.
bool request_macos_menu_go_home();

}  // namespace ltor_cef
