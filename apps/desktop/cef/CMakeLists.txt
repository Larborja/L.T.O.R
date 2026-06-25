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

    # Future CEF wiring belongs here:
    # - include the CEF-provided cmake/cef_variables.cmake when available
    # - link libcef and libcef_dll_wrapper for the current platform
    # - copy runtime resources next to ltor-desktop after build
  else()
    message(WARNING "LTOR_CEF_ROOT was set but does not exist: ${LTOR_CEF_ROOT}. Building placeholder shell without CEF.")
  endif()
else()
  message(STATUS "LTOR_CEF_ROOT is not set. Building placeholder shell without CEF.")
endif()
