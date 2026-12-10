find_package(Qt6 6.4 REQUIRED COMPONENTS Test)

add_executable(powyx_tests core.cpp)
powyx_target(powyx_tests)
target_link_libraries(powyx_tests PRIVATE powyx_core)

foreach(name IN ITEMS
    immediate_actions
    destructive_confirmation
    confirmation_timeout
    confirmation_switch
    config_commands_and_color
    config_invalid_values
    config_read_failure
    instance_exclusion
    instance_symlink
    action_exit_status
    action_missing_executable)
  add_test(NAME ${name} COMMAND powyx_tests ${name})
endforeach()

add_executable(powyx_ui_tests ui.cpp)
powyx_target(powyx_ui_tests)
target_link_libraries(powyx_ui_tests PRIVATE powyx_ui Qt6::Test)

foreach(name IN ITEMS
    mode_switch
    empty_task
    qml_loads
    centered_layout
    embedded_icons
    hover_glow
    escape_dismisses
    backdrop_ignored
    lock_selection
    suspend_selection
    reboot_confirmation
    shutdown_confirmation
    confirmation_expiry)
  add_test(NAME ${name} COMMAND powyx_ui_tests ${name})
  set_tests_properties(${name} PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software")
endforeach()

add_executable(powyx_job_tests jobs.cpp)
powyx_target(powyx_job_tests)
target_link_libraries(powyx_job_tests PRIVATE powyx_core Qt6::Test)
foreach(name IN ITEMS deadline schedule due task_success task_failure on_fail_matches on_fail_skips_success task_cancel exclusive_plans)
  add_test(NAME ${name} COMMAND powyx_job_tests $<TARGET_FILE:powyx> ${name})
endforeach()

add_executable(powyx_deferred_tests deferred.cpp)
powyx_target(powyx_deferred_tests)
target_link_libraries(powyx_deferred_tests PRIVATE powyx_ui Qt6::Test)
foreach(name IN ITEMS duration restore_schedule restore_task task_selection schedule_input)
  add_test(NAME ${name} COMMAND powyx_deferred_tests $<TARGET_FILE:powyx> ${name})
  set_tests_properties(${name} PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software")
endforeach()
