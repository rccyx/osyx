# just app shows the real screens with made-up disks and steps, it installs nothing ofc
set(preview "${CMAKE_CURRENT_BINARY_DIR}/preview")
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
# this was one link before, and a link can't hold the design
file(REMOVE "${preview}/qml")
file(MAKE_DIRECTORY "${preview}/qml")
file(CREATE_LINK "${INSTALLER_DEPS}/calamares/prefix/share/calamares/qml/calamares"
     "${preview}/qml/calamares" SYMBOLIC)
file(CREATE_LINK "${PROJECT_SOURCE_DIR}/packages/design" "${preview}/qml/design" SYMBOLIC)
