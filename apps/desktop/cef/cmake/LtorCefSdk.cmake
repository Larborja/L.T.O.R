# Local-only CEF SDK layout validation. Does not download or vendor CEF.

function(ltor_cef_validate_sdk_layout cef_root)
  set(_layout_valid FALSE)
  set(_include_dir FALSE)
  set(_resources_dir FALSE)
  set(_release_dir FALSE)
  set(_libcef_dll_dir FALSE)
  set(_cmake_dir FALSE)
  set(_libcef_binary FALSE)

  if(NOT cef_root OR NOT EXISTS "${cef_root}")
    set(LTOR_CEF_SDK_LAYOUT_VALID FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_INCLUDE_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_RESOURCES_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_RELEASE_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_LIBCEF_DLL_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_CMAKE_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_LIBCEF_BINARY FALSE PARENT_SCOPE)
    return()
  endif()

  if(EXISTS "${cef_root}/include")
    set(_include_dir TRUE)
  endif()
  if(EXISTS "${cef_root}/Resources")
    set(_resources_dir TRUE)
  endif()
  if(EXISTS "${cef_root}/Release")
    set(_release_dir TRUE)
  endif()
  if(EXISTS "${cef_root}/libcef_dll")
    set(_libcef_dll_dir TRUE)
  endif()
  if(EXISTS "${cef_root}/cmake")
    set(_cmake_dir TRUE)
  endif()

  if(EXISTS "${cef_root}/Release/libcef.so"
      OR EXISTS "${cef_root}/Release/libcef.dll"
      OR EXISTS "${cef_root}/Release/libcef.lib"
      OR EXISTS "${cef_root}/Release/Chromium Embedded Framework.framework")
    set(_libcef_binary TRUE)
  endif()

  if(_include_dir AND _resources_dir AND _release_dir)
    set(_layout_valid TRUE)
  endif()

  if(NOT _include_dir)
    message(STATUS "L.T.O.R CEF SDK: missing include/ under ${cef_root}")
  endif()
  if(NOT _resources_dir)
    message(STATUS "L.T.O.R CEF SDK: missing Resources/ under ${cef_root}")
  endif()
  if(NOT _release_dir)
    message(STATUS "L.T.O.R CEF SDK: missing Release/ under ${cef_root}")
  endif()
  if(_layout_valid AND NOT _libcef_binary)
    message(STATUS "L.T.O.R CEF SDK: Release/ present but libcef binary not detected")
  endif()
  if(_layout_valid AND NOT _libcef_dll_dir)
    message(STATUS "L.T.O.R CEF SDK: libcef_dll/ not found (required for libcef linking)")
  endif()
  if(_layout_valid AND NOT _cmake_dir)
    message(STATUS "L.T.O.R CEF SDK: cmake/ not found (required for libcef linking)")
  endif()

  set(LTOR_CEF_SDK_LAYOUT_VALID ${_layout_valid} PARENT_SCOPE)
  set(LTOR_CEF_SDK_INCLUDE_DIR ${_include_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_RESOURCES_DIR ${_resources_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_RELEASE_DIR ${_release_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_LIBCEF_DLL_DIR ${_libcef_dll_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_CMAKE_DIR ${_cmake_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_LIBCEF_BINARY ${_libcef_binary} PARENT_SCOPE)
endfunction()

function(ltor_cef_try_link_libcef target_name cef_root)
  if(NOT LTOR_CEF_LINK_LIBCEF)
    return()
  endif()

  if(NOT LTOR_CEF_SDK_LAYOUT_VALID)
    message(FATAL_ERROR
      "LTOR_CEF_LINK_LIBCEF=ON requires a complete CEF SDK layout (include/, Resources/, Release/). "
      "See docs/cef-local-build.md")
  endif()

  if(NOT LTOR_CEF_SDK_LIBCEF_DLL_DIR)
    message(FATAL_ERROR
      "LTOR_CEF_LINK_LIBCEF=ON requires libcef_dll/ in the CEF SDK at ${cef_root}")
  endif()

  if(NOT LTOR_CEF_SDK_CMAKE_DIR)
    message(FATAL_ERROR
      "LTOR_CEF_LINK_LIBCEF=ON requires cmake/ in the CEF SDK at ${cef_root}")
  endif()

  if(NOT LTOR_CEF_SDK_LIBCEF_BINARY)
    message(FATAL_ERROR
      "LTOR_CEF_LINK_LIBCEF=ON requires a libcef binary under ${cef_root}/Release/")
  endif()

  list(APPEND CMAKE_MODULE_PATH "${cef_root}/cmake")
  find_package(CEF REQUIRED)

  add_subdirectory(${CEF_LIBCEF_DLL_PATH} ltor_libcef_dll_wrapper)

  target_link_libraries(${target_name} PRIVATE libcef_dll_wrapper ${CEF_STANDARD_LIBS})
  target_compile_definitions(${target_name} PRIVATE LTOR_CEF_LIBCEF_LINKED=1)

  message(STATUS "L.T.O.R CEF: libcef_dll_wrapper linked for ${target_name}")
endfunction()
