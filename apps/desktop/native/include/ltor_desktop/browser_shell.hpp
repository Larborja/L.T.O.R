#pragma once

#include <string>

#include "ltor_desktop/app_config.hpp"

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
  void print_policy_summary() const;
  void print_tor_status_summary() const;
  void print_enforcement_state_summary() const;
  void print_action_gate_summary() const;
  void print_cef_hook_interface_summary() const;
  void print_cef_policy_enforcement_summary() const;
  void print_new_identity_plan() const;

  AppConfig config_;
  bool initialized_;
  bool window_created_;
  bool new_identity_wipe_in_progress_;
};

}  // namespace ltor_desktop
