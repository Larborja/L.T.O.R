#pragma once

#include <string>

namespace ltor_cef {

/// True for lethe://home with optional trailing slash / query / fragment only.
/// Rejects unknown hosts, nested paths, and path traversal.
bool is_lethe_home_url(const std::string& url);

/// Register the bounded lethe:// scheme factory (browser process, after CefInitialize).
/// Only serves host/path equivalent of home; unknown routes fail closed (404).
void register_lethe_scheme_handler_factory();

}  // namespace ltor_cef
