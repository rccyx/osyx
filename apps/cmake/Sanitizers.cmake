# expose a cached variable so devs or CI can pass -DSANITIZER=<profile> at configure time.
set(SANITIZER "" CACHE STRING "sanitizer profile: address, undefined, or empty")

# populate dropdown options in cmake-gui and ccmake (doesn't restrict cli input).
set_property(CACHE SANITIZER PROPERTY STRINGS "" "address" "undefined")

function(enable_sanitizers target)
  # exit early when no sanitizer is requested (default release/debug builds).
  if(NOT SANITIZER)
    return()
  endif()

  # block msvc because it uses /fsanitize=address and lacks gcc/clang flag parity.
  if(MSVC)
    message(FATAL_ERROR "sanitizer presets are configured for gcc/clang on linux.")
  endif()

  if(SANITIZER STREQUAL "address")
    # -fsanitize=address: instruments memory accesses to catch heap/stack/global buffer
    #   overflows, use-after-free, use-after-return, double-free, and memory leaks.
    # -fno-omit-frame-pointer: keeps the frame pointer register intact in every stack frame
    #   so crash stack traces remain complete and readable instead of truncated.
    target_compile_options(${target} PRIVATE
      -fsanitize=address
      -fno-omit-frame-pointer
    )
    # links the addresssanitizer runtime library (libasan) into the target.
    target_link_options(${target} PRIVATE
      -fsanitize=address
    )
    return()
  endif()

  if(SANITIZER STREQUAL "undefined")
    # -fsanitize=undefined: instruments code to catch c/c++ undefined behavior at runtime
    #   (signed integer overflow, null pointer dereference, misaligned access, div by zero).
    # -fno-sanitize-recover=undefined: forces an immediate crash on the first violation
    #   instead of printing a warning and continuing (critical so CI tests fail fast).
    # -fno-omit-frame-pointer: preserves full call stacks for accurate crash reports.
    target_compile_options(${target} PRIVATE
      -fsanitize=undefined
      -fno-sanitize-recover=undefined
      -fno-omit-frame-pointer
    )
    # links the undefinedbehaviorsanitizer runtime library (libubsan) into the target.
    target_link_options(${target} PRIVATE
      -fsanitize=undefined
    )
    return()
  endif()

  # fail fast on typos passed via cli (e.g. -DSANITIZER=adres) instead of silently ignoring them.
  message(FATAL_ERROR "unknown sanitizer profile: ${SANITIZER}")
endfunction()
