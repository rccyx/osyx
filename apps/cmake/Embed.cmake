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

# embed_design(launcher_core) puts the shared QML in the binary. Qt looks for
# modules in /qt/qml, so "import design" finds it
function(embed_design target)
  set(design "${PROJECT_SOURCE_DIR}/packages/design")
  file(GLOB_RECURSE shared CONFIGURE_DEPENDS "${design}/*.qml" "${design}/qmldir")
  qt_add_resources(${target} design PREFIX /qt/qml/design BASE "${design}" FILES ${shared})
endfunction()
