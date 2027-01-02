include(Embed)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS Quick Network Test)
# puts the center above everything, and the popups under a fullscreen menu
find_package(LayerShellQt 6.3 REQUIRED)

add_app(notifications)
target_link_libraries(notifications_core PUBLIC
  Qt6::Quick Qt6::Network osyx::errors_qt osyx::icons osyx::settings LayerShellQt::Interface)
embed_ui(notifications)

if(BUILD_TESTS)
  prepare_qt_tests()
  get_property(tests DIRECTORY PROPERTY TESTS)
  foreach(test IN LISTS tests)
    target_compile_definitions(${test} PRIVATE
      NOTIFICATIONS_SOURCE_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
      NOTIFICATIONS_EXECUTABLE="$<TARGET_FILE:notifications>")
    add_dependencies(${test} notifications)
  endforeach()
endif()
