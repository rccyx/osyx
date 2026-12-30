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

add_subdirectory(src/process)
add_subdirectory(src/network)
add_subdirectory(src/placement)
add_subdirectory(src/retry)
add_subdirectory(src/disk)
add_subdirectory(src/stage)
add_subdirectory(src/wifi)

if(BUILD_TESTS)
  add_tests(installer
    LIBRARIES installer_network installer_placement installer_process installer_retry)
endif()

install(FILES config/settings.conf
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares")
install(DIRECTORY config/modules
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares")
