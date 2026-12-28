# keeps the app's errors in a file, because no one sees them when a key opens the app
add_library(errors STATIC src/log.cpp)
add_library(osyx::errors ALIAS errors)
target_include_directories(errors PUBLIC include)
configure_target(errors)

# the same for Qt apps, and it catches everything Qt prints too. Clock, Plate & similar 
# don't have Qt, so it's skipped there
find_package(Qt6 6.8 QUIET COMPONENTS Core)
if(Qt6_FOUND)
  add_library(errors_qt STATIC src/qt_log.cpp)
  add_library(osyx::errors_qt ALIAS errors_qt)
  target_link_libraries(errors_qt PUBLIC errors Qt6::Core)
  configure_target(errors_qt)
endif()
