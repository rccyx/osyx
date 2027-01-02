# add_part(network LIBRARIES Qt6::DBus) builds every .cpp in the folder into a
# library, so plugins share it and tests don't need Calamares
function(add_part name)
  cmake_parse_arguments(PARSE_ARGV 1 arg "" "" "LIBRARIES")
  file(GLOB sources CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/*.cpp")
  add_library(installer_${name} STATIC ${sources})
  set_target_properties(installer_${name} PROPERTIES
    AUTOMOC ON POSITION_INDEPENDENT_CODE ON)
  # includes start at src/, like "network/network.hpp"
  target_include_directories(installer_${name} PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}/..")
  target_link_libraries(installer_${name} PUBLIC Qt6::Core ryx::ryx ${arg_LIBRARIES})
  configure_target(installer_${name} EXCEPTIONS)
  # the tests link all of them
  set_property(GLOBAL APPEND PROPERTY INSTALLER_PARTS installer_${name})
endfunction()

# add_plugin(wifi viewmodule LIBRARIES installer_network) builds the folder into
# what Calamares loads. viewmodule is a screen, job is an install step
function(add_plugin name type)
  cmake_parse_arguments(PARSE_ARGV 2 arg "" "" "LIBRARIES")
  file(GLOB sources CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/*.cpp")
  calamares_add_plugin(${name}
    TYPE ${type}
    EXPORT_MACRO PLUGINDLLEXPORT_PRO
    SOURCES ${sources}
    LINK_PRIVATE_LIBRARIES ryx::ryx ${arg_LIBRARIES}
    SHARED_LIB)
  configure_target(calamares_${type}_${name} EXCEPTIONS)
endfunction()
