# turns packages/design/tokens.toml into the QML our screens import, then compiles the
# shaders. It runs while CMake sets up, because the QML has to exist before Qt and
# qmllint look for it
function(prepare_design)
  set(design "${PROJECT_SOURCE_DIR}/packages/design")
  find_program(QSB qsb HINTS /usr/lib/qt6/bin REQUIRED)

  file(GLOB shaders CONFIGURE_DEPENDS "${design}/components/*.frag")
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
    "${design}/generate.py" "${design}/tokens.toml" ${shaders})
  execute_process(COMMAND python3 "${design}/generate.py" COMMAND_ERROR_IS_FATAL ANY)
  # one version for each kind of OpenGL a machine can have
  foreach(shader IN LISTS shaders)
    cmake_path(GET shader FILENAME name)
    execute_process(
      COMMAND "${QSB}" --glsl "100 es,120,150" -o "${design}/generated/${name}.qsb" "${shader}"
      COMMAND_ERROR_IS_FATAL ANY)
  endforeach()
endfunction()
