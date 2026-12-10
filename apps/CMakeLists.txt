# require cmake 3.25+ for c++23 and preset v6 support.
cmake_minimum_required(VERSION 3.25)

# the presets select one application, no other application is configured.
set(OSYX_PACKAGE "" CACHE STRING "Application directory")
if(NOT OSYX_PACKAGE MATCHES "^[a-z][a-z0-9_-]*$" OR
   NOT EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/${OSYX_PACKAGE}/CMakeLists.txt")
  message(FATAL_ERROR "select an application with just <recipe> <package> or package=<name> cmake --preset <preset>")
endif()

project(osyx LANGUAGES CXX)

if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux" OR
   NOT CMAKE_CXX_COMPILER_ID MATCHES "^(GNU|Clang)$")
  message(FATAL_ERROR "OSYX requires Linux and GCC or Clang")
endif()

# strict C++23 without gnu extensions.
set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# compilation database stays inside the selected package's build directory.
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
# keep the executable at <package>/build/<preset>/<binary> for package installers.
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}")

# use ccache if available, without overriding an explicit compiler launcher.
find_program(CCACHE_PATH ccache)
if(CCACHE_PATH AND NOT DEFINED CMAKE_CXX_COMPILER_LAUNCHER)
  set(CMAKE_CXX_COMPILER_LAUNCHER "${CCACHE_PATH}")
  message(STATUS "ccache found ===> enabling compiler cache")
endif()

list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/cmake")
include(Warnings)
include(Hardening)
include(Sanitizers)

option(BUILD_TESTS "Build tests" OFF)
if(BUILD_TESTS)
  enable_testing()
endif()

# the package owns its dependencies, targets, Qt resources and install rules.
add_subdirectory("${OSYX_PACKAGE}" _app)
