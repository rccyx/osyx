cmake_minimum_required(VERSION 3.29)
project(osyx-installer LANGUAGES CXX)

if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux")
  message(FATAL_ERROR "the installer requires Linux")
endif()

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

# orch/setup puts ryx, calamares and the fonts here
set(data "$ENV{XDG_DATA_HOME}")
if(NOT data)
  set(data "$ENV{HOME}/.local/share")
endif()
set(INSTALLER_DEPS "${data}/osyx/installer/deps" CACHE PATH "Pinned deps")
if(NOT EXISTS "${INSTALLER_DEPS}/calamares/prefix/.rev")
  message(FATAL_ERROR "missing dependencies, run just setup first")
endif()
set(CALAMARES_SOURCE "${INSTALLER_DEPS}/calamares/source")

set(SANITIZER "" CACHE STRING "Sanitizer profile: address, undefined, or empty")
set_property(CACHE SANITIZER PROPERTY STRINGS "" "address" "undefined")
if(SANITIZER AND NOT SANITIZER MATCHES "^(address|undefined)$")
  message(FATAL_ERROR "Unknown sanitizer profile: ${SANITIZER}")
endif()

include(GNUInstallDirs)

# third party targets never get our warnings or sanitizers
find_package(Calamares 3.3.14 EXACT REQUIRED CONFIG
  PATHS "${INSTALLER_DEPS}/calamares/prefix" NO_DEFAULT_PATH)
find_package(Qt6 REQUIRED COMPONENTS Concurrent DBus Quick)
find_package(KF6CoreAddons REQUIRED)
find_package(KF6I18n REQUIRED)
find_package(KF6WidgetsAddons REQUIRED)

# ryx is header only. an interface target instead of add_subdirectory, so
# cmake --install doesn't ship its headers into the iso
add_library(ryx INTERFACE)
add_library(ryx::ryx ALIAS ryx)
target_include_directories(ryx SYSTEM INTERFACE "${INSTALLER_DEPS}/ryx/include")

# every installer target: warnings, hardening and sanitizers. no
# -fno-exceptions or -fno-rtti, qt and calamares need both
function(installer_target target)
  target_compile_options(${target} PRIVATE
    -Wall -Wextra -Wpedantic -Werror
    -Wconversion -Wsign-conversion -Wshadow -Wformat=2 -Wnull-dereference
    -Wdouble-promotion -Wimplicit-fallthrough -Wold-style-cast
    -Woverloaded-virtual -Wnon-virtual-dtor -Wcast-align -Wcast-qual
    -Wmissing-declarations -Wredundant-decls -Wundef -Wunused
    -Wunreachable-code -Wextra-semi
    -fstack-protector-strong "$<$<NOT:$<CONFIG:Debug>>:-D_FORTIFY_SOURCE=2>"
    -ffunction-sections -fdata-sections)
  target_link_options(${target} PRIVATE
    -Wl,-z,relro -Wl,-z,now -Wl,--gc-sections)
  if(SANITIZER)
    target_compile_options(${target} PRIVATE
      -fsanitize=${SANITIZER} -fno-omit-frame-pointer)
    target_link_options(${target} PRIVATE -fsanitize=${SANITIZER})
  endif()
endfunction()

add_subdirectory(packages/app)
