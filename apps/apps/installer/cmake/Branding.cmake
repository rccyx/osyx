# our screens, logo, wallpapers and fonts, in the folder Calamares reads them from
set(repo "${PROJECT_SOURCE_DIR}/..")
set(branding "${CMAKE_CURRENT_BINARY_DIR}/branding/osyx")
execute_process(COMMAND "${repo}/brand/version" OUTPUT_VARIABLE version
  OUTPUT_STRIP_TRAILING_WHITESPACE COMMAND_ERROR_IS_FATAL ANY)

# a screen deleted from ui/ would stay here and still load
file(REMOVE_RECURSE "${branding}/design")
file(GLOB_RECURSE ui RELATIVE "${CMAKE_CURRENT_SOURCE_DIR}/ui"
     CONFIGURE_DEPENDS ui/*)
foreach(file IN LISTS ui)
  configure_file("ui/${file}" "${branding}/${file}" COPYONLY)
endforeach()
configure_file(branding/branding.desc "${branding}/branding.desc" @ONLY)
configure_file(branding/stylesheet.qss "${branding}/stylesheet.qss" COPYONLY)
configure_file("${repo}/brand/png/white/icon-256.png" "${branding}/logo.png"
               COPYONLY)

# every run links `theme` to one of these at random, see just run and the
# live system's installer service. the palettes live in themes.js
set(themes cinnabar labradorite cellini amber)
file(READ ui/design/tokens/themes.js palettes)
set(backgrounds)
foreach(theme IN LISTS themes)
  set(out "${branding}/themes/${theme}")
  string(REGEX MATCH "${theme}: {[^}]*background: \"(#[0-9a-f]+)\"" found
         "${palettes}")
  if(NOT found)
    message(FATAL_ERROR "themes.js has no background for ${theme}")
  endif()
  set(tint "${CMAKE_MATCH_1}")
  file(WRITE "${out}/name.js" ".pragma library\nvar name = \"${theme}\";\n")
  set(wallpaper "${repo}/home/.local/share/osyx/theming/flavors/${theme}/background.jpg")
  add_custom_command(
    OUTPUT "${out}/background.png"
    COMMAND magick "${wallpaper}" -auto-orient # tuff backgrounds trick
            -resize 1920x1080^ -gravity center -extent 1920x1080 -alpha off
            -blur 0x18 -fill "${tint}" -colorize 54% -background "${tint}"
            -vignette 0x120 -alpha remove -strip "PNG32:${out}/background.png"
    DEPENDS "${wallpaper}" ui/design/tokens/themes.js
    VERBATIM)
  list(APPEND backgrounds "${out}/background.png")
endforeach()
add_custom_target(backgrounds ALL DEPENDS ${backgrounds})

install(DIRECTORY "${branding}"
        DESTINATION "${CMAKE_INSTALL_FULL_SYSCONFDIR}/calamares/branding")
# Calamares looks for QML modules here, so "import design" finds the shared one
install(DIRECTORY "${PROJECT_SOURCE_DIR}/packages/design"
        DESTINATION "${CMAKE_INSTALL_DATADIR}/calamares/qml"
        FILES_MATCHING PATTERN "*.qml" PATTERN "*.qsb" PATTERN "qmldir")
install(DIRECTORY "${INSTALLER_DEPS}/fonts/"
        DESTINATION "${CMAKE_INSTALL_DATADIR}/fonts/osyx")
