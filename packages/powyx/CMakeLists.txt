cmake_minimum_required(VERSION 3.25)

project(powyx LANGUAGES CXX)

if(NOT CMAKE_SYSTEM_NAME STREQUAL "Linux")
  message(FATAL_ERROR "powyx requires Linux")
endif()

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_SOURCE_DIR}/cmake")
include(Warnings)
include(Hardening)
include(Sanitizers)

option(BUILD_TESTS "Build tests" OFF)

find_package(Qt6 6.4 REQUIRED COMPONENTS Quick Qml)
find_path(TOMLPLUSPLUS_INCLUDE_DIR NAMES toml++/toml.hpp REQUIRED)

find_program(CCACHE_PATH ccache)
if(CCACHE_PATH)
  set(CMAKE_CXX_COMPILER_LAUNCHER "${CCACHE_PATH}")
endif()

function(powyx_target target)
  target_include_directories(${target} PRIVATE "${PROJECT_SOURCE_DIR}/src")
  target_compile_options(${target} PRIVATE -fno-exceptions -fno-rtti)
  enable_warnings(${target})
  enable_hardening(${target})
  enable_sanitizers(${target})
endfunction()

add_library(powyx_core STATIC
  src/config/config.cpp
  src/model/selection.cpp
  src/jobs/store.cpp
  src/jobs/timer.cpp
  src/platform/exec.cpp
  src/platform/instance.cpp
)
powyx_target(powyx_core)
target_link_libraries(powyx_core PUBLIC Qt6::Core)
target_include_directories(powyx_core SYSTEM PRIVATE "${TOMLPLUSPLUS_INCLUDE_DIR}")
# the distro's shared toml++ library is built with exceptions enabled.
target_compile_definitions(powyx_core PRIVATE TOML_HEADER_ONLY=1 TOML_EXCEPTIONS=0)

add_library(powyx_ui OBJECT
  src/ui/controller.cpp
  src/ui/controller.hpp
  src/ui/deferred.cpp
  src/ui/deferred.hpp
  src/ui/scene.cpp
  src/ui/scene.hpp
)
set_target_properties(powyx_ui PROPERTIES AUTOMOC ON)
powyx_target(powyx_ui)
target_link_libraries(powyx_ui PUBLIC powyx_core Qt6::Quick Qt6::Qml)

qt_add_resources(powyx_ui "powyx_qml"
  PREFIX "/src"
  BASE "src/ui"
  FILES
    src/ui/Main.qml
    src/ui/Style.qml
    src/ui/qmldir
    src/ui/components/ActionButton.qml
    src/ui/components/ActionPanel.qml
    src/ui/components/ModePanel.qml
    src/ui/components/PendingPanel.qml
    src/ui/components/SchedulePanel.qml
    src/ui/components/TaskPanel.qml
    src/ui/components/TaskRow.qml
    src/ui/components/TimeWheel.qml
    src/ui/primitives/Divider.qml
    src/ui/primitives/DropDown.qml
    src/ui/primitives/GlassPanel.qml
    src/ui/primitives/SurfaceButton.qml
    src/ui/primitives/TextLabel.qml
    src/ui/primitives/TintedIcon.qml
    src/ui/effects/Backdrop.qml
    src/ui/tokens/Animations.qml
    src/ui/tokens/Colors.qml
    src/ui/tokens/Effects.qml
    src/ui/tokens/Spacing.qml
    src/ui/tokens/Typography.qml
    src/ui/tokens/qmldir
)

qt_add_resources(powyx_ui "powyx_icons"
  PREFIX "/"
  FILES
    icons/lock.svg
    icons/sleep.svg
    icons/restart.svg
    icons/shutdown.svg
    icons/now.svg
    icons/clock.svg
    icons/tasks.svg
    icons/check.svg
)

add_executable(powyx src/main.cpp src/app/app.cpp)
powyx_target(powyx)
target_link_libraries(powyx PRIVATE powyx_ui)

if(BUILD_TESTS)
  enable_testing()
  add_subdirectory(tests)
endif()

install(TARGETS powyx RUNTIME DESTINATION bin)
