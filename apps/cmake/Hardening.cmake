option(ENABLE_LTO "Enable link-time optimization for release builds" ON)
option(ENABLE_NATIVE "Optimize for the build machine's CPU" ON)

# mold is optional though
find_program(MOLD_PATH mold)

# probe once per configure rather than testing IPO for every target.
if(ENABLE_LTO AND CMAKE_BUILD_TYPE STREQUAL "Release")
  include(CheckIPOSupported)
  check_ipo_supported(RESULT ipo_supported OUTPUT ipo_error LANGUAGES CXX)
  if(NOT ipo_supported)
    message(FATAL_ERROR "release LTO unavailable: ${ipo_error}")
  endif()
endif()

function(enable_hardening target)
  target_compile_options(
    ${target}
    PRIVATE
      # use explicit error values instead of C++ exception unwinding.
      -fno-exceptions
      # remove runtime type information for owned application code.
      -fno-rtti
      # put functions and data in separate sections so the linker can discard unused code.
      -ffunction-sections
      -fdata-sections
      # protect vulnerable stack buffers with stack canaries.
      -fstack-protector-strong
      # libc bounds checks require compiler optimization.
      "$<$<CONFIG:Release,RelWithDebInfo,MinSizeRel>:-D_FORTIFY_SOURCE=2>"
  )

  if(ENABLE_NATIVE)
    # use the CPU instructions available on the machine compiling the application.
    target_compile_options(${target} PRIVATE -march=native)
  endif()

  if(ENABLE_LTO AND CMAKE_BUILD_TYPE STREQUAL "Release")
    # optimize across translation units instead of compiling them independently.
    set_property(TARGET ${target} PROPERTY INTERPROCEDURAL_OPTIMIZATION_RELEASE TRUE)
  endif()

  get_target_property(kind ${target} TYPE)
  if(kind MATCHES "^(EXECUTABLE|SHARED_LIBRARY|MODULE_LIBRARY)$")
    target_link_options(
      ${target}
      PRIVATE
        # discard unreferenced function and data sections.
        -Wl,--gc-sections
        # make dynamic relocation tables read-only.
        -Wl,-z,relro
        # resolve symbols at startup so the GOT can be fully protected.
        -Wl,-z,now
    )

    if(CMAKE_BUILD_TYPE STREQUAL "Release" AND MOLD_PATH)
      # use mold for faster release linking when installed.
      target_link_options(${target} PRIVATE -fuse-ld=mold)
    endif()

    if(kind STREQUAL "EXECUTABLE" AND CMAKE_BUILD_TYPE STREQUAL "Release")
      # remove symbol tables from the final release binary, never test binaries.
      add_custom_command(TARGET ${target} POST_BUILD
        COMMAND "${CMAKE_STRIP}" -s "$<TARGET_FILE:${target}>"
        VERBATIM
      )
    endif()
  endif()
endfunction()
