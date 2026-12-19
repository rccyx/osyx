add_service(battery)

# the charge callback restores the profile without launching the CLI.
target_sources(battery PRIVATE "${PROJECT_SOURCE_DIR}/controls/efficiency/src/profile.c")
target_include_directories(battery PRIVATE "${PROJECT_SOURCE_DIR}/controls/efficiency/src")
