include(Embed)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS DBus Quick Test)

add_app(power-menu)
# DBus asks logind if this machine can hibernate
target_link_libraries(power-menu_core PUBLIC Qt6::Quick osyx::errors_qt PRIVATE Qt6::DBus)

# only the icons named here go in the binary. 
# the menu always shows the same ones.
# the launcher can show any icon, so it reads them from disk instead to be suuuuuuuper fast.
embed_ui(power-menu
  ICONS check lock suspend hibernate reboot shutdown schedule tasks)

if(BUILD_TESTS)
  prepare_qt_tests()
  get_property(tests DIRECTORY PROPERTY TESTS)
  foreach(test IN LISTS tests)
    target_compile_definitions(${test} PRIVATE
      POWER_MENU_EXECUTABLE="$<TARGET_FILE:power-menu>")
    add_dependencies(${test} power-menu)
  endforeach()
endif()
