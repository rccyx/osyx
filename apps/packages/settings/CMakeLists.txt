# the theme and the TOML files every Qt app reads, and how it says what went wrong
# with them. Clock, Plate & similar don't have Qt, so it's skipped there
find_package(Qt6 6.8 QUIET COMPONENTS Gui)
if(Qt6_FOUND)
  # LiveTheme has signals, Qt generates code for it. the headers aren't next to the
  # sources, so it only finds the ones listed here
  set(CMAKE_AUTOMOC ON)
  add_library(settings STATIC
    include/settings/live_theme.hpp
    src/complaint.cpp src/live_theme.cpp src/table.cpp src/theme.cpp)
  add_library(osyx::settings ALIAS settings)
  target_include_directories(settings PUBLIC include)
  target_link_libraries(settings PUBLIC ryx::ryx toml Qt6::Gui)
  configure_target(settings)
endif()
