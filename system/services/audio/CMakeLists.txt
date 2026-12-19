add_service(audio)
pkg_check_modules(PULSE REQUIRED IMPORTED_TARGET libpulse)
target_link_libraries(audio PRIVATE PkgConfig::PULSE)
