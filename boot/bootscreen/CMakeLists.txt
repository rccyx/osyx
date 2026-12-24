cmake_minimum_required(VERSION 3.25)
project(bootscreen VERSION 0.4.5 LANGUAGES C)

if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux")
  message(FATAL_ERROR "bootscreen requires Linux")
endif()

set(CMAKE_C_STANDARD 17)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
add_compile_definitions(_GNU_SOURCE _FILE_OFFSET_BITS=64)

option(BUILD_TESTS "Build tests" OFF)
set(SANITIZER "" CACHE STRING "Sanitizer: address, undefined, or empty")
set_property(CACHE SANITIZER PROPERTY STRINGS "" address undefined)

find_package(ZLIB REQUIRED)

function(configure_target target)
  target_compile_options(${target} PRIVATE
    -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
    -Wshadow -Wformat=2 -Wstrict-prototypes -Wmissing-prototypes
    -Wundef -Wvla -Wswitch-enum -Werror=unused-result
    -fstack-protector-strong)
  target_link_options(${target} PRIVATE -Wl,-z,relro,-z,now)
  if(SANITIZER STREQUAL "address")
    target_compile_options(${target} PRIVATE
      -fsanitize=address -fno-omit-frame-pointer -fno-pie)
    target_link_options(${target} PRIVATE -fsanitize=address -no-pie)
  elseif(SANITIZER STREQUAL "undefined")
    target_compile_options(${target} PRIVATE
      -fsanitize=undefined -fno-sanitize-recover=all -fno-omit-frame-pointer)
    target_link_options(${target} PRIVATE -fsanitize=undefined)
  elseif(SANITIZER)
    message(FATAL_ERROR "unknown sanitizer: ${SANITIZER}")
  endif()
endfunction()

# src/ minus main.c becomes a core library that the executable and every
# tests/*.c suite share
file(GLOB_RECURSE sources CONFIGURE_DEPENDS "${PROJECT_SOURCE_DIR}/src/*.c")
list(REMOVE_ITEM sources "${PROJECT_SOURCE_DIR}/src/main.c")
add_library(bootscreen_core STATIC ${sources})
target_include_directories(bootscreen_core PUBLIC src)
target_link_libraries(bootscreen_core PUBLIC ZLIB::ZLIB m)
# a build reads its assets from this checkout and the logo from OSyx's brand/
cmake_path(SET logo NORMALIZE
  "${PROJECT_SOURCE_DIR}/../../brand/png/white/icon-512.png")
target_compile_definitions(bootscreen_core PRIVATE
  BOOTSCREEN_SOURCE="${PROJECT_SOURCE_DIR}" BOOTSCREEN_LOGO="${logo}")
configure_target(bootscreen_core)

add_executable(bootscreen src/main.c)
target_link_libraries(bootscreen PRIVATE bootscreen_core)
configure_target(bootscreen)

if(BUILD_TESTS)
  enable_testing()
  file(GLOB suites CONFIGURE_DEPENDS "${PROJECT_SOURCE_DIR}/tests/*.c")
  foreach(source IN LISTS suites)
    get_filename_component(suite "${source}" NAME_WLE)
    add_executable(bootscreen-${suite} "${source}")
    target_include_directories(bootscreen-${suite} PRIVATE tests)
    target_link_libraries(bootscreen-${suite} PRIVATE bootscreen_core)
    configure_target(bootscreen-${suite})
    add_test(NAME bootscreen.${suite} COMMAND bootscreen-${suite})
  endforeach()
endif()
