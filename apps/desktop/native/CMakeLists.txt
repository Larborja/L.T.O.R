if(LTOR_WITH_CEF)
  message(FATAL_ERROR "Real CEF integration is not implemented yet. Configure the CEF SDK before enabling LTOR_WITH_CEF.")
endif()

add_executable(ltor-desktop
  src/main.cpp
)

target_compile_features(ltor-desktop PRIVATE cxx_std_17)

target_include_directories(ltor-desktop
  PRIVATE
    ${CMAKE_CURRENT_SOURCE_DIR}/include
)

target_compile_definitions(ltor-desktop
  PRIVATE
    LTOR_VERSION="${PROJECT_VERSION}"
)

target_link_libraries(ltor-desktop
  PRIVATE
    ltor_cef_placeholder
)
