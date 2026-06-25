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

  message(STATUS "Building local-only CEF browser runtime scaffold: ltor-cef-runtime")

  set(LTOR_NATIVE_DIR "${CMAKE_SOURCE_DIR}/apps/desktop/native")

  add_executable(ltor-cef-runtime
    src/cef_browser_runtime.cpp
    src/cef_browser_runtime_local.cpp
    src/main.cpp
    ${LTOR_NATIVE_DIR}/src/navigation_gate.cpp
    ${LTOR_NATIVE_DIR}/src/cef_hook_interfaces.cpp
    ${LTOR_NATIVE_DIR}/src/action_gate_bridge.cpp
  )

  target_compile_features(ltor-cef-runtime PRIVATE cxx_std_17)

  target_include_directories(ltor-cef-runtime
    PRIVATE
      ${CMAKE_CURRENT_SOURCE_DIR}/include
      ${LTOR_NATIVE_DIR}/include
      "${LTOR_CEF_ROOT}/include"
  )

  set(_ltor_cef_runtime_defs
    LTOR_CEF_LOCAL_RUNTIME_SCAFFOLD=1
    LTOR_CEF_NAVIGATION_GATE_WIRED=1
    LTOR_CEF_ROOT_PATH="${LTOR_CEF_ROOT}"
    LTOR_APP_VERSION="${PROJECT_VERSION}"
  )

  if(EXISTS "${LTOR_CEF_ROOT}/include/cef_version.h")
    list(APPEND _ltor_cef_runtime_defs LTOR_CEF_HEADERS_AVAILABLE=1)
  endif()

  target_compile_definitions(ltor-cef-runtime PRIVATE ${_ltor_cef_runtime_defs})

  # Future local runtime work: link libcef, libcef_dll_wrapper, copy Resources/ and Release/.
else()
  message(STATUS "LTOR_ENABLE_LOCAL_CEF is OFF. CEF browser runtime target (ltor-cef-runtime) is disabled.")
endif()
