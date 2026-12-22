function(enable_warnings target)
  target_compile_options(${target} PRIVATE
    # the usual set, and any warning stops the build
    -Wall -Wextra -Wpedantic -Werror
    # numbers that change value when they change type
    -Wconversion -Wsign-conversion -Wdouble-promotion
    # a name that hides another one
    -Wshadow
    # printf formats that don't match, and null pointers it can see coming
    -Wformat=2 -Wnull-dereference
    # a case that falls into the next one by accident
    -Wimplicit-fallthrough
    # C casts, and casts that drop const or break alignment
    -Wold-style-cast -Wcast-qual -Wcast-align
    # classes that override the wrong function or don't clean up
    -Woverloaded-virtual -Wnon-virtual-dtor
    # leftovers: missing or repeated declarations, unknown macros, unused code
    -Wmissing-declarations -Wredundant-decls -Wundef -Wunused)

  # GCC doesn't have these two
  if(CMAKE_CXX_COMPILER_ID MATCHES "Clang")
    target_compile_options(${target} PRIVATE -Wunreachable-code -Wextra-semi)
  endif()
endfunction()
