# turns packages/design/tokens.toml into the QML our screens import, then compiles the
# glass shader. it runs while CMake sets up, because the QML has to exist before Qt and
# qmllint look for it
function(prepare_design)
  set(design "${PROJECT_SOURCE_DIR}/packages/design")
  find_program(QSB qsb HINTS /usr/lib/qt6/bin REQUIRED)

  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
    "${design}/generate.py" "${design}/tokens.toml" "${design}/components/glass.frag")
  execute_process(COMMAND python3 "${design}/generate.py" COMMAND_ERROR_IS_FATAL ANY)
  # one version for each kind of OpenGL a machine can have
  execute_process(
    COMMAND "${QSB}" --glsl "100 es,120,150" -o "${design}/generated/glass.frag.qsb"
            "${design}/components/glass.frag"
    COMMAND_ERROR_IS_FATAL ANY)
endfunction()
