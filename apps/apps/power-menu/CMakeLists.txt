include(Embed)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS DBus Quick Test)

add_app(power-menu)
# DBus asks logind if this machine can hibernate
target_link_libraries(power-menu_core PUBLIC Qt6::Quick osyx::errors_qt PRIVATE Qt6::DBus)
file(GLOB_RECURSE qml CONFIGURE_DEPENDS ui/*.qml ui/qmldir)
qt_add_resources(power-menu_core power_menu_qml
  PREFIX / BASE "${CMAKE_CURRENT_SOURCE_DIR}" FILES ${qml})
embed_design(power-menu_core)

# only the icons named here go in the binary. 
# the menu always shows the same ones.
# the launcher can show any icon, so it reads them from disk instead to be suuuuuuuper fast.
set(icons "${PROJECT_SOURCE_DIR}/../packages/icons")
set(files check lock suspend hibernate reboot shutdown schedule tasks)
list(TRANSFORM files PREPEND "${icons}/")
list(TRANSFORM files APPEND ".svg")
qt_add_resources(power-menu_core power_menu_icons
  PREFIX /icons BASE "${icons}" FILES ${files})

if(BUILD_TESTS)
  get_property(tests DIRECTORY PROPERTY TESTS)
  # Qt keeps its caches until the process ends, which counts as a leak
  set_tests_properties(${tests} PROPERTIES ENVIRONMENT
    "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software;ASAN_OPTIONS=detect_leaks=0")

  foreach(test IN LISTS tests)
    target_compile_definitions(${test} PRIVATE
      POWER_MENU_EXECUTABLE="$<TARGET_FILE:power-menu>")
    target_link_libraries(${test} PRIVATE Qt6::Test)
    add_dependencies(${test} power-menu)
  endforeach()
endif()
