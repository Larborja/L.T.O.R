# Local-only CEF SDK layout validation. Does not download or vendor CEF.

function(ltor_cef_find_macos_framework_resources_path cef_root out_var)
  set(_framework "${cef_root}/Release/Chromium Embedded Framework.framework")
  if(NOT EXISTS "${_framework}")
    set(${out_var} "" PARENT_SCOPE)
    return()
  endif()

  foreach(_suffix
      "/Resources"
      "/Versions/A/Resources"
      "/Versions/Current/Resources")
    set(_candidate "${_framework}${_suffix}")
    if(EXISTS "${_candidate}")
      set(${out_var} "${_candidate}" PARENT_SCOPE)
      return()
    endif()
  endforeach()

  set(${out_var} "" PARENT_SCOPE)
endfunction()

function(ltor_cef_validate_sdk_layout cef_root)
  set(_layout_valid FALSE)
  set(_include_dir FALSE)
  set(_resources_dir FALSE)
  set(_release_dir FALSE)
  set(_libcef_dll_dir FALSE)
  set(_cmake_dir FALSE)
  set(_libcef_binary FALSE)
  set(_macos_framework_dir FALSE)
  set(_macos_framework_resources_dir FALSE)
  set(_layout_kind "unknown")
  set(_resources_resolved_path "")

  if(NOT cef_root OR NOT EXISTS "${cef_root}")
    set(LTOR_CEF_SDK_LAYOUT_VALID FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_LAYOUT_KIND "unknown" PARENT_SCOPE)
    set(LTOR_CEF_SDK_INCLUDE_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_RESOURCES_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_RELEASE_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_LIBCEF_DLL_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_CMAKE_DIR FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_LIBCEF_BINARY FALSE PARENT_SCOPE)
    set(LTOR_CEF_SDK_RESOURCES_RESOLVED_PATH "" PARENT_SCOPE)
    return()
  endif()

  if(EXISTS "${cef_root}/include")
    set(_include_dir TRUE)
  endif()
  if(EXISTS "${cef_root}/Resources")
    set(_resources_dir TRUE)
    set(_resources_resolved_path "${cef_root}/Resources")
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

  if(EXISTS "${cef_root}/Release/Chromium Embedded Framework.framework")
    set(_macos_framework_dir TRUE)
    set(_libcef_binary TRUE)
  endif()

  if(NOT _resources_resolved_path)
    ltor_cef_find_macos_framework_resources_path("${cef_root}" _macos_resources_path)
    if(_macos_resources_path)
      set(_resources_resolved_path "${_macos_resources_path}")
      set(_macos_framework_resources_dir TRUE)
    endif()
  endif()

  if(EXISTS "${cef_root}/Release/libcef.so"
      OR EXISTS "${cef_root}/Release/libcef.dll"
      OR EXISTS "${cef_root}/Release/libcef.lib")
    set(_libcef_binary TRUE)
  endif()

  if(_include_dir AND _resources_dir AND _release_dir)
    set(_layout_valid TRUE)
    set(_layout_kind "generic")
  elseif(_include_dir AND _release_dir AND _libcef_dll_dir AND _cmake_dir
      AND _macos_framework_dir AND _macos_framework_resources_dir)
    set(_layout_valid TRUE)
    set(_layout_kind "macos_framework")
  elseif(_macos_framework_dir)
    set(_layout_kind "macos_framework")
  endif()

  if(NOT _include_dir)
    message(STATUS "L.T.O.R CEF SDK: missing include/ under ${cef_root}")
  endif()
  if(NOT _release_dir)
    message(STATUS "L.T.O.R CEF SDK: missing Release/ under ${cef_root}")
  endif()
  if(NOT _layout_valid)
    if(_macos_framework_dir)
      if(NOT _libcef_dll_dir)
        message(STATUS "L.T.O.R CEF SDK: missing libcef_dll/ under ${cef_root}")
      endif()
      if(NOT _cmake_dir)
        message(STATUS "L.T.O.R CEF SDK: missing cmake/ under ${cef_root}")
      endif()
      if(NOT _macos_framework_resources_dir)
        message(STATUS
          "L.T.O.R CEF SDK: missing framework resources under "
          "${cef_root}/Release/Chromium Embedded Framework.framework")
      endif()
    else()
      if(NOT _resources_dir)
        message(STATUS "L.T.O.R CEF SDK: missing Resources/ under ${cef_root}")
      endif()
    endif()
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
  set(LTOR_CEF_SDK_LAYOUT_KIND "${_layout_kind}" PARENT_SCOPE)
  set(LTOR_CEF_SDK_INCLUDE_DIR ${_include_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_RESOURCES_DIR ${_resources_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_RELEASE_DIR ${_release_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_LIBCEF_DLL_DIR ${_libcef_dll_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_CMAKE_DIR ${_cmake_dir} PARENT_SCOPE)
  set(LTOR_CEF_SDK_LIBCEF_BINARY ${_libcef_binary} PARENT_SCOPE)
  set(LTOR_CEF_SDK_RESOURCES_RESOLVED_PATH "${_resources_resolved_path}" PARENT_SCOPE)
endfunction()

function(ltor_cef_try_link_libcef target_name cef_root)
  if(NOT LTOR_CEF_LINK_LIBCEF)
    return()
  endif()

  if(NOT LTOR_CEF_SDK_LAYOUT_VALID)
    message(FATAL_ERROR
      "LTOR_CEF_LINK_LIBCEF=ON requires a complete CEF SDK layout (generic or macOS framework). "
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

  # CEF's FindCEF.cmake expects CEF_ROOT (upstream name), not LTOR_CEF_ROOT.
  set(CEF_ROOT "${cef_root}" CACHE PATH "CEF binary distribution root" FORCE)

  list(APPEND CMAKE_MODULE_PATH "${cef_root}/cmake")
  find_package(CEF REQUIRED)

  if(NOT TARGET libcef_dll_wrapper)
    add_subdirectory("${CEF_LIBCEF_DLL_WRAPPER_PATH}" ltor_libcef_dll_wrapper EXCLUDE_FROM_ALL)
  endif()

  target_link_libraries(${target_name} PRIVATE libcef_dll_wrapper ${CEF_STANDARD_LIBS})
  target_compile_definitions(${target_name} PRIVATE LTOR_CEF_LIBCEF_LINKED=1)

  message(STATUS "L.T.O.R CEF: libcef_dll_wrapper linked for ${target_name}")
endfunction()
