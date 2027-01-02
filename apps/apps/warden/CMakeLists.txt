include(Embed)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS Quick Network Test)
# polkit's own library for asking the user, with Qt signals
pkg_check_modules(POLKIT REQUIRED IMPORTED_TARGET polkit-qt6-agent-1 polkit-qt6-core-1)
# knows if you're looking at Hyprland or a plain console
pkg_check_modules(LOGIND REQUIRED IMPORTED_TARGET libsystemd)
# the language gpg-agent speaks with its password box
pkg_check_modules(ASSUAN REQUIRED IMPORTED_TARGET libassuan gpg-error)
# puts the box above everything, even a fullscreen film
find_package(LayerShellQt 6.3 REQUIRED)

add_app(warden)
target_link_libraries(warden_core PUBLIC
  Qt6::Quick Qt6::Network osyx::errors_qt osyx::icons osyx::settings PkgConfig::POLKIT
  PkgConfig::LOGIND PkgConfig::ASSUAN
  LayerShellQt::Interface)
embed_ui(warden ICONS fingerprint lock key)

# GPG starts its own,  so a crash in one never takes the other down
add_executable(warden-gpg gpg/main.cpp)
target_link_libraries(warden-gpg PRIVATE warden_core)
configure_target(warden-gpg)

if(BUILD_TESTS)
  prepare_qt_tests()
  get_property(tests DIRECTORY PROPERTY TESTS)
  foreach(test IN LISTS tests)
    target_compile_definitions(${test} PRIVATE
      WARDEN_SOURCE_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
      WARDEN_EXECUTABLE="$<TARGET_FILE:warden>"
      WARDEN_GPG_EXECUTABLE="$<TARGET_FILE:warden-gpg>")
    add_dependencies(${test} warden warden-gpg)
  endforeach()
endif()
