include("${CMAKE_CURRENT_LIST_DIR}/cmake/LtorCefSdk.cmake")

add_library(ltor_cef_support INTERFACE)

# Placeholder builds never link libcef. LTOR_CEF_ROOT is optional and local-only.
# See docs/cef-local-build.md and third_party_local/README.md.
target_compile_definitions(ltor_cef_support INTERFACE LTOR_CEF_PLACEHOLDER=1)

if(LTOR_CEF_ROOT)
  if(EXISTS "${LTOR_CEF_ROOT}")
    message(STATUS "L.T.O.R CEF SDK path configured: ${LTOR_CEF_ROOT}")

    target_compile_definitions(ltor_cef_support
      INTERFACE
        LTOR_CEF_SDK_CONFIGURED=1
        LTOR_CEF_ROOT_PATH="${LTOR_CEF_ROOT}"
    )

    if(EXISTS "${LTOR_CEF_ROOT}/include")
      target_include_directories(ltor_cef_support INTERFACE "${LTOR_CEF_ROOT}/include")
    endif()
  else()
    message(WARNING "LTOR_CEF_ROOT was set but does not exist: ${LTOR_CEF_ROOT}. Building placeholder shell without CEF.")
  endif()
else()
  message(STATUS "LTOR_CEF_ROOT is not set. Building placeholder shell without CEF.")
endif()

if(LTOR_ENABLE_LOCAL_CEF)
  if(NOT LTOR_CEF_ROOT OR NOT EXISTS "${LTOR_CEF_ROOT}")
    message(FATAL_ERROR
      "LTOR_ENABLE_LOCAL_CEF=ON requires a valid LTOR_CEF_ROOT pointing at an unpacked CEF SDK. "
      "See docs/cef-local-build.md.")
  endif()

  if(NOT EXISTS "${LTOR_CEF_ROOT}/include")
    message(FATAL_ERROR "LTOR_CEF_ROOT is missing include/: ${LTOR_CEF_ROOT}")
  endif()

  ltor_cef_validate_sdk_layout("${LTOR_CEF_ROOT}")

  message(STATUS "Building local-only CEF browser runtime scaffold: ltor-cef-runtime")
  if(LTOR_CEF_SDK_LAYOUT_VALID)
    message(STATUS "L.T.O.R CEF SDK layout valid (layout_kind: ${LTOR_CEF_SDK_LAYOUT_KIND})")
    if(LTOR_CEF_SDK_RESOURCES_RESOLVED_PATH)
      message(STATUS "L.T.O.R CEF SDK resources path: ${LTOR_CEF_SDK_RESOURCES_RESOLVED_PATH}")
    endif()
  else()
    message(WARNING
      "L.T.O.R CEF SDK layout incomplete (layout_kind: ${LTOR_CEF_SDK_LAYOUT_KIND}). "
      "browser_window_launch will report local_launch_unavailable until fixed.")
  endif()

  set(LTOR_NATIVE_DIR "${CMAKE_SOURCE_DIR}/apps/desktop/native")

  set(_ltor_cef_runtime_sources
    src/cef_browser_runtime.cpp
    src/cef_browser_runtime_local.cpp
    src/cef_browser_runtime_window.cpp
    src/cef_packaged_path_a_runtime.cpp
    src/cef_packaged_path_a_home_search_bridge.cpp
    src/cef_lethe_scheme_handler.cpp
    src/cef_shared_command_line_app.cpp
    src/cef_sdk_validation.cpp
    src/cef_start_page.cpp
    src/cef_proxy_settings.cpp
    src/cef_tor_proxy_settings.cpp
    src/cef_tor_readiness_gate.cpp
    src/cef_proxy_apply_readiness_guard.cpp
    src/cef_proxy_apply_dry_run_report.cpp
    src/cef_proxy_apply_opt_in_manual_path.cpp
    src/cef_tor_opt_in_launch.cpp
    src/cef_tor_opt_in_launch_command.cpp
    src/cef_navigation_policy_hooks.cpp
    src/cef_download_permission_policy.cpp
    src/cef_popup_window_policy.cpp
    src/cef_javascript_dialog_policy.cpp
    src/cef_context_menu_policy.cpp
    src/cef_devtools_policy.cpp
    src/cef_clipboard_policy.cpp
    src/cef_file_dialog_policy.cpp
    src/cef_permission_request_policy.cpp
    src/cef_media_device_policy.cpp
    src/cef_printing_policy.cpp
    src/cef_ssl_certificate_policy.cpp
    src/cef_keychain_safe_storage_avoidance.cpp
    src/cef_request_resource_policy.cpp
    src/cef_cookie_policy.cpp
    src/cef_cache_storage_policy.cpp
    src/cef_service_worker_policy.cpp
    src/cef_extension_policy.cpp
    src/cef_storage_settings.cpp
    src/cef_ephemeral_storage.cpp
    src/cef_fingerprint_preferences.cpp
    src/cef_macos_menu_commands.cpp
    src/cef_chrome_app_menu_policy.cpp
    src/main.cpp
    ${LTOR_NATIVE_DIR}/src/navigation_gate.cpp
    ${LTOR_NATIVE_DIR}/src/download_gate.cpp
    ${LTOR_NATIVE_DIR}/src/permission_gate.cpp
    ${LTOR_NATIVE_DIR}/src/protocol_gate.cpp
    ${LTOR_NATIVE_DIR}/src/cef_hook_interfaces.cpp
    ${LTOR_NATIVE_DIR}/src/action_gate_bridge.cpp
  )
  if(APPLE)
    list(APPEND _ltor_cef_runtime_sources src/cef_browser_runtime_window_mac.mm)
  endif()

  add_executable(ltor-cef-runtime ${_ltor_cef_runtime_sources})

  if(LTOR_CEF_LINK_LIBCEF)
    target_compile_features(ltor-cef-runtime PRIVATE cxx_std_20)
  else()
    target_compile_features(ltor-cef-runtime PRIVATE cxx_std_17)
  endif()

  target_include_directories(ltor-cef-runtime
    PRIVATE
      ${CMAKE_CURRENT_SOURCE_DIR}/include
      ${LTOR_NATIVE_DIR}/include
      "${LTOR_CEF_ROOT}"
      "${LTOR_CEF_ROOT}/include"
  )

  set(_ltor_cef_runtime_defs
    LTOR_CEF_LOCAL_RUNTIME_SCAFFOLD=1
    LTOR_CEF_NAVIGATION_GATE_WIRED=1
    LTOR_CEF_DOWNLOAD_GATE_WIRED=1
    LTOR_CEF_PERMISSION_GATE_WIRED=1
    LTOR_CEF_PROTOCOL_GATE_WIRED=1
    LTOR_CEF_PROXY_SETTINGS_WIRED=1
    LTOR_CEF_STORAGE_SETTINGS_WIRED=1
    LTOR_CEF_FINGERPRINT_PREFERENCES_WIRED=1
    LTOR_CEF_ROOT_PATH="${LTOR_CEF_ROOT}"
    LTOR_APP_VERSION="${PROJECT_VERSION}"
  )

  if(EXISTS "${LTOR_CEF_ROOT}/include/cef_version.h")
    list(APPEND _ltor_cef_runtime_defs LTOR_CEF_HEADERS_AVAILABLE=1)
  endif()

  if(LTOR_CEF_SDK_LAYOUT_VALID)
    list(APPEND _ltor_cef_runtime_defs LTOR_CEF_SDK_LAYOUT_VALID=1)
  endif()

  target_compile_definitions(ltor-cef-runtime PRIVATE ${_ltor_cef_runtime_defs})

  if(APPLE)
    target_link_libraries(ltor-cef-runtime PRIVATE "-framework Cocoa")
  endif()

  ltor_cef_try_link_libcef(ltor-cef-runtime "${LTOR_CEF_ROOT}")

  if(LTOR_CEF_LINK_LIBCEF AND APPLE)
    add_executable(ltor-cef-helper
      src/cef_process_helper_mac.cc
      src/cef_shared_command_line_app.cpp
      src/cef_packaged_path_a_home_search_bridge.cpp
      src/cef_packaged_path_a_runtime.cpp
      src/cef_keychain_safe_storage_avoidance.cpp
    )
    target_compile_features(ltor-cef-helper PRIVATE cxx_std_20)
    target_include_directories(ltor-cef-helper
      PRIVATE
        ${CMAKE_CURRENT_SOURCE_DIR}/include
        "${LTOR_CEF_ROOT}"
        "${LTOR_CEF_ROOT}/include"
    )
    target_compile_definitions(ltor-cef-helper PRIVATE
      LTOR_CEF_LIBCEF_LINKED=1
      LTOR_CEF_PROXY_SETTINGS_WIRED=1
    )
    ltor_cef_try_link_libcef(ltor-cef-helper "${LTOR_CEF_ROOT}")
    message(STATUS "Building local-only macOS CEF helper executable: ltor-cef-helper")
  endif()
else()
  message(STATUS "LTOR_ENABLE_LOCAL_CEF is OFF. CEF browser runtime target (ltor-cef-runtime) is disabled.")
endif()
