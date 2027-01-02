include(Embed)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS Quick Test)

add_app(launcher)
target_link_libraries(launcher_core PUBLIC Qt6::Quick osyx::errors_qt osyx::icons osyx::settings)
embed_ui(launcher)

if(BUILD_TESTS)
  prepare_qt_tests()
  get_property(tests DIRECTORY PROPERTY TESTS)
  foreach(test IN LISTS tests)
    target_compile_definitions(${test} PRIVATE
      LAUNCHER_SOURCE_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
      LAUNCHER_EXECUTABLE="$<TARGET_FILE:launcher>")
    add_dependencies(${test} launcher)
  endforeach()
endif()
