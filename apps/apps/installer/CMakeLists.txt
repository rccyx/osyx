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

include(GNUInstallDirs)
list(APPEND CMAKE_MODULE_PATH "${PROJECT_SOURCE_DIR}/../../cmake")
include(Warnings)
include(Hardening)
include(Sanitizers)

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

# calamares loads our modules, so there's no program here and add_app doesn't
# fit. no -fno-exceptions or -fno-rtti either, qt and calamares need both
function(installer_target target)
  target_compile_options(${target} PRIVATE -ffunction-sections -fdata-sections)
  target_link_options(${target} PRIVATE -Wl,--gc-sections)
  enable_warnings(${target})
  enable_hardening(${target})
  enable_sanitizers(${target})
endfunction()

set(repo "${PROJECT_SOURCE_DIR}/../../..")
set(branding "${CMAKE_CURRENT_BINARY_DIR}/branding/osyx")
set(preview "${CMAKE_CURRENT_BINARY_DIR}/preview")
file(READ "${repo}/brand/VERSION" version)
string(STRIP "${version}" version)

add_subdirectory(src/wifi)
add_subdirectory(src/disk)
add_subdirectory(src/stage)

file(GLOB_RECURSE ui RELATIVE "${CMAKE_CURRENT_SOURCE_DIR}/ui"
     CONFIGURE_DEPENDS ui/*)
foreach(file IN LISTS ui)
  configure_file("ui/${file}" "${branding}/${file}" COPYONLY)
endforeach()
configure_file(branding/branding.desc "${branding}/branding.desc" @ONLY)
configure_file(branding/stylesheet.qss "${branding}/stylesheet.qss" COPYONLY)
configure_file("${repo}/brand/png/white/icon-256.png" "${branding}/logo.png"
               COPYONLY)

# every run links `theme` to one of these at random, see just app and the
# live system's installer service. the palettes live in themes.js
set(themes cinnabar labradorite cellini amber)
file(READ ui/design/tokens/themes.js palettes)
set(backgrounds)
foreach(theme IN LISTS themes)
  set(out "${branding}/themes/${theme}")
  string(REGEX MATCH "${theme}: {[^}]*background: \"(#[0-9a-f]+)\"" found
         "${palettes}")
  if(NOT found)
    message(FATAL_ERROR "themes.js has no background for ${theme}")
  endif()
  set(tint "${CMAKE_MATCH_1}")
  file(WRITE "${out}/name.js" ".pragma library\nvar name = \"${theme}\";\n")
  set(wallpaper "${repo}/home/flavors/themes/${theme}/background.jpg")
  add_custom_command(
    OUTPUT "${out}/background.png"
    COMMAND magick "${wallpaper}" -auto-orient
            -resize 1920x1080^ -gravity center -extent 1920x1080 -alpha off
            -blur 0x18 -fill "${tint}" -colorize 54% -background "${tint}"
            -vignette 0x120 -alpha remove -strip "PNG32:${out}/background.png"
    DEPENDS "${wallpaper}" ui/design/tokens/themes.js
    VERBATIM)
  list(APPEND backgrounds "${out}/background.png")
endforeach()
add_custom_target(backgrounds ALL DEPENDS ${backgrounds})

set(modules "${CMAKE_CURRENT_BINARY_DIR}/src")
file(GLOB configs CONFIGURE_DEPENDS config/modules/*.conf)
foreach(config IN LISTS configs)
  cmake_path(GET config FILENAME name)
  configure_file("${config}" "${preview}/modules/${name}" COPYONLY)
endforeach()
configure_file(preview/settings.conf "${preview}/settings.conf" @ONLY)
file(GLOB rehearsals RELATIVE "${CMAKE_CURRENT_SOURCE_DIR}/preview"
     CONFIGURE_DEPENDS preview/*-rehearsal.conf)
foreach(name welcomeq.conf finishedq.conf disk.conf ${rehearsals})
  configure_file("preview/${name}" "${preview}/modules/${name}" COPYONLY)
endforeach()
file(CREATE_LINK "${CMAKE_CURRENT_BINARY_DIR}/branding"
     "${preview}/branding" SYMBOLIC)
file(CREATE_LINK "${INSTALLER_DEPS}/calamares/prefix/share/calamares/qml"
     "${preview}/qml" SYMBOLIC)

install(FILES config/settings.conf
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares")
install(DIRECTORY config/modules
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares")
install(DIRECTORY "${branding}"
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares/branding")
install(DIRECTORY "${INSTALLER_DEPS}/fonts/"
        DESTINATION "${CMAKE_INSTALL_DATADIR}/fonts/osyx")
