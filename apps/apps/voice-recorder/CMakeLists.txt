include(Embed)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.8 REQUIRED COMPONENTS Quick Sql Test)
pkg_check_modules(VOICE REQUIRED IMPORTED_TARGET libpulse alsa sndfile)

add_app(voice-recorder)
target_link_libraries(voice-recorder_core PUBLIC
  Qt6::Quick Qt6::Sql osyx::errors_qt osyx::icons osyx::settings PkgConfig::VOICE)
embed_ui(voice-recorder ICONS back check pause pencil play scissors trash)

if(BUILD_TESTS)
  prepare_qt_tests()
endif()
