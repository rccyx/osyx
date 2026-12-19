set(SANITIZER "" CACHE STRING "Sanitizer: address, undefined, or empty")
set_property(CACHE SANITIZER PROPERTY STRINGS "" address undefined)

function(enable_sanitizers target)
  if(SANITIZER STREQUAL "address")
    target_compile_options(${target} PRIVATE
      -fsanitize=address -fno-omit-frame-pointer -fno-pie)
    target_link_options(${target} PRIVATE -fsanitize=address -no-pie)
  elseif(SANITIZER STREQUAL "undefined")
    target_compile_options(${target} PRIVATE
      -fsanitize=undefined -fno-sanitize-recover=all -fno-omit-frame-pointer)
    target_link_options(${target} PRIVATE -fsanitize=undefined)
  elseif(SANITIZER)
    message(FATAL_ERROR "unknown sanitizer: ${SANITIZER}")
  endif()
endfunction()
