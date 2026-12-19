function(enable_warnings target)
  target_compile_options(${target} PRIVATE
    -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
    -Wshadow -Wformat=2 -Wstrict-prototypes -Wmissing-prototypes
    -Wundef -Wvla -Wswitch-enum -Werror=unused-result
  )
endfunction()
