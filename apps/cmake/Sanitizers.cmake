# just s builds the tests twice, once with each of these:
# address stops on reading or writing memory that isn't yours
# undefined stops on code with no defined meaning, like a signed overflow
set(SANITIZER "" CACHE STRING "Sanitizer: address, undefined, or empty")
if(NOT SANITIZER MATCHES "^(address|undefined)?$")
  message(FATAL_ERROR "Unknown sanitizer: ${SANITIZER}")
endif()

function(enable_sanitizers target)
  if(SANITIZER)
    # the frame pointer makes its stack traces readable
    target_compile_options(${target} PRIVATE -fsanitize=${SANITIZER} -fno-omit-frame-pointer
      # undefined only prints a warning otherwise, and the test still passes
      -fno-sanitize-recover=all)
    target_link_options(${target} PRIVATE -fsanitize=${SANITIZER})
  endif()
endfunction()
