set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS Quick Test)

add_app(launcher)
target_link_libraries(launcher_core PUBLIC Qt6::Quick)
file(GLOB_RECURSE qml CONFIGURE_DEPENDS ui/*.qml ui/qmldir)
qt_add_resources(launcher_core launcher_qml
  PREFIX / BASE "${CMAKE_CURRENT_SOURCE_DIR}" FILES ${qml})
# Qt looks for modules in /qt/qml, so "import design" finds the shared one
set(design "${PROJECT_SOURCE_DIR}/design")
file(GLOB_RECURSE shared CONFIGURE_DEPENDS "${design}/*.qml" "${design}/qmldir")
qt_add_resources(launcher_core launcher_design
  PREFIX /qt/qml/design BASE "${design}" FILES ${shared})

if(BUILD_TESTS)
  get_property(tests DIRECTORY PROPERTY TESTS)
  # Qt keeps its caches until the process ends, which counts as a leak
  set_tests_properties(${tests} PROPERTIES ENVIRONMENT
    "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software;ASAN_OPTIONS=detect_leaks=0")

  foreach(test IN LISTS tests)
    target_compile_definitions(${test} PRIVATE
      LAUNCHER_SOURCE_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
      LAUNCHER_EXECUTABLE="$<TARGET_FILE:launcher>")
    target_link_libraries(${test} PRIVATE Qt6::Test)
    add_dependencies(${test} launcher)
  endforeach()
endif()
