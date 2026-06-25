add_executable(ltor-desktop
  src/app_config.cpp
  src/application.cpp
  src/browser_shell.cpp
  src/main.cpp
  src/policy_bridge.cpp
  src/tor_status_bridge.cpp
  src/tor_runtime_bridge.cpp
  src/start_page_bridge.cpp
  src/enforcement_state_bridge.cpp
  src/action_gate_bridge.cpp
  src/new_identity_bridge.cpp
  src/navigation_bridge.cpp
  src/download_bridge.cpp
  src/cef_policy_enforcement.cpp
  src/cef_hook_interfaces.cpp
  src/navigation_gate.cpp
  src/download_gate.cpp
  src/permission_gate.cpp
  src/protocol_gate.cpp
  src/runtime_shell.cpp
)

target_compile_features(ltor-desktop PRIVATE cxx_std_17)

target_include_directories(ltor-desktop
  PRIVATE
    ${CMAKE_CURRENT_SOURCE_DIR}/include
)

file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/policy_summary.json" LTOR_POLICY_SUMMARY_JSON)
file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/tor_status.json" LTOR_TOR_STATUS_JSON)
file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/tor_runtime_summary.json" LTOR_TOR_RUNTIME_SUMMARY_JSON)
file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/start_page_summary.json" LTOR_START_PAGE_SUMMARY_JSON)
file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/new_identity_summary.json" LTOR_NEW_IDENTITY_SUMMARY_JSON)
file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/enforcement_state.json" LTOR_ENFORCEMENT_STATE_JSON)
file(TO_CMAKE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/generated/action_gate_summary.json" LTOR_ACTION_GATE_SUMMARY_JSON)

target_compile_definitions(ltor-desktop
  PRIVATE
    LTOR_VERSION="${PROJECT_VERSION}"
    LTOR_POLICY_SUMMARY_PATH="${LTOR_POLICY_SUMMARY_JSON}"
    LTOR_TOR_STATUS_PATH="${LTOR_TOR_STATUS_JSON}"
    LTOR_TOR_RUNTIME_SUMMARY_PATH="${LTOR_TOR_RUNTIME_SUMMARY_JSON}"
    LTOR_START_PAGE_SUMMARY_PATH="${LTOR_START_PAGE_SUMMARY_JSON}"
    LTOR_NEW_IDENTITY_SUMMARY_PATH="${LTOR_NEW_IDENTITY_SUMMARY_JSON}"
    LTOR_ENFORCEMENT_STATE_PATH="${LTOR_ENFORCEMENT_STATE_JSON}"
    LTOR_ACTION_GATE_SUMMARY_PATH="${LTOR_ACTION_GATE_SUMMARY_JSON}"
)

target_link_libraries(ltor-desktop
  PRIVATE
    ltor_cef_support
)
