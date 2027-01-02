# 3.29 is the first that knows mold by name
cmake_minimum_required(VERSION 3.29)
project(osyx_apps LANGUAGES CXX)

# Wayland, systemd and /proc, none of it exists anywhere else
if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux")
  message(FATAL_ERROR "OSyx apps require Linux")
endif()

# ryx uses C++23 features older compilers don't have
# this codebase is C++23
if(NOT ((CMAKE_CXX_COMPILER_ID STREQUAL "GNU" AND CMAKE_CXX_COMPILER_VERSION VERSION_GREATER_EQUAL 14)
    OR (CMAKE_CXX_COMPILER_ID STREQUAL "Clang" AND CMAKE_CXX_COMPILER_VERSION VERSION_GREATER_EQUAL 19)))
  message(FATAL_ERROR "OSyx apps require GCC 14+ or Clang 19+")
endif()

set(CMAKE_CXX_STANDARD 23)
# fail when the compiler can't do C++23, cmake quietly picks an older one otherwise
set(CMAKE_CXX_STANDARD_REQUIRED ON)
# plain C++, no GNU extras, so GCC and Clang agree on the code
set(CMAKE_CXX_EXTENSIONS OFF)
# compile_commands.json, clangd and the linters read the flags from it
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
# nothing here uses C++ modules, and clangd can't read the flags GCC adds for them
set(CMAKE_CXX_SCAN_FOR_MODULES OFF)
# programs land at the top of the build folder, clock/build/release/clock
set(CMAKE_RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}")

# the test preset turns it on. 
# an install doesn't need to compile tests
option(BUILD_TESTS "Build tests" OFF)
if(BUILD_TESTS)
  # ctest only sees tests when this runs up here
  enable_testing()
endif()

# lets the includes below find the files in cmake/
list(APPEND CMAKE_MODULE_PATH "${PROJECT_SOURCE_DIR}/cmake")
include(Warnings)
include(Hardening)
include(Sanitizers)
include(Dependencies)

# what every lib/program or test of ours is compiled with. a function and
# not global flags, so ryx and Qt don't get our warnings. EXCEPTIONS is for the
# installer, Calamares needs them
function(configure_target target)
  cmake_parse_arguments(PARSE_ARGV 1 arg "EXCEPTIONS" "" "")
  if(NOT arg_EXCEPTIONS)
    # errors go through ryx, so exceptions and runtime type info are dead weight
    target_compile_options(${target} PRIVATE -fno-exceptions -fno-rtti)
  endif()
  target_compile_options(${target} PRIVATE
    # each function and variable apart, so the linker can drop the unused ones
    -ffunction-sections -fdata-sections)
  target_link_options(${target} PRIVATE -Wl,--gc-sections)
  enable_warnings(${target})
  enable_hardening(${target})
  enable_sanitizers(${target})
endfunction()

# add_tests(clock LIBRARIES clock_core) builds a test from every .cpp in tests/
function(add_tests name)
  cmake_parse_arguments(PARSE_ARGV 1 arg "" "" "LIBRARIES")

  set(tests "${CMAKE_CURRENT_SOURCE_DIR}/tests")
  file(GLOB_RECURSE suites CONFIGURE_DEPENDS RELATIVE "${tests}" "${tests}/*.cpp")
  foreach(suite IN LISTS suites)
    # tests/model/timer.cpp is clock.model.timer
    string(REGEX REPLACE "\\.cpp$" "" target "${name}.${suite}")
    string(REPLACE "/" "." target "${target}")
    add_executable(${target} "${tests}/${suite}")
    target_include_directories(${target} PRIVATE "${tests}")
    target_link_libraries(${target} PRIVATE ${arg_LIBRARIES})
    configure_target(${target})
    add_test(NAME ${target} COMMAND ${target})
    # a test that hangs fails, it doesn't hold up CI for hours
    set_tests_properties(${target} PROPERTIES TIMEOUT 60)
  endforeach()
endfunction()

# add_app(clock) builds clock from src/ and a test from every .cpp in tests/.
# an app only adds the libraries it needs
function(add_app name)
  # finds the files itself, CONFIGURE_DEPENDS looks again on every build. the
  # headers are for Qt, it generates code from some of them
  file(GLOB_RECURSE sources CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_SOURCE_DIR}/src/*.cpp" "${CMAKE_CURRENT_SOURCE_DIR}/src/*.hpp")

  # everything but main.cpp is a library, so tests use the app's real code and
  # it compiles once. a second main() wouldn't link
  list(REMOVE_ITEM sources "${CMAKE_CURRENT_SOURCE_DIR}/src/main.cpp")
  add_library(${name}_core STATIC ${sources})
  # includes start at src/, like "ui/ui.hpp"
  target_include_directories(${name}_core PUBLIC src)
  # ryx shows up in our headers, so whoever uses the library needs it too.
  # toml stays inside
  target_link_libraries(${name}_core PUBLIC ryx::ryx PRIVATE toml)
  configure_target(${name}_core)

  add_executable(${name} src/main.cpp)
  target_link_libraries(${name} PRIVATE ${name}_core)
  configure_target(${name})

  if(BUILD_TESTS)
    add_tests(${name} LIBRARIES ${name}_core)
  endif()
endfunction()

# one app at a time, so it builds without the libraries of the others. a package
# can build alone too, that's how it gets its own compile_commands.json
set(APP "" CACHE STRING "App or package to build")
if(EXISTS "${PROJECT_SOURCE_DIR}/apps/${APP}/CMakeLists.txt")
  # only the apps that link it compile it. compile_commands.json leaves them out,
  # or cppcheck looks for Qt's generated code in an app that never made it
  set(CMAKE_EXPORT_COMPILE_COMMANDS OFF)
  add_subdirectory(packages/errors EXCLUDE_FROM_ALL)
  add_subdirectory(packages/settings EXCLUDE_FROM_ALL)
  add_subdirectory(packages/icons EXCLUDE_FROM_ALL)
  set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
  add_subdirectory("apps/${APP}")
elseif(EXISTS "${PROJECT_SOURCE_DIR}/packages/${APP}/CMakeLists.txt")
  add_subdirectory("packages/${APP}")
else()
  message(FATAL_ERROR "Unknown app or package: ${APP}")
endif()
