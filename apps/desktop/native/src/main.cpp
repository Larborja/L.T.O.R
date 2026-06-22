#include "ltor_desktop/app_config.hpp"
#include "ltor_desktop/application.hpp"

int main() {
  auto config = ltor_desktop::load_default_app_config();
  ltor_desktop::DesktopApplication app(config);
  return app.run();
}
