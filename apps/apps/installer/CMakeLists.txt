# Calamares is the program, these are the steps and screens it loads. there's no
# main.cpp, so no add_app
list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/cmake")
include(Calamares)
include(DiskEngine)
include(Parts)
include(Design)
prepare_design()
include(Branding)
include(Preview)

# every folder in src/ with a CMakeLists.txt is a part or a plugin
file(GLOB folders CONFIGURE_DEPENDS src/*/CMakeLists.txt)
foreach(folder IN LISTS folders)
  cmake_path(GET folder PARENT_PATH folder)
  add_subdirectory("${folder}")
endforeach()

if(BUILD_TESTS)
  get_property(parts GLOBAL PROPERTY INSTALLER_PARTS)
  add_tests(installer LIBRARIES ${parts})
endif()

install(FILES config/settings.conf
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares")
install(DIRECTORY config/modules
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares")
