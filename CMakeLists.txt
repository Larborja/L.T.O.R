cmake_minimum_required(VERSION 3.20)

project(ltor_browser VERSION 0.1.0 LANGUAGES CXX)

option(LTOR_WITH_CEF "Enable real CEF integration when CEF is configured" OFF)

add_subdirectory(apps/desktop/cef)
add_subdirectory(apps/desktop/native)
