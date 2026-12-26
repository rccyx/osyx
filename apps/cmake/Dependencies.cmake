# what every app uses. an app's own libraries go in its own CMakeLists.txt

# apps find their Debian libraries through pkg-config
find_package(PkgConfig REQUIRED)

# orch/packages.git pins it, orch puts it here. the ISO can't write to the repo,
# so it picks another folder
set(deps "$ENV{OSYX_DEPS}")
if(NOT deps)
  set(deps "${PROJECT_SOURCE_DIR}/.deps")
endif()
set(ryx_source "${deps}/ryx")
if(NOT EXISTS "${ryx_source}/CMakeLists.txt")
  message(FATAL_ERROR "ryx is missing, run just install")
endif()
# SYSTEM keeps our warnings out of its headers
add_subdirectory("${ryx_source}" "${CMAKE_BINARY_DIR}/ryx" EXCLUDE_FROM_ALL SYSTEM)

# Debian builds the toml++ library with exceptions and we build without, so take
# only its headers
find_package(tomlplusplus 3.4.0 CONFIG REQUIRED)
get_target_property(toml_headers tomlplusplus::tomlplusplus INTERFACE_INCLUDE_DIRECTORIES)
add_library(toml INTERFACE)
target_include_directories(toml SYSTEM INTERFACE "${toml_headers}")
target_compile_definitions(toml INTERFACE TOML_HEADER_ONLY=1 TOML_EXCEPTIONS=0)
