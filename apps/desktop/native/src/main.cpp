#include <iostream>

#include "ltor_desktop/app_config.hpp"

#ifndef LTOR_VERSION
#define LTOR_VERSION "0.1.0"
#endif

int main() {
  const auto config = ltor_desktop::default_app_config();

  std::cout << "L.T.O.R desktop host placeholder " << LTOR_VERSION << '\n';
  std::cout << "Target: Linux desktop\n";
  std::cout << "CEF integration: placeholder\n";
  std::cout << "Tor required: " << (config.tor_required ? "true" : "false") << '\n';
  std::cout << "Clear-net fallback allowed: "
            << (config.clearnet_fallback_allowed ? "true" : "false") << '\n';
  std::cout << "Wipe on close: " << (config.wipe_on_close ? "true" : "false") << '\n';

  // Security guardrail for the placeholder binary: fail if the default policy
  // is accidentally changed to allow non-Tor browsing.
  if (!config.tor_required || config.clearnet_fallback_allowed) {
    std::cerr << "Refusing to start with an unsafe default network policy.\n";
    return 2;
  }

  return 0;
}
