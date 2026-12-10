function(enable_warnings target)
  if(MSVC)
    target_compile_options(
      ${target}
      PRIVATE
        /W4
        # /WX: treats all compiler warnings as build-breaking errors.
        /WX
        # /permissive-: enforces strict standard c++ conformance and disables non-standard msvc extensions.
        /permissive-
    )
    return()
  endif()

  target_compile_options(
    ${target}
    PRIVATE
      # baseline diagnostics covering common bugs (uninitialized variables, broken constructs).
      -Wall
      # extra diagnostics not in -Wall (e.g. unused parameters, missing field initializers, sign compare).
      -Wextra
      # rejects non-standard compiler extensions to enforce strict iso c/c++ compliance.
      -Wpedantic
      # treats every warning as a hard error so warnings cannot accumulate in the codebase.
      -Werror
      # warns on implicit conversions that may alter a value (e.g. int64_t to int32_t, double to float).
      -Wconversion
      # warns on implicit conversions between signed and unsigned integers (classic loop/index bug source).
      -Wsign-conversion
      # warns whenever a local variable or parameter hides another variable in an outer scope.
      -Wshadow
      # checks printf/scanf-style format strings deeply and flags non-literal format strings (security).
      -Wformat=2
      # warns when the compiler detects paths that dereference a null pointer.
      -Wnull-dereference
      # warns when a float is implicitly promoted to a double (catches accidental precision/perf loss).
      -Wdouble-promotion
      # warns when a switch case falls through to the next case without [[fallthrough]] or break.
      -Wimplicit-fallthrough
      # flags c-style casts like (int)x in c++. forces explicit static_cast/reinterpret_cast/const_cast.
      -Wold-style-cast
      # warns when a derived function hides a base virtual function instead of properly overriding it.
      -Woverloaded-virtual
      # warns when a class has virtual functions but a non-virtual destructor (causes ub on polymorphic delete).
      -Wnon-virtual-dtor
      # warns when casting a pointer increases its required alignment (causes crashes/ub on strict architectures).
      -Wcast-align
      # warns when a cast strips away type qualifiers such as const or volatile.
      -Wcast-qual
      # warns if a global function is defined without a prior declaration in a header.
      -Wmissing-declarations
      # warns when the same entity is declared multiple times in the same scope.
      -Wredundant-decls
      # warns if an undefined macro identifier is evaluated in an #if directive (implicitly becomes 0).
      -Wundef
      # enables all -Wunused-* checks (unused variables, functions, labels, values, typedefs).
      -Wunused
  )

  # clang-specific extra strictness flags.
  if(CMAKE_CXX_COMPILER_ID MATCHES "Clang")
    target_compile_options(
      ${target}
      PRIVATE
        # warns on dead code that can never be executed.
        -Wunreachable-code
        # warns on stray redundant semicolons (e.g. after function definitions or empty statements).
        -Wextra-semi
    )
  endif()
endfunction()
