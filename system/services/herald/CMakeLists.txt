add_service(herald)
pkg_check_modules(SQLITE REQUIRED IMPORTED_TARGET sqlite3)
target_link_libraries(herald_core PUBLIC PkgConfig::SQLITE)

# these talk to the real program over a bus of their own
if(BUILD_TESTS)
  foreach(suite cards dnd window)
    add_executable(herald-bus-${suite} tests/integration/${suite}.c
      tests/integration/desktop.c)
    target_include_directories(herald-bus-${suite} PRIVATE "${PROJECT_SOURCE_DIR}/tests")
    target_link_libraries(herald-bus-${suite} PRIVATE PkgConfig::SYSTEMD)
    configure_target(herald-bus-${suite})
    add_test(NAME herald.bus.${suite}
      COMMAND dbus-run-session -- $<TARGET_FILE:herald-bus-${suite}> $<TARGET_FILE:herald>)
    set_tests_properties(herald.bus.${suite} PROPERTIES TIMEOUT 60)
  endforeach()
endif()
