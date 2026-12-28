include(Embed)

add_app(plate)
pkg_check_modules(PLATE REQUIRED IMPORTED_TARGET pangocairo>=1.50 fontconfig epoxy)
target_link_libraries(plate_core PUBLIC PkgConfig::PLATE osyx::errors)

file(GLOB shaders CONFIGURE_DEPENDS src/scene/shaders/*.glsl)
embed(plate_core shaders NAMESPACE plate FILES ${shaders})
embed(plate_core logo NAMESPACE plate FILES "${PROJECT_SOURCE_DIR}/../brand/svg/white/icon.svg")
