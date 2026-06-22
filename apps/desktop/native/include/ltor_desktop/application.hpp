#pragma once

#include "ltor_desktop/app_config.hpp"

namespace ltor_desktop {

class DesktopApplication {
 public:
  explicit DesktopApplication(AppConfig config);

  int run();

 private:
  AppConfig config_;
};

}  // namespace ltor_desktop
