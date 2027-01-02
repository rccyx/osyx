# finds the icon of a program or a website, and hands it to QML. Yours first, then
# the ones here in svg/, then the few an app carries for its own buttons
find_package(Qt6 6.8 QUIET COMPONENTS Quick)
if(Qt6Quick_FOUND)
  if(NOT TARGET settings)
    add_subdirectory("${PROJECT_SOURCE_DIR}/packages/settings" settings EXCLUDE_FROM_ALL)
  endif()
  file(GLOB sources CONFIGURE_DEPENDS src/*.cpp)
  add_library(icons STATIC ${sources})
  add_library(osyx::icons ALIAS icons)
  target_include_directories(icons PUBLIC include)
  target_link_libraries(icons PUBLIC osyx::settings Qt6::Quick)
  configure_target(icons)
endif()
