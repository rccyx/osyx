add_app(clock)
pkg_check_modules(CLOCK REQUIRED IMPORTED_TARGET pangocairo>=1.50 fontconfig sqlite3 libnotify)
target_link_libraries(clock_core PUBLIC PkgConfig::CLOCK osyx::errors)

if(BUILD_TESTS)
  get_property(tests DIRECTORY PROPERTY TESTS)
  # Fontconfig keeps its fonts until the process ends, which counts as  a leak
  file(WRITE "${CMAKE_CURRENT_BINARY_DIR}/leaks" "leak:libfontconfig.so\n")
  set_tests_properties(${tests} PROPERTIES
    ENVIRONMENT "LSAN_OPTIONS=suppressions=${CMAKE_CURRENT_BINARY_DIR}/leaks"
    FAIL_REGULAR_EXPRESSION "Fontconfig warning: using without calling FcInit")
  add_test(NAME clock.integration.worker COMMAND python3
    "${CMAKE_CURRENT_SOURCE_DIR}/tests/integration/worker.py" "$<TARGET_FILE:clock>")
  set_tests_properties(clock.integration.worker PROPERTIES TIMEOUT 25)
endif()
