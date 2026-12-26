# calamares ships no partitioning library. its partition module keeps the
# engine (device scan, autopartition, luks, resize jobs) next to its own
# widget ui, so we compile just the engine from the pinned source and drive
# it from our qml instead of their widgets
set(engine "${INSTALLER_DEPS}/calamares/source/src/modules/partition")
file(GLOB engine_sources CONFIGURE_DEPENDS
     "${engine}/Config.cpp" "${engine}/core/*.cpp" "${engine}/jobs/*.cpp")

find_package(KPMcore REQUIRED)

# the engine gates kpmcore api differences on WITH_KPMcore. calamares'
# KPMcoreHelper encodes the version as hex 0xMMmmpp, so 24.12.3 is 0x241203
math(EXPR kpmcore_version
  "(0x${KPMcore_VERSION_MAJOR} * 0x10000)+(0x${KPMcore_VERSION_MINOR} * 0x100)+(0x${KPMcore_VERSION_PATCH})"
  OUTPUT_FORMAT HEXADECIMAL)

# an object library so the engine lands inside the disk plugin itself.
# SYSTEM includes keep our warnings off code we don't own
add_library(disk_engine OBJECT ${engine_sources})
set_target_properties(disk_engine PROPERTIES
  AUTOMOC ON POSITION_INDEPENDENT_CODE ON)
target_compile_definitions(disk_engine PUBLIC
  WITH_KPMcore=${kpmcore_version} PLUGINDLLEXPORT_PRO)
target_include_directories(disk_engine SYSTEM PUBLIC
  "${engine}" "${engine}/core" "${engine}/jobs" ${KPMCORE_INCLUDE_DIR})
target_link_libraries(disk_engine PUBLIC
  Calamares::calamaresui kpmcore Qt6::Concurrent Qt6::DBus
  KF6::CoreAddons KF6::I18n KF6::WidgetsAddons)
