cmake_minimum_required(VERSION 3.25)
project(osyx_system LANGUAGES C)

if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux")
  message(FATAL_ERROR "OSYX system components require Linux")
endif()

set(CMAKE_C_STANDARD 17)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
add_compile_definitions(_GNU_SOURCE _FILE_OFFSET_BITS=64)

list(APPEND CMAKE_MODULE_PATH "${PROJECT_SOURCE_DIR}/cmake")
include(Warnings)
include(Hardening)
include(Sanitizers)

find_program(CCACHE_PATH ccache)
if(CCACHE_PATH)
  set(CMAKE_C_COMPILER_LAUNCHER "${CCACHE_PATH}")
endif()

option(BUILD_TESTS "Build tests" OFF)
if(BUILD_TESTS)
  enable_testing()
endif()

set(COMPONENT "all" CACHE STRING "System component to build")
file(GLOB entries CONFIGURE_DEPENDS RELATIVE "${PROJECT_SOURCE_DIR}"
  "controls/*/src/main.c" "services/*/src/main.c")
foreach(entry IN LISTS entries)
  string(REPLACE "/src/main.c" "" directory "${entry}")
  get_filename_component(name "${directory}" NAME)
  set(component_dir_${name} "${directory}")
  list(APPEND components "${name}")
endforeach()
set_property(CACHE COMPONENT PROPERTY STRINGS all ${components})
if(NOT COMPONENT STREQUAL "all")
  if(NOT COMPONENT IN_LIST components)
    message(FATAL_ERROR "Unknown component: ${COMPONENT}")
  endif()
  set(components "${COMPONENT}")
endif()

function(configure_target target)
  enable_warnings(${target})
  enable_hardening(${target})
  enable_sanitizers(${target})
endfunction()

if(NOT COMPONENT STREQUAL "secrets-sync")
  find_package(PkgConfig REQUIRED)
  pkg_check_modules(SYSTEMD REQUIRED IMPORTED_TARGET libsystemd)
endif()

if(COMPONENT STREQUAL "all" OR EXISTS "${PROJECT_SOURCE_DIR}/services/${COMPONENT}/${COMPONENT}.service")
  # reads system.toml. https://github.com/cktan/tomlc17, MIT, R261116 from
  # 2026-11-16, commit bfc5b9c. trixie has no TOML 1.1 library for C
  add_library(tomlc17 STATIC vendor/tomlc17/tomlc17.c)
  target_include_directories(tomlc17 SYSTEM PUBLIC vendor/tomlc17)
  # it isn't our code, so our linters don't look at it
  set_target_properties(tomlc17 PROPERTIES EXPORT_COMPILE_COMMANDS OFF)

  add_library(notifications STATIC common/notify.c common/settings.c common/option.c common/units.c common/changes.c)
  target_include_directories(notifications PUBLIC common)
  target_link_libraries(notifications PUBLIC tomlc17)
  configure_target(notifications)
  if(TARGET PkgConfig::SYSTEMD)
    target_sources(notifications PRIVATE common/session.c common/warning.c)
    target_link_libraries(notifications PUBLIC PkgConfig::SYSTEMD)
  endif()
  if(BUILD_TESTS)
    add_subdirectory(common/tests)
  endif()
endif()

# src/ minus main.c becomes a core library linked against ARGN, which the
# executable and every tests/*.c suite share.
function(add_program name)
  file(GLOB_RECURSE sources CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/src/*.c")
  list(REMOVE_ITEM sources "${CMAKE_CURRENT_SOURCE_DIR}/src/main.c")
  add_library(${name}_core STATIC ${sources})
  target_include_directories(${name}_core PUBLIC src)
  target_link_libraries(${name}_core PUBLIC ${ARGN})
  configure_target(${name}_core)

  add_executable(${name} src/main.c)
  target_link_libraries(${name} PRIVATE ${name}_core)
  configure_target(${name})

  if(BUILD_TESTS)
    file(GLOB suites CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/tests/*.c")
    foreach(source IN LISTS suites)
      get_filename_component(suite "${source}" NAME_WLE)
      set(target "${name}-${suite}")
      add_executable(${target} "${source}")
      target_include_directories(${target} PRIVATE "${PROJECT_SOURCE_DIR}/tests")
      target_compile_definitions(${target} PRIVATE
        SHIPPED_CONFIG="${PROJECT_SOURCE_DIR}/../home/.config")
      target_link_libraries(${target} PRIVATE ${name}_core)
      configure_target(${target})
      add_test(NAME ${name}.${suite} COMMAND ${target})
    endforeach()
  endif()
endfunction()

function(add_service name)
  if(NOT EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/${name}.service")
    message(FATAL_ERROR "Missing ${name}.service")
  endif()
  add_program(${name} notifications)
endfunction()

function(add_command name)
  add_executable(${name} src/main.c ${ARGN} "${PROJECT_SOURCE_DIR}/common/command.c")
  target_include_directories(${name} PRIVATE "${PROJECT_SOURCE_DIR}/common")
  target_link_libraries(${name} PRIVATE PkgConfig::SYSTEMD)
  configure_target(${name})
  if(BUILD_TESTS)
    add_test(NAME ${name}.unavailable
      COMMAND bash "${PROJECT_SOURCE_DIR}/tests/unavailable"
        "$<TARGET_FILE:${name}>" status on off)
  endif()
endfunction()

foreach(name IN LISTS components)
  add_subdirectory("${component_dir_${name}}" "${name}")
endforeach()
