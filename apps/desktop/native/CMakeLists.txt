add_executable(ltor-desktop
  src/app_config.cpp
  src/application.cpp
  src/browser_shell.cpp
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
    ltor_cef_support
)
