cmake_minimum_required(VERSION 3.20)

project(ltor_browser VERSION 0.1.0 LANGUAGES CXX)

set(LTOR_CEF_ROOT "" CACHE PATH "Path to an unpacked CEF binary distribution. Suggested local path: third_party_local/cef/cef_binary_* (see docs/cef-local-build.md). Leave empty to build the placeholder shell without CEF.")

option(LTOR_ENABLE_LOCAL_CEF "Build local-only ltor-cef-runtime browser window scaffold (requires LTOR_CEF_ROOT; not used in CI)" OFF)

option(LTOR_CEF_LINK_LIBCEF "Link libcef and enable opt-in first window attempt (requires complete local CEF SDK; not used in CI)" OFF)

add_subdirectory(apps/desktop/cef)
add_subdirectory(apps/desktop/native)
