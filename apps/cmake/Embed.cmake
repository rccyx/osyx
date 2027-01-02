include(Design)

# embed(plate_core shaders FILES a.glsl b.glsl) puts the files in the binary, so
# an install stays one file. C++ gets them from "assets/shaders.hpp" as
# <app>::assets::SHADERS, a list of name and content
function(embed target name)
  cmake_parse_arguments(PARSE_ARGV 2 arg "" "NAMESPACE" "FILES")
  list(LENGTH arg_FILES count)
  string(TOUPPER "${name}" constant)

  set(entries "")
  foreach(file IN LISTS arg_FILES)
    cmake_path(GET file STEM stem)
    file(READ "${file}" content)
    string(APPEND entries "    {\"${stem}\", R\"osyx(${content})osyx\"},\n")
  endforeach()
  # a changed file has to land in the next build
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${arg_FILES})

  set(folder "${CMAKE_CURRENT_BINARY_DIR}/generated")
  file(CONFIGURE OUTPUT "${folder}/assets/${name}.hpp" @ONLY CONTENT
"#pragma once

#include <array>
#include <string_view>

namespace @arg_NAMESPACE@::assets {
struct @constant@_FILE
{
  std::string_view name, content;
};

inline constexpr std::array<@constant@_FILE, @count@> @constant@{{
@entries@}};
}
")
  target_include_directories(${target} PUBLIC "${folder}")
endfunction()

# embed_ui(launcher) puts the app's QML and the shared design in the binary. Qt looks
# for modules in /qt/qml, so "import design" finds it.
# embed_ui(power-menu ICONS lock reboot) adds icons from packages/icons/svg, and the
# shared Icon shows them by name
function(embed_ui app)
  cmake_parse_arguments(PARSE_ARGV 1 arg "" "" "ICONS")
  string(MAKE_C_IDENTIFIER "${app}" resource)

  set(folder "${CMAKE_CURRENT_SOURCE_DIR}")
  file(GLOB_RECURSE qml CONFIGURE_DEPENDS "${folder}/ui/*.qml" "${folder}/ui/qmldir")
  qt_add_resources(${app}_core ${resource}_qml PREFIX / BASE "${folder}" FILES ${qml})

  prepare_design()
  set(design "${PROJECT_SOURCE_DIR}/packages/design")
  file(GLOB_RECURSE shared CONFIGURE_DEPENDS "${design}/*.qml" "${design}/*.qsb"
       "${design}/qmldir")
  qt_add_resources(${app}_core design PREFIX /qt/qml/design BASE "${design}" FILES ${shared})

  if(arg_ICONS)
    set(icons "${PROJECT_SOURCE_DIR}/packages/icons")
    list(TRANSFORM arg_ICONS REPLACE "(.+)" "${icons}/svg/\\1.svg")
    qt_add_resources(${app}_core ${resource}_icons
      PREFIX /icons BASE "${icons}" FILES ${arg_ICONS})
  endif()
endfunction()

# lets the tests of a Qt app run without a screen
function(prepare_qt_tests)
  get_property(tests DIRECTORY PROPERTY TESTS)
  foreach(test IN LISTS tests)
    target_link_libraries(${test} PRIVATE Qt6::Test)
    # Qt keeps its caches until the process ends, which counts as a leak
    set_tests_properties(${test} PROPERTIES ENVIRONMENT
      "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software;ASAN_OPTIONS=detect_leaks=0")
  endforeach()
endfunction()
