#pragma once

#include <string>

#include "ltor_desktop/app_config.hpp"
#include "ltor_desktop/runtime_shell.hpp"

namespace ltor_desktop {

class BrowserShell {
 public:
  explicit BrowserShell(AppConfig config);

  int run();
  bool initialize();
  bool create_window();
  bool navigate(const std::string& url);
  bool request_download_placeholder(const std::string& url);
  bool request_new_identity_placeholder();
  void shutdown();

 private:
  void print_new_identity_plan() const;

  AppConfig config_;
  NativeRuntimeShell runtime_shell_;
  bool initialized_;
  bool window_created_;
  bool new_identity_wipe_in_progress_;
};

}  // namespace ltor_desktop
