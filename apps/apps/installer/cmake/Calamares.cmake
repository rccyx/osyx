# orch/setup builds the pinned Calamares and puts it here, with the fonts
set(data "$ENV{XDG_DATA_HOME}")
if(NOT data)
  set(data "$ENV{HOME}/.local/share")
endif()
set(INSTALLER_DEPS "${data}/osyx/installer/deps")
if(NOT EXISTS "${INSTALLER_DEPS}/calamares/prefix/.rev")
  message(FATAL_ERROR "Calamares is missing, run just setup")
endif()

# Calamares itself is built without it, so its plugins are too
set(CMAKE_INTERPROCEDURAL_OPTIMIZATION OFF)

include(GNUInstallDirs)
find_package(Calamares 3.3.14 EXACT REQUIRED CONFIG
  PATHS "${INSTALLER_DEPS}/calamares/prefix" NO_DEFAULT_PATH)
find_package(Qt6 REQUIRED COMPONENTS Concurrent DBus Quick)
find_package(KF6CoreAddons REQUIRED)
find_package(KF6I18n REQUIRED)
find_package(KF6WidgetsAddons REQUIRED)
