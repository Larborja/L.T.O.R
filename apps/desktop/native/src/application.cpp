#include "ltor_desktop/application.hpp"

#include "ltor_desktop/browser_shell.hpp"

#include <utility>

namespace ltor_desktop {

DesktopApplication::DesktopApplication(AppConfig config)
    : config_(std::move(config)) {}

int DesktopApplication::run() {
  BrowserShell shell(config_);
  return shell.run();
}

}  // namespace ltor_desktop
