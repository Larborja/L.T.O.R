// Local-only CEF helper process entry point for macOS Helper app bundles.
// Based on the upstream CEF cefsimple helper pattern (BSD license).

#include "ltor_cef/cef_shared_command_line_app.hpp"

#include "include/cef_app.h"
#include "include/wrapper/cef_library_loader.h"

int main(int argc, char* argv[]) {
  CefScopedLibraryLoader library_loader;
  if (!library_loader.LoadInHelper()) {
    return 1;
  }

  CefMainArgs main_args(argc, argv);
  CefRefPtr<CefApp> app = ltor_cef::create_shared_command_line_cef_app();
  return CefExecuteProcess(main_args, app, nullptr);
}
